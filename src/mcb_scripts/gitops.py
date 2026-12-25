"""Lib Gitops.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import hashlib
import shutil
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path
from typing import Protocol, cast

from flext_cli import m as cli_m, p as cli_p, u
from flext_core import FlextResult, p
from kubernetes_validate import (
    InvalidSchemaError,
    SchemaNotFoundError,
    ValidationError,
    validate_resource,
)
from ruamel.yaml import YAML
from ruamel.yaml.comments import CommentedMap, CommentedSeq
from ruamel.yaml.error import YAMLError

from mcb_scripts.core import get_logger
from mcb_scripts.qlty import McbScriptsSeverity
from mcb_scripts.qlty.model import McbScriptsSarifIssue
from mcb_scripts.qlty.report import McbScriptsAnalysisReport, analyze_issues

logger = get_logger(__name__)

__all__ = [
    "McbScriptsGitOpsSummary",
    "McbScriptsGitOpsTarget",
    "McbScriptsImageReference",
    "McbScriptsRenderOutcome",
    "analyze",
    "cached_render",
    "discover_targets",
    "policy_issues",
    "render_cache_key",
    "rendered_issues",
    "summarize",
]


class _YamlParser(Protocol):
    """Typed view over the ruamel parser surface used by this module."""

    def load_all(self, stream: str | Path) -> list[YamlNode]:
        """Load every YAML document in ``stream``."""
        ...


class _LineColumnIndex(Protocol):
    """Typed view over ruamel's line/column index."""

    def key(self, key: str) -> tuple[int, int]:
        """Return the (line, column) of ``key``."""
        ...


class _CommentedMapView(Protocol):
    """Typed view over the CommentedMap members consumed here."""

    def get(self, key: str) -> YamlNode | None:
        """Return the value at ``key``."""
        ...

    def values(self) -> list[YamlNode]:
        """Return the mapped values."""
        ...

    @property
    def lc(self) -> _LineColumnIndex:
        """Line/column index."""
        ...


def _validate_resource(
    resource: dict[str, YamlNode],
    filename: str,
    version: str,
) -> int:
    """Validate one rendered manifest against the Kubernetes schema.

    Returns:
        The native validator result.

    """
    return validate_resource(
        resource,
        filename,
        version,
        strict=False,
        quiet=True,
        no_warn=True,
    )


KUSTOMIZE_FILES = frozenset({
    "kustomization.yaml",
    "kustomization.yml",
    "Kustomization",
})
YAML_SUFFIXES = frozenset({".yaml", ".yml"})
CACHE_DIR = Path(".gitops-cache")
DEFAULT_KUBE_VERSION = "1.32.0"


@dataclass(frozen=True, slots=True)
class McbScriptsGitOpsTarget:
    """A Helm or Kustomize render target."""

    kind: str
    path: Path


@dataclass(frozen=True, slots=True)
class McbScriptsGitOpsSummary:
    """Result of the lightweight GitOps discovery pass."""

    status: str
    message: str
    targets: list[McbScriptsGitOpsTarget]
    report: McbScriptsAnalysisReport


@dataclass(frozen=True, slots=True)
class McbScriptsImageReference:
    """Container image value with its YAML source line."""

    value: str
    line: int


YamlNode = CommentedMap | CommentedSeq | str | int | float | bool | None


def discover_targets(root: Path) -> list[McbScriptsGitOpsTarget]:
    """Discover Helm and Kustomize render targets below ``root``.

    Returns:
        The resulting ``list[McbScriptsGitOpsTarget]``.

    """
    if not root.exists():
        return []

    targets: list[McbScriptsGitOpsTarget] = []
    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        if path.name == "Chart.yaml":
            targets.append(McbScriptsGitOpsTarget(kind="helm", path=path.parent))
            continue
        if path.name in KUSTOMIZE_FILES:
            targets.append(McbScriptsGitOpsTarget(kind="kustomize", path=path.parent))

    seen: set[tuple[str, Path]] = set()
    unique: list[McbScriptsGitOpsTarget] = []
    for target in targets:
        key = (target.kind, target.path)
        if key in seen:
            continue
        seen.add(key)
        unique.append(target)
    return unique


def summarize(root: Path) -> p.Result[McbScriptsGitOpsSummary]:
    """Return a discovery summary for GitOps targets below ``root``."""
    targets = discover_targets(root)
    report_result = analyze(root)
    if report_result.failure:
        return FlextResult[McbScriptsGitOpsSummary].fail(
            report_result.error or "gitops analysis failed",
        )
    report = report_result.unwrap()

    if report.total_issues:
        return FlextResult[McbScriptsGitOpsSummary].ok(
            McbScriptsGitOpsSummary(
                status="FAIL",
                message=f"{root}: {report.total_issues} GitOps policy issue(s)",
                targets=targets,
                report=report,
            ),
        )
    if not targets:
        return FlextResult[McbScriptsGitOpsSummary].ok(
            McbScriptsGitOpsSummary(
                status="SKIP",
                message=f"{root}: no Helm or Kustomize targets found",
                targets=[],
                report=report,
            ),
        )
    return FlextResult[McbScriptsGitOpsSummary].ok(
        McbScriptsGitOpsSummary(
            status="OK",
            message=f"{root}: discovered {len(targets)} GitOps target(s)",
            targets=targets,
            report=report,
        ),
    )


def analyze(root: Path) -> p.Result[McbScriptsAnalysisReport]:
    """Analyze GitOps source manifests through the existing qlty report model.

    Returns:
        The resulting ``p.Result[McbScriptsAnalysisReport]``.

    """
    issues = policy_issues(root) + rendered_issues(root)
    return analyze_issues(issues)


def policy_issues(root: Path) -> list[McbScriptsSarifIssue]:
    """Return native GitOps policy issues discovered in source manifests."""
    issues: list[McbScriptsSarifIssue] = []
    for path in _yaml_files(root):
        try:
            documents = _load_yaml_documents(path)
        except YAMLError as exc:
            issues.append(
                _issue("gitops:yaml-parse", f"YAML parse error: {exc}", path, 1),
            )
            continue
        for document in documents:
            issues.extend(
                _issue(
                    "gitops:no-latest-image",
                    "Container image must not use the mutable latest tag: "
                    f"{image.value}",
                    path,
                    image.line,
                )
                for image in _image_references(document)
                if image.value.endswith(":latest")
            )
    return issues


def rendered_issues(root: Path, threads: int = 4) -> list[McbScriptsSarifIssue]:
    """Render Helm/Kustomize targets and validate emitted manifests.

    Returns:
        The resulting ``list[McbScriptsSarifIssue]``.

    """
    targets = discover_targets(root)
    if not targets:
        return []

    issues: list[McbScriptsSarifIssue] = []
    with ThreadPoolExecutor(max_workers=threads) as pool:
        for target_issues in pool.map(_render_and_validate, targets):
            issues.extend(target_issues)
    return issues


@dataclass(frozen=True, slots=True)
class McbScriptsRenderOutcome:
    """One render attempt: rendered text, or the blocking failure issue.

    Law 14: a missing tool, a timeout, or a failed render is a RED gate, never
    a silent skip — the failure always carries a SARIF issue.
    """

    output: str | None
    issue: McbScriptsSarifIssue | None


def _render_and_validate(target: McbScriptsGitOpsTarget) -> list[McbScriptsSarifIssue]:
    """Render a single target and run schema validation on the output.

    Returns:
        The resulting ``list[McbScriptsSarifIssue]``.

    """
    outcome = cached_render(target)
    if outcome.issue is not None:
        return [outcome.issue]
    rendered = outcome.output
    if rendered is None:
        # Unreachable: every no-output outcome carries its failure issue.
        return [
            _issue("gitops:render-failed", "Render produced no output", target.path, 1),
        ]
    issues: list[McbScriptsSarifIssue] = []
    parser = YAML(typ="safe")
    try:
        documents = list(cast("_YamlParser", parser).load_all(rendered))
    except YAMLError as exc:
        return [
            _issue(
                "gitops:render-yaml-parse",
                f"Rendered YAML parse error: {exc}",
                target.path,
                1,
            ),
        ]

    for idx, document in enumerate(documents):
        if not isinstance(document, dict):
            continue
        mapping = cast("dict[str, YamlNode]", document)
        line_value = mapping.get("__line__")
        line = line_value if isinstance(line_value, int) else idx + 1
        try:
            _validate_resource(
                mapping,
                str(target.path),
                DEFAULT_KUBE_VERSION,
            )
        except (ValidationError, InvalidSchemaError, SchemaNotFoundError) as exc:
            issues.append(
                _issue(
                    "gitops:schema-invalid",
                    f"Schema validation failed: {exc}",
                    target.path,
                    line,
                ),
            )
    return issues


def cached_render(target: McbScriptsGitOpsTarget) -> McbScriptsRenderOutcome:
    """Render a target, caching successful output by input content hash.

    Failures are never cached: the next run re-attempts the render.

    Returns:
        The resulting ``McbScriptsRenderOutcome``.

    """
    cache_key = render_cache_key(target)
    cache_path = CACHE_DIR / f"{cache_key}.yaml"
    if cache_path.exists():
        return McbScriptsRenderOutcome(cache_path.read_text(encoding="utf-8"), None)

    outcome = _render_target(target)
    if outcome.output is None:
        return outcome
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    cache_path.write_text(outcome.output, encoding="utf-8")
    return outcome


def render_cache_key(target: McbScriptsGitOpsTarget) -> str:
    """Return a stable hash for the target's inputs."""
    hasher = hashlib.sha256()
    hasher.update(target.kind.encode())
    hasher.update(str(target.path).encode())
    for path in sorted(target.path.rglob("*")):
        if path.is_file():
            hasher.update(path.read_bytes())
    return hasher.hexdigest()


def _run_renderer(cmd: list[str]) -> p.Result[cli_p.Cli.CommandOutput]:
    """Run the declared renderer through the CLI process owner.

    Returns:
        Captured output and process outcome, or the launch failure.

    """
    return u.Cli.run(cmd, cli_m.Cli.RunRequest(check=False, timeout=60))


def _render_target(target: McbScriptsGitOpsTarget) -> McbScriptsRenderOutcome:
    """Run helm template or kustomize build for a target.

    Returns:
        The resulting ``McbScriptsRenderOutcome``.

    """
    if target.kind == "helm":
        tool, args = "helm", ["template", str(target.path)]
    elif target.kind == "kustomize":
        tool, args = "kustomize", ["build", str(target.path)]
    else:
        return McbScriptsRenderOutcome(
            None,
            _issue(
                "gitops:render-failed",
                f"Unknown render kind: {target.kind}",
                target.path,
                1,
            ),
        )

    # Resolve the renderer to an absolute path: a bare name lets PATH order pick
    # the binary, and a shadowed helm/kustomize would silently render different
    # manifests than the ones this gate is meant to validate.
    executable = shutil.which(tool)
    if executable is None:
        return McbScriptsRenderOutcome(
            None,
            _issue(
                "gitops:tool-missing",
                f"{target.kind} CLI not installed; target cannot be validated",
                target.path,
                1,
            ),
        )
    cmd = [executable, *args]
    rendered = _run_renderer(cmd)
    if rendered.failure:
        return McbScriptsRenderOutcome(
            None,
            _issue(
                "gitops:render-failed",
                f"{target.kind} render failed: {rendered.error}",
                target.path,
                1,
            ),
        )
    output = rendered.value
    if output.outcome.timed_out:
        return McbScriptsRenderOutcome(
            None,
            _issue(
                "gitops:render-timeout",
                f"{target.kind} render timed out after 60s",
                target.path,
                1,
            ),
        )
    if output.outcome.raw_return_code != 0:
        return McbScriptsRenderOutcome(
            None,
            _issue(
                "gitops:render-failed",
                f"{target.kind} render failed: {output.stderr.strip()}",
                target.path,
                1,
            ),
        )
    return McbScriptsRenderOutcome(output.stdout, None)


def _yaml_files(root: Path) -> list[Path]:
    if not root.exists():
        return []
    return sorted(
        path
        for path in root.rglob("*")
        if path.is_file() and path.suffix in YAML_SUFFIXES
    )


def _load_yaml_documents(path: Path) -> list[YamlNode]:
    parser = YAML(typ="rt")
    return list(cast("_YamlParser", parser).load_all(path))


def _image_references(node: YamlNode) -> list[McbScriptsImageReference]:
    references: list[McbScriptsImageReference] = []
    if isinstance(node, CommentedMap):
        view = cast("_CommentedMapView", node)
        image = view.get("image")
        if isinstance(image, str):
            references.append(
                McbScriptsImageReference(
                    value=image,
                    line=_line_for_key(node, "image"),
                ),
            )
        for child in view.values():
            references.extend(_image_references(child))
    elif isinstance(node, CommentedSeq):
        for child in cast("list[YamlNode]", list(node)):
            references.extend(_image_references(child))
    return references


def _line_for_key(node: CommentedMap, key: str) -> int:
    line, _column = cast("_CommentedMapView", node).lc.key(key)
    return line + 1


def _issue(rule_id: str, message: str, path: Path, line: int) -> McbScriptsSarifIssue:
    return McbScriptsSarifIssue(
        rule_id=rule_id,
        level=McbScriptsSeverity.ERROR,
        message=message,
        file_path=str(path),
        start_line=line,
        category="gitops",
    )

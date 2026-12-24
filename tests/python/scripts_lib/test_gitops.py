"""Lib Tests Test Gitops.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

import pytest
from flext_cli import m as cli_m, p as cli_p
from flext_core import p, r

from tests import (
    McbScriptsGitOpsTarget,
    analyze,
    cached_render,
    discover_targets,
    render_cache_key,
    rendered_issues,
    summarize,
)
from tests.python.scripts_lib import run_command, tm

ROOT = Path(__file__).resolve().parents[3]
_VIOLATION_LINE = 10
_GITOPS_MODULE = "scripts.check.gitops"
# The lazy package keeps submodules off its namespace, so patch targets
# resolve the defining module object instead of a dotted attribute path.
_GITOPS = importlib.import_module("mcb_scripts.gitops")


def _write_k8s_file(root: Path, rel_path: str, content: str) -> Path:
    path = root / rel_path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    return path


def test_readme_only_k8s_tree_is_clean_skip(temp_dir: Path) -> None:
    """Test readme only k8s tree is clean skip."""
    _write_k8s_file(temp_dir, "k8s/README.md", "# placeholder\n")

    summary_result = summarize(temp_dir / "k8s")

    tm.ok(summary_result)
    summary = summary_result.unwrap()
    assert summary.status == "SKIP"
    assert summary.targets == []
    assert "no Helm or Kustomize targets" in summary.message


def test_discovers_helm_and_kustomize_targets(temp_dir: Path) -> None:
    """Test discovers helm and kustomize targets."""
    _write_k8s_file(temp_dir, "k8s/chart/Chart.yaml", "apiVersion: v2\nname: sample\n")
    _write_k8s_file(temp_dir, "k8s/overlay/kustomization.yaml", "resources: []\n")

    targets = discover_targets(temp_dir / "k8s")

    assert [(target.kind, target.path.name) for target in targets] == [
        ("helm", "chart"),
        ("kustomize", "overlay"),
    ]


def test_policy_issues_reuse_qlty_report_model(temp_dir: Path) -> None:
    """Test policy issues reuse qlty report model."""
    _write_k8s_file(
        temp_dir,
        "k8s/workload.yaml",
        """\
apiVersion: apps/v1
kind: Deployment
metadata:
  name: sample
spec:
  template:
    spec:
      containers:
        - name: app
          image: nginx:latest
""",
    )

    report_result = analyze(temp_dir / "k8s")

    tm.ok(report_result)
    report = report_result.unwrap()
    assert report.total_issues == 1
    assert report.issues[0].rule_id == "gitops:no-latest-image"
    assert report.by_category["gitops"] == 1


def test_policy_issue_line_points_to_image_key_not_first_matching_value(
    temp_dir: Path,
) -> None:
    """Test policy issue line points to image key not first matching value."""
    _write_k8s_file(
        temp_dir,
        "k8s/workload.yaml",
        """\
apiVersion: v1
kind: Pod
metadata:
  name: latest
  annotations:
    copied-image: busybox:latest
spec:
  containers:
    - name: app
      image: busybox:latest
""",
    )

    report_result = analyze(temp_dir / "k8s")

    tm.ok(report_result)
    report = report_result.unwrap()
    assert report.total_issues == 1
    assert report.issues[0].start_line == _VIOLATION_LINE


def test_command_skips_without_using_cluster_clis() -> None:
    """Test command skips without using cluster clis."""
    result = run_command(
        [sys.executable, "-m", _GITOPS_MODULE, "run", "--root", str(ROOT)],
        cwd=ROOT,
    )

    assert result.outcome.raw_return_code == 0, result.stderr
    combined = result.stdout + result.stderr
    assert "status=SKIP" in combined
    assert "kubectl" not in combined
    assert "vault " not in combined
    assert "argocd " not in combined


def test_command_fails_on_latest_image_policy_issue(temp_dir: Path) -> None:
    """Test command fails on latest image policy issue."""
    _write_k8s_file(
        temp_dir,
        "k8s/pod.yaml",
        """\
apiVersion: v1
kind: Pod
metadata:
  name: latest
spec:
  containers:
    - name: app
      image: busybox:latest
""",
    )

    result = run_command(
        [sys.executable, "-m", _GITOPS_MODULE, "run", "--root", str(temp_dir)],
        cwd=ROOT,
    )

    assert result.outcome.raw_return_code == 1, result.stdout + result.stderr
    combined = result.stdout + result.stderr
    assert "gitops:no-latest-image" in combined


def test_render_cache_key_is_stable_for_same_inputs(temp_dir: Path) -> None:
    """Test render cache key is stable for same inputs."""
    _write_k8s_file(temp_dir, "k8s/chart/Chart.yaml", "apiVersion: v2\nname: sample\n")
    target = McbScriptsGitOpsTarget(kind="helm", path=temp_dir / "k8s" / "chart")

    assert render_cache_key(target) == render_cache_key(target)


def test_render_cache_key_changes_when_input_changes(temp_dir: Path) -> None:
    """Test render cache key changes when input changes."""
    chart_dir = temp_dir / "k8s" / "chart"
    _write_k8s_file(temp_dir, "k8s/chart/Chart.yaml", "apiVersion: v2\nname: sample\n")
    target = McbScriptsGitOpsTarget(kind="helm", path=chart_dir)
    before = render_cache_key(target)
    (chart_dir / "values.yaml").write_text("foo: bar\n", encoding="utf-8")
    after = render_cache_key(target)

    assert before != after


def test_cached_render_writes_and_reuses_cache(
    temp_dir: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Test cached render writes and reuses cache."""
    chart_dir = temp_dir / "k8s" / "chart"
    _write_k8s_file(temp_dir, "k8s/chart/Chart.yaml", "apiVersion: v2\nname: sample\n")
    target = McbScriptsGitOpsTarget(kind="helm", path=chart_dir)
    rendered = "apiVersion: v1\nkind: Pod\nmetadata:\n  name: test\n"

    calls: list[list[str]] = []

    def fake_run(cmd: list[str]) -> p.Result[cli_p.Cli.CommandOutput]:
        calls.append(cmd)
        return r[cli_p.Cli.CommandOutput].ok(
            cli_m.Cli.CommandOutput(
                outcome=cli_m.Cli.ProcessOutcome(
                    raw_return_code=0,
                    timed_out=False,
                    forwarded_signal=None,
                ),
                stdout=rendered,
                stderr="",
            ),
        )

    monkeypatch.setattr(_GITOPS, "_run_renderer", fake_run)
    first = cached_render(target)
    second = cached_render(target)

    assert first.output == rendered
    assert first.issue is None
    assert second.output == rendered
    assert len(calls) == 1, "cache should prevent a second render"


def _helm_target(temp_dir: Path) -> McbScriptsGitOpsTarget:
    _write_k8s_file(temp_dir, "k8s/chart/Chart.yaml", "apiVersion: v2\nname: sample\n")
    return McbScriptsGitOpsTarget(kind="helm", path=temp_dir / "k8s" / "chart")


def test_missing_renderer_cli_is_a_red_issue(
    temp_dir: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Test missing renderer cli is a red issue."""
    _helm_target(temp_dir)

    def fake_which(_tool: str) -> str | None:
        return None

    monkeypatch.setattr(_GITOPS.shutil, "which", fake_which, raising=True)

    issues = rendered_issues(temp_dir / "k8s")

    assert len(issues) == 1
    assert issues[0].rule_id == "gitops:tool-missing"


def test_render_timeout_is_a_red_issue(
    temp_dir: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Test render timeout is a red issue."""
    _helm_target(temp_dir)

    def fake_which(tool: str) -> str | None:
        return f"/usr/bin/{tool}"

    monkeypatch.setattr(_GITOPS.shutil, "which", fake_which, raising=True)

    def fake_run(_cmd: list[str]) -> p.Result[cli_p.Cli.CommandOutput]:
        return r[cli_p.Cli.CommandOutput].ok(
            cli_m.Cli.CommandOutput(
                outcome=cli_m.Cli.ProcessOutcome(
                    raw_return_code=-2,
                    timed_out=True,
                    forwarded_signal=None,
                ),
                stdout="",
                stderr="",
            ),
        )

    monkeypatch.setattr(_GITOPS, "_run_renderer", fake_run)

    issues = rendered_issues(temp_dir / "k8s")

    assert len(issues) == 1
    assert issues[0].rule_id == "gitops:render-timeout"


def test_failed_render_is_a_red_issue(
    temp_dir: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Test failed render is a red issue."""
    _helm_target(temp_dir)

    def fake_which(tool: str) -> str | None:
        return f"/usr/bin/{tool}"

    monkeypatch.setattr(_GITOPS.shutil, "which", fake_which, raising=True)

    def fake_run(_cmd: list[str]) -> p.Result[cli_p.Cli.CommandOutput]:
        return r[cli_p.Cli.CommandOutput].ok(
            cli_m.Cli.CommandOutput(
                outcome=cli_m.Cli.ProcessOutcome(
                    raw_return_code=1,
                    timed_out=False,
                    forwarded_signal=None,
                ),
                stdout="",
                stderr="chart not found",
            ),
        )

    monkeypatch.setattr(_GITOPS, "_run_renderer", fake_run)

    issues = rendered_issues(temp_dir / "k8s")

    assert len(issues) == 1
    assert issues[0].rule_id == "gitops:render-failed"
    assert "chart not found" in issues[0].message


if __name__ == "__main__":
    pytest.main([__file__, "-v"])

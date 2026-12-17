"""FLEXT-style settings base for MCB Python tooling.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import os
from pathlib import Path
from typing import ClassVar, override

from flext_core import FlextSettings, m

from mcb_scripts.constants import c


class McbScriptsBaseSettings(FlextSettings):
    """Base settings for MCB scripts with per-class singleton lifecycle.

    Environment variables are read with the ``MCB_`` prefix, e.g.
    ``MCB_LOG_LEVEL`` maps to ``log_level``.
    """

    model_config = FlextSettings.model_config.copy()
    model_config["env_prefix"] = c.ENV_PREFIX
    model_config["extra"] = "ignore"
    model_config["validate_assignment"] = True

    @override
    @staticmethod
    def resolve_env_file(namespace: str | None = None) -> str:
        """Centralised ``.env`` discovery for MCB.

        Honours ``MCB_ENV_FILE``; otherwise prefers ``.env.mcb-{namespace}``
        when ``namespace`` is given and the file exists, falling back to ``.env``.

        Returns:
            The resulting ``str``.

        Raises:
            ValueError: If ``not custom_path.is_file()``.

        """
        custom_env_file = os.environ.get(c.ENV_FILE_ENV_VAR)
        if custom_env_file:
            custom_path = Path(custom_env_file)
            if not custom_path.is_file():
                # An explicitly configured env file that does not exist is a
                # configuration error, never silently ignored.
                msg = (
                    f"{c.ENV_FILE_ENV_VAR} points to a missing file: {custom_env_file}"
                )
                raise ValueError(msg)
            return str(custom_path.resolve())
        if namespace:
            scoped = Path.cwd() / f".env.mcb-{namespace}"
            if scoped.exists():
                return str(scoped.resolve())
        default_path = Path.cwd() / c.ENV_FILE_DEFAULT
        if default_path.exists():
            return str(default_path.resolve())
        return c.ENV_FILE_DEFAULT


class McbScriptsBaseCommandSettings(McbScriptsBaseSettings):
    """Base settings for cosmos-command scripts using unprefixed env vars.

    The cosmos-command dispatcher exposes ``WHAT``, ``ACT``, ``APPLY`` and
    other parameters without a prefix, so this base disables the default
    ``MCB_`` prefix while keeping the rest of the FLEXT settings lifecycle.
    """

    model_config: ClassVar[m.SettingsConfigDict] = {
        **McbScriptsBaseSettings.model_config,
        "env_prefix": "",
    }


class McbScriptsSettings(McbScriptsBaseSettings):
    """Shared MCB settings with configurable project paths.

    These fields are intentionally overridable through ``MCB_*`` environment
    variables so that CI, local checkouts, and test workspaces can relocate
    inputs/outputs without editing source.
    """

    project_root: Path = m.Field(default=Path(), description="Project root directory")
    k8s_dir: Path = m.Field(
        default=Path("k8s"),
        description="Kubernetes manifests directory",
    )
    docs_dir: Path = m.Field(
        default=Path("docs"),
        description="Documentation directory",
    )
    qlty_check_sarif: Path = m.Field(
        default=Path("qlty.check.current.sarif"),
        description="SARIF output path for qlty check",
    )
    qlty_smells_sarif: Path = m.Field(
        default=Path("qlty.smells.sarif"),
        description="SARIF output path for qlty smells",
    )
    qlty_report_md: Path = m.Field(
        default=Path("QUALITY_REPORT.md"),
        description="Markdown quality report output path",
    )


__all__ = [
    "McbScriptsBaseCommandSettings",
    "McbScriptsBaseSettings",
    "McbScriptsSettings",
]

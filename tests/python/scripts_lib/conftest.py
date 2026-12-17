"""Shared pytest fixtures for scripts/lib tests.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from collections.abc import Callable, Generator, MutableMapping
from pathlib import Path
from typing import Any

import pytest
from pydantic import create_model
from structlog.testing import capture_logs

from mcb_scripts.core import McbScriptsBaseSettings

SettingsFactory = Callable[..., McbScriptsBaseSettings]
"""Factory that builds a fresh settings subclass instance per test."""


@pytest.fixture
def reset_settings() -> Generator[Callable[[], None]]:
    """Reset the FLEXT settings singleton before and after every test.

    Yields:
        Each ``Callable[[], None]``.

    """

    def _reset() -> None:
        McbScriptsBaseSettings.reset_for_testing()

    _reset()
    yield _reset
    _reset()


@pytest.fixture
def settings_factory(reset_settings: Callable[[], None]) -> SettingsFactory:
    """Return a factory that creates a fresh settings subclass instance."""

    def _make(**fields: object) -> McbScriptsBaseSettings:
        reset_settings()
        defs: dict[str, Any] = {
            name: (type(value), value) for name, value in fields.items()
        }
        settings_cls = create_model(
            "_Settings",
            __base__=McbScriptsBaseSettings,
            **defs,
        )
        settings_cls.model_rebuild()
        return settings_cls.fetch_global()

    return _make


@pytest.fixture
def temp_dir(tmp_path: Path) -> Path:
    """Provide a temporary directory for the current test.

    Returns:
        The resulting ``Path``.

    """
    return tmp_path


@pytest.fixture
def temp_file(temp_dir: Path) -> Callable[[str, str], Path]:
    """Return a helper that creates a temporary file with the given content."""

    def _make(filename: str, content: str) -> Path:
        path = temp_dir / filename
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        return path

    return _make


@pytest.fixture
def capture_logs_fixture() -> Generator[list[MutableMapping[str, Any]]]:
    """Capture structlog emissions during a test.

    Yields:
        Each ``list[MutableMapping[str, Any]]``.

    """
    with capture_logs() as logs:
        yield logs

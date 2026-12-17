# AUTO-GENERATED FILE — Regenerate with: make check
"""Mcb Scripts. Protocols package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts._protocols.base import McbScriptsProtocolsBase
    from mcb_scripts._protocols.config import McbScriptsProtocolsConfig
    from mcb_scripts._protocols.settings import McbScriptsProtocolsSettings


__all__: tuple[str, ...] = (
    "McbScriptsProtocolsBase",
    "McbScriptsProtocolsConfig",
    "McbScriptsProtocolsSettings",
)

install_lazy_exports(
    __name__,
    globals(),
    {
        "McbScriptsProtocolsBase": ".base",
        "McbScriptsProtocolsConfig": ".config",
        "McbScriptsProtocolsSettings": ".settings",
    },
    public_exports=__all__,
)

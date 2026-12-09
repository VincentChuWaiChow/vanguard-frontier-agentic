#!/usr/bin/env python3
"""The agentic-board suite's entry point onto scripts/gen_agentic_board.py.

    python3 tests/agentic-board-suite/_build_harnesses.py          # write harnesses/
    python3 tests/agentic-board-suite/_build_harnesses.py --check  # exit 1 if any adapter is stale

Rendering lives in scripts/gen_agentic_board.py, on the shared harness base
(scripts/lib/harness_base.py): this file only re-exports it for the suite and for
tests/validate-cilium-board.py, which load it by path. Every grant comes from the base.
"""
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "lib"))
sys.path.insert(0, str(ROOT / "scripts"))
from harness_base import adapter  # noqa: E402  (scripts/lib is not a package)
from gen_agentic_board import main, render  # noqa: E402  (re-exported through __all__)

# The Gemini CLI read-only allowlist the suite expects in every rendered gemini adapter,
# read from the base, never restated here.
GEMINI_TOOLS = list(adapter("gemini").grant["static_review"])

__all__ = ["GEMINI_TOOLS", "main", "render"]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

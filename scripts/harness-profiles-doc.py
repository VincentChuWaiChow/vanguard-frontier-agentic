#!/usr/bin/env python3
"""Write or check the generated harness-profiles block in docs/harness-authoring-rules.md.

The block is rendered from catalog/harness-profiles.json by scripts/lib/harness_base.py,
so the documented grants, forbidden keys, skill-export status and unverified facts are the
ones the generators and tests/validate-harness-rules.py use.
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "lib"))
from harness_base import DOC_BEGIN, DOC_END, DOC_PATH, doc_block_problem, profiles_markdown  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true", help="fail if the block is stale")
    args = ap.parse_args()
    if args.check:
        problem = doc_block_problem()
        print(f"FAIL: {problem}" if problem else "OK: harness-profiles block is current",
              file=sys.stderr if problem else sys.stdout)
        return 1 if problem else 0
    text = DOC_PATH.read_text(encoding="utf-8")
    if text.count(DOC_BEGIN) != 1 or text.count(DOC_END) != 1:
        print(f"FAIL: {DOC_PATH} needs exactly one begin and one end marker", file=sys.stderr)
        return 1
    start, end = text.index(DOC_BEGIN), text.index(DOC_END) + len(DOC_END)
    DOC_PATH.write_text(text[:start] + profiles_markdown() + text[end:], encoding="utf-8")
    print(f"OK: wrote {DOC_PATH.relative_to(DOC_PATH.parents[1])}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

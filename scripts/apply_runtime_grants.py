#!/usr/bin/env python3
"""Write explicit runtime grants into hand-written agents' tool-list adapters.

Some runtime agents have no board generator: their adapters were written by hand, and many
omitted their tool list, which on a tool-list harness inherits every tool (HR-GRANT-RUNTIME).
scripts/runtime_grants/hand-written.json names, per agent, the capabilities it needs and the
adapters to write. This script renders each grant from catalog/harness-profiles.json through
the shared base (scripts/lib/harness_base.py), so no tool name is spelled here, and changes
nothing in an adapter but its grant field.

    python3 scripts/apply_runtime_grants.py            # write the grants
    python3 scripts/apply_runtime_grants.py --check    # exit 1 if any adapter differs

Deterministic: the output depends only on the committed map, profiles and adapters.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "scripts" / "lib"))
from harness_base import (  # noqa: E402  (scripts/lib is not a package)
    PROFILES, STATIC, AgentSpec, ProfileError, adapter,
)

MAP = REPO / "scripts" / "runtime_grants" / "hand-written.json"


def agent_dir(agent_id: str) -> Path:
    found = sorted(REPO.glob(f"agents/*/{agent_id}/metadata.json"))
    if len(found) != 1:
        raise ProfileError(f"{agent_id}: expected one metadata.json, found {len(found)}")
    return found[0].parent


def spec_for(agent_id: str, tier: str, harness: str, caps: list[str],
             mcp: dict | None = None) -> AgentSpec:
    if tier in (None, STATIC):
        raise ProfileError(f"{agent_id}: only a runtime agent takes a runtime grant, "
                           f"not tier {tier!r}")
    if PROFILES[harness]["grant"]["check"] != "tool_list":
        raise ProfileError(f"{agent_id}: {harness}'s grant is not a tool list")
    return AgentSpec(id=agent_id, name=agent_id, summary="", body="", tier=tier,
                     grants={harness: tuple(caps)}, mcp_tools=mcp or {})


def mcp_tools(agent_id: str, names: list[str], sets: dict) -> dict:
    """The MCP tools of the named sets, by server, in set order."""
    out: dict[str, list[str]] = {}
    for name in names:
        if name not in sets:
            raise ProfileError(f"{agent_id}: no MCP tool set {name!r} in the map")
        tools = out.setdefault(sets[name]["server"], [])
        tools += [t for t in sets[name]["tools"] if t not in tools]
    return out


def with_markdown_grant(text: str, harness: str, spec: AgentSpec) -> str:
    """Replace the grant field in YAML frontmatter where it stands, or add it right after
    ``description``."""
    if not text.startswith("---\n"):
        raise ProfileError(f"{spec.id}: {harness} adapter has no frontmatter")
    end = text.index("\n---\n", 4)
    lines = text[4:end].split("\n")
    field = PROFILES[harness]["grant"]["field"]
    kept, skipping, old_at = [], False, None
    for line in lines:
        if re.match(rf"""["']?{re.escape(field)}["']?\s*:""", line):
            skipping, old_at = True, len(kept)
            continue
        # The old value runs on in indented lines, or in a block sequence YAML lets sit at
        # the key's own indentation ("- item").
        if skipping and (line.startswith((" ", "\t")) or line.startswith("-")):
            continue
        skipping = False
        kept.append(line)
    desc = [i for i, line in enumerate(kept) if line.startswith("description:")]
    if len(desc) != 1:
        raise ProfileError(f"{spec.id}: {harness} frontmatter needs one description line")
    at = desc[0] + 1
    while at < len(kept) and kept[at].startswith((" ", "\t")):
        at += 1  # a description folded over several lines
    if old_at is not None:
        at = old_at
    kept[at:at] = adapter(harness).grant_lines(spec)
    return "---\n" + "\n".join(kept) + text[end:]


def with_json_grant(text: str, harness: str, spec: AgentSpec) -> str:
    """Set the grant field, keeping the file's own JSON layout (one line or indent 2, with
    or without escaped non-ASCII)."""
    obj = json.loads(text)
    layouts = ({}, {"ensure_ascii": False}, {"indent": 2}, {"indent": 2, "ensure_ascii": False})
    layout = next((kw for kw in layouts if json.dumps(obj, **kw) + "\n" == text), None)
    if layout is None:
        raise ProfileError(f"{spec.id}: {harness} adapter has a JSON layout this script "
                           "does not reproduce; refusing to rewrite it")
    obj[PROFILES[harness]["grant"]["field"]] = adapter(harness).tools(spec)
    return json.dumps(obj, **layout) + "\n"


def planned() -> dict[Path, str]:
    """Every adapter the map names, with the text it should hold."""
    full = json.loads(MAP.read_text(encoding="utf-8"))
    data, sets = full["agents"], full.get("mcp_sets", {})
    out: dict[Path, str] = {}
    for agent_id in sorted(data):
        entry = data[agent_id]
        root = agent_dir(agent_id)
        meta = json.loads((root / "metadata.json").read_text(encoding="utf-8"))
        variants = meta.get("harness_variants", {})
        for harness in entry["harnesses"]:
            if harness not in variants:
                raise ProfileError(f"{agent_id}: metadata.json names no {harness} adapter")
            path = REPO / variants[harness]
            spec = spec_for(agent_id, meta.get("execution_tier"), harness,
                            entry["capabilities"], mcp_tools(agent_id, entry.get("mcp", []), sets))
            text = path.read_text(encoding="utf-8")
            fmt = PROFILES[harness]["adapter"]["format"]
            out[path] = (with_json_grant if fmt == "json" else with_markdown_grant)(
                text, harness, spec)
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--check", action="store_true", help="report drift; write nothing")
    args = ap.parse_args()
    try:
        plan = planned()
    except (ProfileError, OSError, ValueError, KeyError) as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    drift = [p for p, text in plan.items() if p.read_text(encoding="utf-8") != text]
    if args.check:
        for p in drift:
            print(f"FAIL: {p.relative_to(REPO)}: runtime grant differs from "
                  f"{MAP.relative_to(REPO)}", file=sys.stderr)
        if not drift:
            print(f"OK: {len(plan)} hand-written runtime grant(s) match the map")
        return 1 if drift else 0
    for p in drift:
        p.write_text(plan[p], encoding="utf-8")
    print(f"OK: wrote {len(drift)} of {len(plan)} hand-written runtime grant(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Render the Cilium board's harness adapters from each agent's canonical AGENT.md.

The adapters are derived, never hand-edited: a reviewer reads AGENT.md, and this module is
the only way its body reaches the harness files, so a safety section cannot be dropped from
one adapter while staying in the canonical contract. tests/validate-cilium-board.py imports
it: ``--write`` writes the adapters and CB08 fails when one on disk is stale.

    python3 tests/validate-cilium-board.py --write   # write harnesses/, then check the board
    python3 scripts/gen_cilium_board.py               # write harnesses/ only
    python3 scripts/gen_cilium_board.py --check       # exit 1 if any adapter is stale

Body: "# <name>", a one-line scope sentence, then AGENT.md from its "## Mission" heading down.

Every per-harness fact (file name, frontmatter shape, read-only grant) comes from the shared
harness base, scripts/lib/harness_base.py over catalog/harness-profiles.json. This module
supplies only the agent's id, name, summary, body and execution_tier, plus the codex
``[metadata]`` table; the base writes the profile's grant because the tier is static-review
(validate-cilium-board CB06 requires that tier).

Model lines belong to the model policy (scripts/model-policy.mjs HARNESS_CAPABILITIES projects
them): codex ``model`` / ``model_reasoning_effort`` / ``model_provider`` in the TOML header,
``model:`` / ``effort:`` in a Markdown adapter's frontmatter. They are carried over from the
file on disk, in the place model-policy puts them, so ``npm run model-policy:apply`` and the
CB08 staleness check agree. A fresh adapter has none until model-policy:apply runs.

Deterministic: reads only committed files, never the wall clock.
"""
from __future__ import annotations

import dataclasses
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts" / "lib"))
from harness_base import AgentSpec, ProfileError, adapter, y  # noqa: E402  (scripts/lib is not a package)

AGENTS = ROOT / "agents" / "cilium"
# Adapters this board writes, one per harness; file names resolve through the profiles.
HARNESSES = ("claude-code", "cursor", "kiro-ide", "gemini", "copilot", "kiro-cli", "codex")
AUTHOR = "github: VincentChuWaiChow"
CODEX_TABLES = [f"[metadata]\nauthor = {y(AUTHOR)}"]
CODEX_INSTRUCTIONS = '\ndeveloper_instructions = """'
CODEX_POLICY_LINE = re.compile(r"^model(?:_reasoning_effort|_provider)? = .*$", re.MULTILINE)
FRONTMATTER_POLICY_LINE = re.compile(r"^(?:model|effort): .*$", re.MULTILINE)


def agent_dirs() -> list[Path]:
    return sorted(p for p in AGENTS.iterdir() if (p / "metadata.json").is_file())


def _policy_lines(path: Path) -> str:
    """Model-policy lines already on disk: the codex TOML header, or a Markdown frontmatter."""
    if not path.exists():
        return ""
    text = path.read_text(encoding="utf-8")
    if path.suffix == ".toml":
        head = text.split(CODEX_INSTRUCTIONS, 1)[0]
        return "".join(f"{line}\n" for line in CODEX_POLICY_LINE.findall(head))
    parts = text.split("---\n", 2)
    if len(parts) < 3 or parts[0]:
        return ""
    lines = FRONTMATTER_POLICY_LINE.findall(parts[1])
    lines.sort(key=lambda line: not line.startswith("model:"))  # model-policy puts effort right after model
    return "".join(f"{line}\n" for line in lines)


def _with_policy(fname: str, text: str, policy: str) -> str:
    """Insert carried-over policy lines where model-policy:apply puts them."""
    if not policy:
        return text
    if fname.endswith(".toml"):  # after the header keys, before the blank line
        at = text.index(CODEX_INSTRUCTIONS)
    elif fname.endswith(".md"):  # last in the frontmatter, before its closing ---
        at = text.index("\n---\n", 3) + 1
    else:
        raise SystemExit(f"{fname}: carries model-policy lines the policy never projects there")
    return text[:at] + policy + text[at:]


def render(agent_dir: Path) -> dict[str, str]:
    """Adapter file name -> rendered text for one Cilium agent."""
    meta = json.loads((agent_dir / "metadata.json").read_text(encoding="utf-8"))
    agent_md = (agent_dir / "AGENT.md").read_text(encoding="utf-8")
    idx = agent_md.find("\n## Mission")
    if idx < 0:
        raise SystemExit(f"{agent_dir}: AGENT.md has no '## Mission' section")
    name, aid = meta["name"], meta["id"]
    scope_id = aid[: -len("-agent")] if aid.endswith("-agent") else aid
    body = f"# {name}\n\nUse this agent only for `{scope_id}` work.\n\n{agent_md[idx + 1:].rstrip()}"
    if '"""' in body:
        raise SystemExit(f"{agent_dir}: body contains a TOML triple quote")
    spec = AgentSpec(id=aid, name=name, summary=meta["summary"], body=body,
                     tier=meta.get("execution_tier"))
    # Kiro CLI's JSON names the agent by its display name and keeps the body's final newline.
    kiro_cli = dataclasses.replace(spec, body=f"{body}\n")
    harnesses = agent_dir / "harnesses"
    out: dict[str, str] = {}
    for h in HARNESSES:
        a = adapter(h)
        try:
            if h == "codex":
                text = a.render(spec, instructions=body, tables=CODEX_TABLES)
            else:
                text = (a.render(kiro_cli, name=name) if h == "kiro-cli" else a.render(spec))
        except ProfileError as exc:
            raise SystemExit(f"{agent_dir}: {exc}") from exc
        out[a.file] = _with_policy(a.file, text, _policy_lines(harnesses / a.file))
    return out


def write(agent_dir: Path) -> None:
    for fname, text in render(agent_dir).items():
        path = agent_dir / "harnesses" / fname
        path.parent.mkdir(exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")


def stale(agent_dir: Path) -> list[Path]:
    """Adapters on disk that differ from (or are missing against) what render() produces."""
    return [agent_dir / "harnesses" / fname for fname, text in render(agent_dir).items()
            if not (agent_dir / "harnesses" / fname).is_file()
            or (agent_dir / "harnesses" / fname).read_text(encoding="utf-8") != text]


def main(argv: list[str]) -> int:
    if "--check" in argv:
        bad = [p for d in agent_dirs() for p in stale(d)]
        for p in bad:
            print(f"stale harness adapter: {p.relative_to(ROOT)}")
        return 1 if bad else 0
    for d in agent_dirs():
        write(d)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

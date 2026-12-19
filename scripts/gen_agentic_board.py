#!/usr/bin/env python3
"""Render the seven harness adapters of an agentic-board agent from its canonical AGENT.md.

The adapters are derived, never hand-edited: a reviewer reads AGENT.md, and this module is the
only way its body reaches the harness files, so a safety section cannot be dropped from one
adapter while staying in the canonical contract (the agentic-board suite runs --check). The
Cilium board renders through the same module (tests/validate-cilium-board.py, CB08).

    python3 scripts/gen_agentic_board.py          # write harnesses/ of the agentic board
    python3 scripts/gen_agentic_board.py --check  # exit 1 if any adapter is stale

tests/agentic-board-suite/_build_harnesses.py is the suite's entry point onto this module.

Body: "# <name>", a one-line scope sentence, then AGENT.md from its "## Mission" heading down.

Every per-harness fact (adapter file, frontmatter shape and the read-only grant of a
static-review agent) comes from the shared harness base, scripts/lib/harness_base.py, which
reads catalog/harness-profiles.json; this module supplies only the agent's id, name, summary,
tier and body (HR-BASE). The tier is the agent's metadata.json execution_tier, so the base
writes its grant for a static-review agent only.

Model lines belong to the model policy (scripts/model-policy.mjs HARNESS_CAPABILITIES projects
them): codex `model` / `model_reasoning_effort` / `model_provider` from the TOML header (never
from the developer_instructions body), claude-code `model:` / `effort:` and cursor `model:` from
the frontmatter. They are carried over from the file on disk, in the place model-policy puts
them, so `model-policy:apply` and this module's --check agree.

Determinism: no wall-clock or other ambient reads; output changes only with committed data.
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

AGENT_DIRS = [
    ROOT / "agents/cross-functional/agentic-system-architecture-review-agent",
    ROOT / "agents/cross-functional/agentic-security-review-agent",
]
# Adapters in the order this board has always written them.
HARNESSES = ["claude-code", "cursor", "kiro-ide", "gemini", "copilot", "kiro-cli", "codex"]
AUTHOR = "github: VincentChuWaiChow"
# Harnesses whose model lines the model policy projects (scripts/model-policy.mjs).
POLICY_TOML = "codex"
POLICY_FRONTMATTER = ("claude-code", "cursor")
POLICY_LINE = re.compile(r"^model(?:_reasoning_effort|_provider)? = .*$", re.MULTILINE)
FRONTMATTER_POLICY = re.compile(r"^(?:model|effort): .*$", re.MULTILINE)
TOML_HEAD_END = '\n\ndeveloper_instructions = """'


def _policy_lines(path: Path, toml: bool) -> str:
    """Model-policy lines already on disk: the codex TOML header, or a Markdown adapter's frontmatter."""
    if not path.exists():
        return ""
    text = path.read_text(encoding="utf-8")
    if toml:
        head = text.split('developer_instructions = """', 1)[0]
        return "".join(f"{line}\n" for line in POLICY_LINE.findall(head))
    parts = text.split("---\n", 2)
    if len(parts) < 3 or parts[0]:
        return ""
    lines = FRONTMATTER_POLICY.findall(parts[1])
    lines.sort(key=lambda line: not line.startswith("model:"))  # model-policy puts effort right after model
    return "".join(f"{line}\n" for line in lines)


def _with_policy(text: str, policy: str, toml: bool) -> str:
    """Put the carried-over model lines where model-policy writes them."""
    if not policy:
        return text
    if toml:  # end of the TOML header, before the blank line that opens developer_instructions
        at = text.index(TOML_HEAD_END) + 1
    else:  # end of the frontmatter; every frontmatter value is a single-line quoted scalar
        at = text.index("\n---\n", len("---\n")) + 1
    return text[:at] + policy + text[at:]


def spec_for(agent_dir: Path) -> AgentSpec:
    meta = json.loads((agent_dir / "metadata.json").read_text(encoding="utf-8"))
    agent_md = (agent_dir / "AGENT.md").read_text(encoding="utf-8")
    idx = agent_md.find("\n## Mission")
    if idx < 0:
        raise SystemExit(f"{agent_dir}: AGENT.md has no '## Mission' section")
    aid = meta["id"]
    scope_id = aid[: -len("-agent")] if aid.endswith("-agent") else aid
    body = f"# {meta['name']}\n\nUse this agent only for `{scope_id}` work.\n\n{agent_md[idx + 1:].rstrip()}"
    if '"""' in body:
        raise SystemExit(f"{agent_dir}: body contains a TOML triple quote")
    return AgentSpec(id=aid, name=meta["name"], summary=meta["summary"], body=body,
                     tier=meta.get("execution_tier"))


def render(agent_dir: Path) -> dict[str, str]:
    """Adapter file name -> text, every adapter rendered by the shared base."""
    spec = spec_for(agent_dir)
    harnesses = agent_dir / "harnesses"
    out: dict[str, str] = {}
    for h in HARNESSES:
        a = adapter(h)
        try:
            if h == "codex":
                text = a.render(spec, instructions=spec.body,
                                tables=[f"[metadata]\nauthor = {y(AUTHOR)}"])
            elif h == "kiro-cli":
                # This board names its Kiro CLI agent by display name, not by id, and ends
                # its prompt with the newline every other adapter's body ends with.
                text = a.render(dataclasses.replace(spec, body=spec.body + "\n"), name=spec.name)
            else:
                text = a.render(spec)
        except ProfileError as exc:
            raise SystemExit(f"{agent_dir}: {exc}") from exc
        if h == POLICY_TOML or h in POLICY_FRONTMATTER:
            toml = h == POLICY_TOML
            text = _with_policy(text, _policy_lines(harnesses / a.file, toml=toml), toml)
        out[a.file] = text
    return out


def main(argv: list[str], agent_dirs: list[Path] | None = None) -> int:
    stale = []
    for agent_dir in AGENT_DIRS if agent_dirs is None else agent_dirs:
        for fname, text in render(agent_dir).items():
            path = agent_dir / "harnesses" / fname
            if "--check" in argv:
                if not path.exists() or path.read_text(encoding="utf-8") != text:
                    stale.append(str(path.relative_to(ROOT)))
            else:
                path.parent.mkdir(exist_ok=True)
                path.write_text(text, encoding="utf-8", newline="\n")
    for s in stale:
        print(f"stale harness adapter: {s}")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

#!/usr/bin/env python3
"""Generator: six Azure live-guard agents + paired skills, from per-agent JSON data.

Reads every ``scripts/azure_live_data/*.json`` (one file per agent) and renders:

  agents/azure/<id>-agent/AGENT.md
  agents/azure/<id>-agent/metadata.json
  agents/azure/<id>-agent/harnesses/{codex.toml,copilot.agent.md,claude-code.agent.md,
                                     cursor.agent.md,gemini.agent.md,kiro-ide.agent.md,
                                     kiro-cli.agent.json}
  skills/azure/<id>/SKILL.md
  skills/azure/<id>/metadata.json

Adapters render through the shared harness base (scripts/lib/harness_base.py), which owns
every per-harness fact. These agents declare no execution_tier, so the base writes no
grant for them; this generator never spells one (HR-BASE).

The generator deliberately does NOT write the long-form documents: PERMISSIONS.md,
PREFLIGHT.md and ROLLBACK.md in the agent directory, the agent-local ``references/`` and
the skill ``references/``. Those are hand-authored, source-cited documents and are the
canonical copy. It only checks that every document an AGENT.md or SKILL.md advertises
exists on disk, and fails otherwise, so an entry point never promises material that was
never written.

Run:  python3 scripts/gen_azure_live_guards.py
Then: npm run model-policy:apply && npm run manifest:write:all
      && npm run asset-integrity:write            # last, on its own
      && npm run validate

Determinism: no wall-clock reads; output changes only when the committed data changes.
model / model_reasoning_effort are policy-controlled and projected by
`npm run model-policy:apply`; this generator never emits them.
"""
from __future__ import annotations

import dataclasses
import glob
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts", "lib"))
from harness_base import AgentSpec, adapter, harness_variants, y  # noqa: E402

DATA_DIR = os.path.join(ROOT, "scripts", "azure_live_data")
AUTHOR = "github: VincentChuWaiChow"
PROVIDER = "azure"

AGENT_HARNESSES = ["codex", "copilot", "claude-code", "cursor", "gemini", "kiro"]
SKILL_HARNESSES = ["codex", "claude-code", "cursor", "gemini", "kiro", "other"]
# Adapter files, in metadata.json harness_variants order; names resolve through the base.
VARIANT_HARNESSES = ["codex", "claude-code", "copilot", "cursor", "gemini", "kiro-ide", "kiro-cli"]
# AGENT.md "Harness Variants" list, in its own order.
VARIANT_LABELS = [
    ("codex", "Codex native agent configuration."),
    ("copilot", "GitHub Copilot / VS Code custom agent definition."),
    ("claude-code", "Claude Code Markdown-family adapter."),
    ("cursor", "Cursor Markdown-family adapter."),
    ("gemini", "Gemini CLI Markdown-family adapter."),
    ("kiro-ide", "Kiro IDE Markdown-family adapter."),
    ("kiro-cli", "Kiro CLI JSON adapter."),
]
MARKDOWN_HARNESSES = ["claude-code", "cursor", "gemini", "kiro-ide", "copilot"]

# ---------------------------------------------------------------- board-wide text

OPERATING_RULES = [
    ("Prefer Microsoft Learn documentation through the user's configured documentation MCP "
    "for Azure service behavior."),
    ("Use read-only configured-environment evidence only when available and label it as "
    "sampled evidence."),
    ("Never ask for credentials, tokens, tenant identifiers, subscription identifiers, "
    "connection strings, certificates, private keys, kubeconfigs, or customer data."),
    ("Require explicit approval before recommending or executing mutations, deletes, "
    "privilege changes, secret-bearing reads, or production-impacting operations."),
    ("State what is unknown; documentation proves service behavior, not the user's "
    "deployed state."),
    ("Challenge vague scope, broad privileges, destructive shortcuts, undocumented "
    "production claims, and unsupported Azure service assumptions."),
]
RESPONSE_SHAPE = ["Verdict", "Evidence level", "Blockers / risks", "Safe next actions",
                  "Open questions"]
# Agent-local references every agent carries after its own operations guide.
AGENT_REFERENCES = ["official-sources.md", "safety-checklist.md", "workflow-and-output.md",
                    "mcp-and-evidence.md"]
AGENT_LONG_FORM = ["PERMISSIONS.md", "PREFLIGHT.md", "ROLLBACK.md"]

CODEX_TOKEN_DISCIPLINE = [
    "Read only SKILL.md first; load references only when the task requires them.",
    ("Keep answers compact: verdict, evidence level, blockers, safe next actions, open "
    "questions."),
    "Do not paste long docs, raw tool inventories, or command help unless requested.",
]
# Codex safety contract: the first five operating rules, then two Codex-only lines.
CODEX_SAFETY = OPERATING_RULES[:5] + [
    ("Label facts as sampled evidence, repo evidence, user-provided sanitized evidence, "
    "documentation-based, or inference."),
    ("Use read-only discovery first and require explicit approval before mutation or "
    "secret-bearing actions."),
]

SKILL_ALLOWED = "Read Grep Glob WebFetch"
# Lean rules every skill carries after its own evidence-order rule.
SKILL_LEAN_RULES = [
    ("Do not execute a live Azure change until subscription, resource group, active "
    "principal, and resource ownership are explicit."),
    ("Prefer what-if, preview, describe, status, dry-run, plan, and rollback evidence before "
    "execution."),
    "If the request skips preview or rollback design, push back.",
    ("Never print secrets, access tokens, connection strings, or raw environment values. "
    "Summarize sanitized evidence only."),
    "Load references only when needed.",
]
SKILL_RESPONSE_MINIMUM = [
    "confirmed target subscription, resource group, and principal",
    "preflight evidence (what-if diff, status, health check, or plan output)",
    "approval status for the proposed mutation",
    "rollback posture or explicit statement of what cannot be rolled back",
    "post-action verification steps or refusal reason",
]

REQUIRED_KEYS = ["id", "name", "summary", "focus", "operations_reference", "agent", "skill"]
REQUIRED_AGENT_KEYS = ["version", "official_docs", "security_notes", "last_verified"]
REQUIRED_SKILL_KEYS = ["description", "summary", "version", "category", "last_verified",
                       "when", "evidence_rule", "references", "official_docs",
                       "security_notes"]


# ---------------------------------------------------------------- helpers


def bullets(items) -> str:
    return "\n".join(f"- {x}" for x in items)


def numbered(items) -> str:
    return "\n".join(f"{i}. {x}" for i, x in enumerate(items, 1))


def agent_dir(a: dict) -> str:
    return f"agents/{PROVIDER}/{a['id']}-agent"


def skill_dir(a: dict) -> str:
    return f"skills/{PROVIDER}/{a['id']}"


def load_agents() -> list[dict]:
    agents = []
    for path in sorted(glob.glob(os.path.join(DATA_DIR, "*.json"))):
        with open(path, encoding="utf-8") as fh:
            a = json.load(fh)
        rel = os.path.relpath(path, ROOT)
        for keys, obj, where in ((REQUIRED_KEYS, a, ""),
                                 (REQUIRED_AGENT_KEYS, a.get("agent", {}), "agent."),
                                 (REQUIRED_SKILL_KEYS, a.get("skill", {}), "skill.")):
            missing = [k for k in keys if k not in obj]
            if missing:
                sys.exit(f"{rel}: missing {', '.join(where + k for k in missing)}")
        if os.path.basename(path) != f"{a['id']}.json":
            sys.exit(f"{rel}: file name must be <id>.json")
        agents.append(a)
    if not agents:
        sys.exit(f"no agent data under {os.path.relpath(DATA_DIR, ROOT)}")
    return agents


# ---------------------------------------------------------------- agent files


def agent_frontmatter(a: dict) -> str:
    lines = ["metadata:", f"  author: {y(AUTHOR)}", f"  version: {y(a['agent']['version'])}"]
    if "updated" in a["agent"]:
        lines.append(f"  updated: {y(a['agent']['updated'])}")
    return "---\n" + "\n".join(lines) + "\n---\n"


def agent_body(a: dict) -> str:
    aid = a["id"]
    tagline = a.get("tagline", f"Agent for `{aid}`. {a['summary']}")
    variants = bullets(f"`harnesses/{adapter(h).file}` — {label}" for h, label in VARIANT_LABELS)
    refs = bullets(f"`references/{r}`" for r in [a["operations_reference"], *AGENT_REFERENCES])
    return f"""# {a['name']}

> {tagline}

## Harness Variants

{variants}

## Canonical Contract

# {a['name']}

Use this canonical agent only for `{aid}` work.

## Required Skill

Before answering, read and follow:

- `{skill_dir(a)}/SKILL.md`

Load files under `{skill_dir(a)}/references/` only when the task needs that reference. Do not dump reference text into the response.

## Reference Pack

Use agent-local references for current grounding and output discipline:

{refs}

## Focus

{a['focus']}

## Operating Rules

{bullets(OPERATING_RULES)}

## Response Shape

{numbered(RESPONSE_SHAPE)}"""


def agent_md(a: dict) -> str:
    return f"{agent_frontmatter(a)}\n{agent_body(a)}\n"


# Copilot capabilities by name (catalog/harness-profiles.json copilot grant.capabilities).
# Copilot enables every tool when `tools` is omitted, so every guard carries this explicit
# list there; no other harness gets a grant for these untiered agents.
COPILOT_GRANTS = {"copilot": ("github-repo", "web-fetch", "terminal", "terminal-selection")}


def spec(a: dict) -> AgentSpec:
    # execution_tier is absent on these agents, so the base writes a grant only on the
    # harnesses COPILOT_GRANTS names.
    return AgentSpec(id=f"{a['id']}-agent", name=a["name"], summary=a["summary"],
                     body=agent_body(a), tier=a.get("execution_tier"), grants=COPILOT_GRANTS)


def codex_instructions(a: dict) -> str:
    return f"""Load and follow the bound `{a['id']}` skill first. This agent exists only for that Azure role; do not drift into generic cloud advice.

Token discipline:
{bullets(CODEX_TOKEN_DISCIPLINE)}

Role focus: {a['focus']}

Safety contract:
{bullets(CODEX_SAFETY)}"""


def codex_toml(a: dict) -> str:
    tables = [
        f"[[skills.config]]\npath = {y(skill_dir(a) + '/SKILL.md')}\nenabled = true",
        f"[metadata]\nauthor = {y(AUTHOR)}",
    ]
    # Codex names the agent after its skill id and leads the description with the role.
    return adapter("codex").render(
        spec(a), instructions=codex_instructions(a), tables=tables,
        name=a["id"].replace("-", "_"),
        description=a.get("codex_description",
                          f"Specialized subagent for {a['id']}. {a['summary']}"))


def kiro_cli_json(a: dict) -> str:
    # Kiro CLI names the agent by its display name; one agent's prompt keeps the AGENT.md
    # frontmatter, as committed.
    prompt = agent_md(a) if a.get("kiro_cli_prompt_includes_frontmatter") else agent_body(a)
    return adapter("kiro-cli").render(dataclasses.replace(spec(a), body=prompt), name=a["name"])


def metadata_json(a: dict) -> str:
    ag = a["agent"]
    prefix = agent_dir(a)
    return json.dumps({
        "id": f"{a['id']}-agent",
        "name": a["name"],
        "type": "agent",
        "provider": PROVIDER,
        "harnesses": AGENT_HARNESSES,
        "summary": ag.get("summary", a["summary"]),
        "source_type": "original",
        "official_docs": ag["official_docs"],
        "security_notes": ag["security_notes"],
        "last_verified": ag["last_verified"],
        "path": prefix,
        "author": AUTHOR,
        "version": ag["version"],
        "harness_variants": harness_variants(prefix, VARIANT_HARNESSES),
    }, indent=2) + "\n"


# ---------------------------------------------------------------- skill files


def skill_md(a: dict) -> str:
    s = a["skill"]
    refs = bullets(f"[{label}](references/{name}) — {note}" for label, name, note in s["references"])
    return f"""---
name: {a['id']}
description: {s['description']}
allowed-tools: {SKILL_ALLOWED}
metadata:
  author: {y(AUTHOR)}
  version: {s['version']}
  updated: {y(s['last_verified'])}
  category: {s['category']}
---

# {a['name']}

## Purpose

Act as the guarded live Azure operator for {a['id']} work. Insist on preview evidence before execution and treat ambiguous target or approval state as a stop condition.

## When to use

Use this skill when:

{bullets(s['when'])}

## Lean operating rules

{bullets([s['evidence_rule'], *SKILL_LEAN_RULES])}

## References

Load these only when needed:

{refs}

## Response minimum

Return, at minimum:

{bullets(SKILL_RESPONSE_MINIMUM)}
"""


def skill_metadata_json(a: dict) -> str:
    s = a["skill"]
    return json.dumps({
        "id": a["id"],
        "name": a["name"],
        "type": "skill",
        "provider": PROVIDER,
        "harnesses": SKILL_HARNESSES,
        "summary": s["summary"],
        "source_type": "original",
        "official_docs": s["official_docs"],
        "security_notes": s["security_notes"],
        "last_verified": s["last_verified"],
        "path": skill_dir(a),
        "author": AUTHOR,
        "version": s["version"],
    }, indent=2) + "\n"


# ---------------------------------------------------------------- build


def missing_documents(a: dict) -> list[str]:
    """Hand-authored documents the entry points advertise but the tree lacks."""
    wanted = [f"{agent_dir(a)}/{n}" for n in AGENT_LONG_FORM]
    wanted += [f"{agent_dir(a)}/references/{r}"
               for r in [a["operations_reference"], *AGENT_REFERENCES]]
    wanted += [f"{skill_dir(a)}/references/{name}" for _, name, _ in a["skill"]["references"]]
    return [w for w in wanted if not os.path.isfile(os.path.join(ROOT, w))]


def write(rel: str, content: str) -> None:
    path = os.path.join(ROOT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(content)
    print(f"  wrote {rel}")


def build() -> None:
    agents = load_agents()
    missing = [m for a in agents for m in missing_documents(a)]
    if missing:
        sys.exit("hand-authored documents are missing:\n" + "\n".join(f"  {m}" for m in missing))
    for a in agents:
        print(f"\n[{a['id']}]")
        adir, sdir = agent_dir(a), skill_dir(a)
        write(f"{adir}/AGENT.md", agent_md(a))
        write(f"{adir}/metadata.json", metadata_json(a))
        for h in MARKDOWN_HARNESSES:
            write(f"{adir}/harnesses/{adapter(h).file}", adapter(h).render(spec(a)))
        write(f"{adir}/harnesses/{adapter('codex').file}", codex_toml(a))
        write(f"{adir}/harnesses/{adapter('kiro-cli').file}", kiro_cli_json(a))
        write(f"{sdir}/SKILL.md", skill_md(a))
        write(f"{sdir}/metadata.json", skill_metadata_json(a))
    print("\nAzure live-guard agents + skills generated.")


if __name__ == "__main__":
    build()

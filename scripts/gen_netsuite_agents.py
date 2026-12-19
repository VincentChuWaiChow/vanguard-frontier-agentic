#!/usr/bin/env python3
"""Generator: NetSuite agents + companion skills from per-agent JSON data files.

Reads every `scripts/netsuite_data/agents/*.json` (one file per agent, authored to
`tmp/netsuite-build/DATA-CONTRACT.md`) and emits, following the salesforce
static-review (T0) house style:

  agents/netsuite/<id>/AGENT.md
  agents/netsuite/<id>/metadata.json
  agents/netsuite/<id>/LEAST-PRIVILEGES.md
  agents/netsuite/<id>/harnesses/{codex.toml,copilot.agent.md,claude-code.agent.md,
                                  cursor.agent.md,gemini.agent.md,kiro-ide.agent.md,
                                  kiro-cli.agent.json}
  agents/netsuite/<id>/README.md            (maestro only)
  skills/netsuite/<skill-id>/SKILL.md
  skills/netsuite/<skill-id>/metadata.json
  skills/netsuite/<skill-id>/references/*.md
  skills/netsuite/<skill-id>/references/operating-contract.md  (workflow, evidence hierarchy,
                                  T0 contract; keeps SKILL.md within HR-SIZE)

Harness adapters are rendered by the shared harness base (scripts/lib/harness_base.py,
facts in catalog/harness-profiles.json): this generator supplies each agent's id, name,
summary, body and tier, and never spells a grant. The maestro's dispatch-plan line is
built from MAESTRO_PLAN_SENTENCE. Hand-tightened text that the committed files carry is
data, not code: the maestro README's usage guide lives in
scripts/netsuite_data/maestro-readme-usage.md, and a companion skill may set
``frontmatter_description`` for its SKILL.md (metadata.json keeps ``description``).

Run:  python3 scripts/gen_netsuite_agents.py
Then: python3 scripts/update-catalog-new-agents.py --provider netsuite && npm run manifest:write:all
      && npm run model-policy:apply
      && python3 tests/validate-asset-integrity.py --write && npm run validate

Determinism: no wall-clock reads. model / model_reasoning_effort are policy-controlled and
projected by `npm run model-policy:apply`; this generator never emits them.
"""
from __future__ import annotations

import glob
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts", "lib"))
from harness_base import (  # noqa: E402  (scripts/lib is not a package)
    MAESTRO_PLAN_SENTENCE, STATIC, AgentSpec, adapter, harness_variants, y,
)
DATA_DIR = os.path.join(ROOT, "scripts", "netsuite_data", "agents")
MAESTRO_README_USAGE = os.path.join(ROOT, "scripts", "netsuite_data", "maestro-readme-usage.md")
DATE = "2026-06-09"
AUTHOR = "github: VincentChuWaiChow"
VERSION = "0.1.0"
# Every NetSuite agent is T0 static review; metadata.json and the adapters share this tier.
EXECUTION_TIER = STATIC
# Copilot capabilities by name (catalog/harness-profiles.json copilot grant.capabilities):
# this board's adapters keep the read-only web fetch they have always carried there.
COPILOT_GRANTS = {"copilot": ("web-fetch",)}
# Adapter files each agent carries, in metadata.json order (names resolve through the
# shared harness profiles).
VARIANT_HARNESSES = ["codex", "copilot", "claude-code", "cursor", "gemini", "kiro-ide", "kiro-cli"]

# ---------------------------------------------------------------- helpers


def bullets(items) -> str:
    return "\n".join(f"- {x}" for x in (items or []))


def numbered(items) -> str:
    return "\n".join(f"{i}. {x}" for i, x in enumerate(items or [], 1))


def write(path: str, content: str) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", newline="\n") as f:
        f.write(content)
    print(f"  wrote {path.replace(ROOT + '/', '')}")


def load_agents() -> list[dict]:
    files = sorted(glob.glob(os.path.join(DATA_DIR, "*.json")))
    agents = []
    for fp in files:
        with open(fp) as f:
            agents.append(json.load(f))
    return agents


# ---------------------------------------------------------------- agent body (shared by harnesses)


def plan_line() -> str:
    """The maestro's dispatch-plan paragraph, built from the shared base sentence."""
    return "CRITICAL — " + MAESTRO_PLAN_SENTENCE[0].lower() + MAESTRO_PLAN_SENTENCE[1:]


def agent_body(a: dict, *, plan: bool = True) -> str:
    """Canonical agent contract body — used in AGENT.md and all markdown harnesses.

    A maestro's harness bodies open with the dispatch-plan paragraph; AGENT.md carries it
    once, in its own header, so its Canonical Contract copy passes ``plan=False``.
    """
    aid = a["id"]
    skill = a.get("companion_skill")
    parts = [f"# {a['name']}", ""]
    if plan and a.get("is_maestro"):
        parts += [plan_line(), ""]
    parts += [f"Use this canonical agent only for `{aid}` work.", ""]
    if a.get("is_maestro"):
        parts += [
            "## Required Skills",
            "",
            "Before answering, read and follow:",
            "",
            "- `skills/cross-functional/netsuite-routing-protocol/SKILL.md`",
            "",
        ]
    elif skill:
        parts += [
            "## Required Skill",
            "",
            "Before answering, read and follow:",
            "",
            f"- `skills/netsuite/{skill['id']}/SKILL.md`",
            "",
            f"Load files under `skills/netsuite/{skill['id']}/references/` only when the task "
            "needs that reference. Do not dump reference text into the response.",
            "",
        ]
    parts += ["## Mission", "", a.get("mission", a.get("focus", "")), ""]
    if a.get("scope_owned"):
        parts += ["## Scope Owned", "", bullets(a["scope_owned"]), ""]
    if a.get("out_of_scope"):
        parts += ["## Out of Scope", "", bullets(a["out_of_scope"]), ""]
    if a.get("cert_alignment"):
        parts += ["## NetSuite Certification / Role Alignment", "", a["cert_alignment"], ""]
    if a.get("required_inputs"):
        parts += ["## Required Inputs", "", bullets(a["required_inputs"]), ""]
    parts += ["## Operating Rules", "", bullets(a.get("operating_rules", [])), ""]
    if a.get("evidence_requirements"):
        parts += ["## Evidence Requirements", "", bullets(a["evidence_requirements"]), ""]
    parts += ["## Refusal Triggers", "", bullets(a.get("refusal_triggers", [])), ""]
    parts += ["## Escalation Triggers", "", bullets(a.get("escalation_triggers", [])), ""]
    parts += [
        "## Permission / Tooling Posture",
        "",
        (
            "Static review only. Never invokes NetSuite SuiteTalk/REST/SOAP APIs, SuiteScript, "
            "SDF, or account credentials. Works from sanitized configuration excerpts. Does not "
            "approve, deploy, or mutate any NetSuite account. Routes every live-account change to "
            "`netsuite-live-org-mutation-guard-agent` with a named human decision owner."
        ),
        "",
        "## Output Format",
        "",
        numbered([
            (
                "Verdict (Critical / High / Medium / Low / Unknown — Unknown when account type, "
                "subsidiary, or material facts are absent)"
            ),
            "Brutal assessment (what is wrong or unproven)",
            (
                "Facts (label each [LIVE_EVIDENCE] / [REPOSITORY_EVIDENCE] / [USER_PROVIDED] / "
                "[OFFICIAL_DOCUMENTATION] / [INFERENCE] / [UNVERIFIED])"
            ),
            "Assumptions",
            "Findings with risk ratings",
            "Adversarial stress test",
            "Least-privilege posture (custom role, never Administrator)",
            "Safe next actions",
            "Escalation trigger (named target agent + human owner)",
            "Open questions",
        ]),
    ]
    return "\n".join(parts)


# ---------------------------------------------------------------- agent files


def agent_md(a: dict) -> str:
    return (
        "---\n"
        "metadata:\n"
        f'  author: "{AUTHOR}"\n'
        f'  version: "{VERSION}"\n'
        "---\n\n"
        f"# {a['name']}\n\n"
        + (f"{plan_line()}\n\n" if a.get("is_maestro") else "")
        + f"> Agent for `{a['id']}`. {a['summary']}\n\n"
        "## Harness Variants\n\n"
        "- `harnesses/codex.toml` — Codex native agent configuration.\n"
        "- `harnesses/copilot.agent.md` — GitHub Copilot / VS Code custom agent definition.\n"
        "- `harnesses/claude-code.agent.md` — Claude Code Markdown-family adapter.\n"
        "- `harnesses/cursor.agent.md` — Cursor Markdown-family adapter.\n"
        "- `harnesses/gemini.agent.md` — Gemini CLI Markdown-family adapter.\n"
        "- `harnesses/kiro-ide.agent.md` — Kiro IDE Markdown-family adapter.\n"
        "- `harnesses/kiro-cli.agent.json` — Kiro CLI JSON adapter.\n\n"
        "## Canonical Contract\n\n"
        f"{agent_body(a, plan=False)}\n"
    )


def agent_metadata(a: dict) -> str:
    companion = []
    if a.get("companion_skill"):
        companion = [a["companion_skill"]["id"]]
    aid = a["id"]
    hv = harness_variants(f"agents/netsuite/{aid}", VARIANT_HARNESSES)
    return json.dumps({
        "id": aid,
        "name": a["name"],
        "type": "agent",
        "provider": "netsuite",
        "harnesses": ["codex", "copilot", "claude-code", "cursor", "gemini", "kiro"],
        "harness_variants": hv,
        "summary": a["summary"],
        "source_type": a.get("source_type", "original"),
        **({"source_attribution": a["source_attribution"]} if a.get("source_attribution") else {}),
        "official_docs": a["official_docs"],
        "security_notes": a["security_notes"],
        "last_verified": DATE,
        "path": f"agents/netsuite/{aid}/",
        "companion_skills": companion,
        "execution_tier": EXECUTION_TIER,
        "lifecycle": "experimental",
        "author": AUTHOR,
        "version": VERSION,
    }, indent=2) + "\n"


def least_privileges_md(a: dict) -> str:
    lp = a.get("least_privilege", {}) or {}
    perms = lp.get("permissions", [])
    perm_lines = "\n".join(
        f"- **{p.get('name','?')}** ({p.get('level','View')}) — {p.get('why','')}" for p in perms
    ) or "- No standing NetSuite permissions required (static review of sanitized excerpts only)."
    forbidden = bullets(lp.get("forbidden", ["Administrator role"])) or "- Administrator role"
    skill = a.get("companion_skill")
    companion_line = (
        f"`{skill['id']}` — {skill.get('name','companion skill')}" if skill else "None (router/structural role)."
    )
    return (
        f"# Least-privilege NetSuite posture for {a['name']}\n\n"
        "## Execution tier\n\n"
        "**T0 — Static Review**\n\n"
        'Rationale: `execution_tier: "static-review"` declared in `metadata.json`. This agent '
        "reviews sanitized configuration excerpts and never holds a live NetSuite session.\n\n"
        "## Identity model\n\n"
        "No live NetSuite identity is required for the agent itself. When a human operator acts on "
        "this agent's review, they SHOULD use the least-privilege custom role below — never the "
        "Administrator role.\n\n"
        "## Recommended custom role\n\n"
        f"- **Custom role name:** {lp.get('custom_role_name', 'NetSuite Reviewer (custom)')}\n"
        f"- **Copy from standard role:** {lp.get('based_on_standard_role', 'a relevant standard role')} "
        "(NetSuite guidance: start from a copy of a standard role, then remove unneeded permissions).\n"
        f"- **Modules in scope:** {', '.join(lp.get('modules', []) or ['scoped to remit'])}\n"
        f"- **Two-Factor Authentication required:** {'Yes' if lp.get('requires_2fa') else 'Per account policy'}\n\n"
        "### Minimal permissions\n\n"
        f"{perm_lines}\n\n"
        "## Forbidden\n\n"
        f"{forbidden}\n\n"
        "## Blast-radius bound\n\n"
        "Even if fully compromised, this agent cannot mutate a NetSuite account: it has no live "
        "session, no API tokens, and no SDF deploy rights. It can only produce review text.\n\n"
        "## Refusal triggers\n\n"
        f"{bullets(a.get('refusal_triggers', []))}\n\n"
        "## Escalation path\n\n"
        "Route all live-account changes to `netsuite-live-org-mutation-guard-agent` with a named "
        "human decision owner and a structured case capsule.\n\n"
        "## Role creation steps\n\n"
        + numbered([
            "In the target SANDBOX, copy the standard role named above to a new custom role.",
            "Remove every permission not listed under Minimal permissions.",
            "Add only the listed permissions at the stated access level.",
            "Confirm the role is NOT Administrator and grants no global/cross-subsidiary access beyond remit.",
            "Enable 2FA enforcement if the role touches privileged permissions.",
            "Test in sandbox, then assign to the integration/review user; monitor for least-privilege drift.",
        ])
        + "\n\n## Companion skill\n\n"
        f"{companion_line}\n"
    )


# --------------------- harness adapters (rendered by the shared harness base)


def spec(a: dict) -> AgentSpec:
    return AgentSpec(id=a["id"], name=a["name"], summary=a["summary"], body=agent_body(a),
                     tier=EXECUTION_TIER, grants=COPILOT_GRANTS)


def codex_toml(a: dict) -> str:
    skill = a.get("companion_skill")
    rules = "\n".join(a.get("operating_rules", [])[:8]) or "- Static review only."
    instr = (
        (f"{plan_line()}\n\n" if a.get("is_maestro") else "")
        + (f"Load and follow the bound `{skill['id']}` skill first.\n\n" if skill else "")
        + "Token discipline:\n"
        "- Read only SKILL.md first; load references only when the task requires them.\n"
        "- Keep answers compact: verdict, assessment, facts, assumptions, findings, stress test, "
        "least-privilege posture, safe next actions, escalation, open questions.\n\n"
        f"Role focus: {a.get('focus', a['summary'])}\n\n"
        "Safety contract:\n"
        f"{rules}\n"
        "- Static review only; never invokes NetSuite APIs, SuiteScript, SDF, or credentials.\n"
        "- Never depends on the Administrator role; recommends least-privilege custom roles.\n"
        "- Routes all live-account changes to netsuite-live-org-mutation-guard-agent.\n"
        "- Rate every finding Critical / High / Medium / Low / Unknown."
    )
    tables = ["\n".join(["[metadata]", f"author = {y(AUTHOR)}", f"version = {y(VERSION)}"])]
    if skill:
        skill_path = f"skills/netsuite/{skill['id']}/SKILL.md"
        tables.append("\n".join(["[[skills.config]]", f"path = {y(skill_path)}", "enabled = true"]))
    return adapter("codex").render(spec(a), instructions=instr, tables=tables)


def render_adapter(harness: str, a: dict) -> str:
    if harness == "codex":
        return codex_toml(a)
    return adapter(harness).render(spec(a))


def maestro_readme_usage() -> str:
    """Hand-written usage guide (examples, evidence hierarchy, refusal contract)."""
    with open(MAESTRO_README_USAGE, encoding="utf-8") as f:
        return f.read()


def maestro_readme(a: dict, agents: list[dict]) -> str:
    rows = []
    for x in agents:
        if x.get("is_maestro") or x.get("is_live_guard"):
            continue
        dk = x.get("domain_key", x["id"])
        kws = ", ".join(x.get("routing_keywords", [])[:6])
        rows.append(f"| `{dk}` | `{x['id']}` | {kws} |")
    table = "\n".join(rows)
    return (
        "# NetSuite Maestro Agent\n\n"
        "Entry point for the NetSuite domain. Classifies a NetSuite matter and routes it to the "
        "right specialist agent, or gates it to the live-operation guard. Classification and "
        "routing only — never executes or recommends executing a live NetSuite mutation.\n\n"
        "---\n\n"
        "## How routing works\n\n"
        "### Required skills\n\n"
        "- `skills/cross-functional/netsuite-routing-protocol/SKILL.md`\n\n"
        "### Routing modes\n\n"
        "- `single` — one specialist owns the matter.\n"
        "- `parallel (N)` — multiple domains co-own; escalate conflicts.\n"
        "- `live-guard-gate` — any live-account mutation intent; routes to the live-operation guard.\n"
        "- `unclassified` — insufficient signal; ask for sanitized evidence.\n\n"
        "### Escalation gates\n\n"
        "- Financial close / posting / revenue recognition impact → audit-controls-sox agent.\n"
        "- Cross-subsidiary (OneWorld) boundary risk → oneworld-multisubsidiary agent.\n"
        "- AI Connector / MCP tool scope → ai-connector-mcp agent.\n"
        "- Any live mutation → netsuite-live-org-mutation-guard-agent (named human owner).\n\n"
        "---\n\n"
        "## The NetSuite domain taxonomy\n\n"
        "| Domain | Primary agent | Typical signals |\n|---|---|---|\n"
        f"{table}\n\n"
        "Structural roles (excluded from keyword routing):\n\n"
        "| Role | Agent | Function |\n|---|---|---|\n"
        "| Maestro | `netsuite-maestro-agent` | Classify + route only |\n"
        "| Live Guard | `netsuite-live-org-mutation-guard-agent` | Gate all live mutations |\n\n"
        "---\n\n"
        "## What the maestro will refuse\n\n"
        "- Requests for account credentials, tokens, or the Administrator role.\n"
        "- Direct execution of any live NetSuite mutation.\n"
        "- Claiming a Coming-Soon certification is available.\n\n"
        "---\n\n"
        f"{maestro_readme_usage()}"
        "## Eval coverage\n\n"
        "Routing is covered by `tests/fixtures/netsuite-maestro-routing/`. Run "
        "`npm run validate:maestro-routing`.\n\n"
        "---\n\n"
        "Part of the Vanguard Frontier Agentic NetSuite portfolio.\n"
    )


# ---------------------------------------------------------------- skill files


MAX_SKILL_LINES = 70  # docs/harness-authoring-rules.md HR-SIZE, whole file
CONTRACT_FILE = "operating-contract.md"
T0_CONTRACT = "No account connection, no OAuth, no secrets. Output is draft review text for a human owner."
EVIDENCE_HIERARCHY = (
    "LIVE_EVIDENCE > REPOSITORY_EVIDENCE > USER_PROVIDED > OFFICIAL_DOCUMENTATION > "
    "INFERENCE > UNVERIFIED > BLOCKED"
)
HARD_STOP_RULES = [
    "Static review only; never connect to a live NetSuite account or invoke APIs/SuiteScript/SDF.",
    "Never request or accept credentials, tokens, or secrets.",
    "Never depend on the Administrator role; recommend least-privilege custom roles (note 2FA).",
    "Prefer OAuth 2.0 (REST/RESTlets/SuiteAnalytics Connect) over SOAP; treat SOAP as a migration risk.",
    "Never claim a Coming-Soon certification is available.",
]


def declared_refs(s: dict) -> list[dict]:
    """The skill's data-declared references, failing closed on a generator-owned name.

    build() writes the declared references and then CONTRACT_FILE into the same
    directory, so a declared operating-contract.md would be silently overwritten
    (and listed twice in the SKILL.md index). Exit instead, like the Databricks and
    Snowflake generators, before any file of the skill is written.
    """
    refs = s.get("references") or []
    for r in refs:
        f = r.get("file")
        # A bare file name only: a path such as ./operating-contract.md or ../SKILL.md
        # would reach the same file, or leave references/, while dodging the name check.
        if not isinstance(f, str) or not f or f != f.strip() or os.path.basename(f) != f \
                or f in (".", ".."):
            sys.exit(f"ERROR {s['id']}: reference file {f!r} must be a bare file name.")
        # casefold: on a case-insensitive filesystem Operating-Contract.md is the same file.
        if f.casefold() == CONTRACT_FILE.casefold():
            sys.exit(f"ERROR {s['id']}: data declares generator-owned reference {CONTRACT_FILE}.")
    return refs


def skill_md(a: dict) -> str:
    """SKILL.md: routing, safety and navigation only (HR-SIZE / HR-SAFE).

    Safety stays here: the hard-stop rules, the security notes, the skill's safety
    checklist and its refusal triggers. The workflow, the evidence hierarchy and the
    T0 contract text (restated by the purpose line and the hard-stop rules) move
    verbatim to references/operating-contract.md.
    """
    s = a["companion_skill"]
    refs = declared_refs(s)
    ref_lines = "\n".join(
        [f"- [{CONTRACT_FILE}](references/{CONTRACT_FILE}) — Load when: planning the review "
         "steps, ranking evidence, or confirming the T0 contract."]
        + [f"- [{r['file']}](references/{r['file']}) — {r.get('purpose','')}" for r in refs]
    )
    description = s.get("frontmatter_description", s["description"])
    frontmatter = "---\n" + f"name: {s['id']}\n" + f"description: {y(description)}\n"
    if a.get("source_type") == "adapted":
        frontmatter += "license: UPL-1.0\n"
    text = frontmatter + (
        "allowed-tools: Read Grep Glob\n"
        "metadata:\n"
        f'  author: "{AUTHOR}"\n'
        f'  version: "{VERSION}"\n'
        f'  updated: "{DATE}"\n'
        f"  category: {s.get('category', 'compliance')}\n"
        "  lifecycle: experimental\n"
        "  execution_tier: static-review\n"
        "  mcp_servers: []\n"
        "  oauth_scopes: []\n"
        "  run_as_permissions:\n"
        "    required: []\n"
        "    denied: []\n"
        "---\n\n"
        f"# {s['name']}\n\n"
        f"{a.get('focus', a['summary'])} T0 static review — no NetSuite account connection required; "
        "output is a draft for human review.\n\n"
        "## When This Skill Owns the Task\n\n"
        f"{bullets(s.get('when', []))}\n\n"
        "## Rules — Hard-Stop Constraints\n\n"
        f"{bullets(HARD_STOP_RULES)}\n"
        f"- {a['security_notes']}\n\n"
        "## Safety Checklist\n\n"
        f"{bullets(s.get('safety_checklist', []))}\n\n"
        "## Refusal Triggers\n\n"
        f"{bullets(a.get('refusal_triggers', []))}\n\n"
        "## Reference File Index\n\n"
        f"{ref_lines}\n"
    )
    lines = len(text.splitlines())
    if lines > MAX_SKILL_LINES:
        sys.exit(f"ERROR {s['id']}: SKILL.md would be {lines} lines; the limit is "
                 f"{MAX_SKILL_LINES}. Move detail into references/.")
    return text


def operating_contract_md(a: dict) -> str:
    """Workflow, evidence hierarchy and T0 contract, moved verbatim from SKILL.md."""
    s = a["companion_skill"]
    return (
        "# Operating Contract\n\n"
        "Load when: planning the review steps, ranking evidence, or confirming the T0 contract.\n\n"
        "## Recommended Workflow\n\n"
        f"{numbered(s.get('workflow_steps', []))}\n\n"
        "## Evidence Hierarchy\n\n"
        f"{s.get('evidence_hierarchy_note', EVIDENCE_HIERARCHY)}\n\n"
        "## T0 Contract\n\n"
        f"{T0_CONTRACT}\n"
    )


def skill_metadata(a: dict) -> str:
    s = a["companion_skill"]
    obj = {
        "id": s["id"],
        "name": s["name"],
        "type": "skill",
        "provider": "netsuite",
        "harnesses": ["claude-code", "codex", "cursor", "gemini", "kiro", "other"],
        "summary": s["description"][:300] if len(s["description"]) >= 20 else a["summary"],
        "source_type": a.get("source_type", "original"),
        "category": s.get("category", "compliance"),
        "execution_tier": "static-review",
        "oauth_scopes": [],
        "mcp_servers": [],
        "run_as_permissions": {},
        "sandbox_only": False,
        "production_allowed": True,
        "official_docs": a["official_docs"],
        "security_notes": a["security_notes"],
        "last_verified": DATE,
        "path": f"skills/netsuite/{s['id']}",
        "author": AUTHOR,
        "version": VERSION,
    }
    if a.get("source_attribution"):
        obj["source_attribution"] = a["source_attribution"]
    return json.dumps(obj, indent=2, ensure_ascii=False) + "\n"


def reference_file(a: dict, r: dict) -> str:
    """Generate a focused reference doc."""
    fname = r["file"]
    purpose = r.get("purpose", "")
    if fname == "official-sources.md":
        body = "\n".join(f"- {u}" for u in a["official_docs"])
        return f"# Official Sources\n\n{purpose}\n\nVerified {DATE} against official Oracle/NetSuite documentation:\n\n{body}\n"
    if fname == "least-privilege.md":
        return least_privileges_md(a)  # reuse the same content for the skill reference
    if fname == "safety-checklist.md":
        s = a["companion_skill"]
        return f"# Safety Checklist\n\n{purpose}\n\n{bullets(s.get('safety_checklist', []))}\n\n## Refusal triggers\n\n{bullets(a.get('refusal_triggers', []))}\n"
    if fname == "release-drift.md":
        return (
            f"# Release Drift\n\n{purpose}\n\nNetSuite releases biannually. Content verified {DATE}.\n\n"
            "Release-sensitive items to re-verify each release:\n\n"
            "- SOAP web services removal timeline (REST + OAuth 2.0 recommended for new integrations "
            "from 2026.1; new SOAP integrations blocked at 2027.1).\n"
            "- Certification availability (AI Specialist/Professional and BI & Reporting Professional "
            "are Coming Soon — re-check status).\n"
            "- AI Connector / MCP permission names and role restrictions.\n"
        )
    # topic-specific or unknown reference: emit a focused stub seeded from the agent content
    return (
        f"# {fname.replace('.md','').replace('-',' ').title()}\n\n{purpose}\n\n"
        f"Scope: {a.get('focus', a['summary'])}\n\n"
        f"{bullets(a.get('scope_owned', []))}\n"
    )


# ---------------------------------------------------------------- build


def build() -> None:
    agents = load_agents()
    if not agents:
        print("No agent data files found in scripts/netsuite_data/agents/. Nothing to do.")
        return
    print(f"Generating {len(agents)} NetSuite agents + companion skills...\n")
    for a in agents:
        aid = a["id"]
        adir = os.path.join(ROOT, "agents", "netsuite", aid)
        hdir = os.path.join(adir, "harnesses")
        print(f"[{aid}]")
        write(os.path.join(adir, "AGENT.md"), agent_md(a))
        write(os.path.join(adir, "metadata.json"), agent_metadata(a))
        write(os.path.join(adir, "LEAST-PRIVILEGES.md"), least_privileges_md(a))
        for h in VARIANT_HARNESSES:
            write(os.path.join(hdir, adapter(h).file), render_adapter(h, a))
        if a.get("is_maestro"):
            write(os.path.join(adir, "README.md"), maestro_readme(a, agents))
        # companion skill
        s = a.get("companion_skill")
        if s:
            refs = declared_refs(s)  # fail closed before any file of this skill is written
            sdir = os.path.join(ROOT, "skills", "netsuite", s["id"])
            write(os.path.join(sdir, "SKILL.md"), skill_md(a))
            write(os.path.join(sdir, "metadata.json"), skill_metadata(a))
            for r in refs:
                write(os.path.join(sdir, "references", r["file"]), reference_file(a, r))
            write(os.path.join(sdir, "references", CONTRACT_FILE), operating_contract_md(a))
    print("\nNetSuite agents + skills generated.")


if __name__ == "__main__":
    build()

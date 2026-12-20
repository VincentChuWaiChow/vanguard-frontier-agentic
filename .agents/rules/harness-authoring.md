---
paths:
  - "agents/**"
  - "skills/**"
  - ".claude/skills/**"
  - "plugins/**/SKILL.md"
  - "templates/**"
  - "powers/**/POWER.md"
  - "scripts/**"
  - "catalog/harness-profiles.json"
  - "schemas/harness-profiles.schema.json"
  - "tests/validate-harness-rules.py"
  - "tests/fixtures/harness-rules-baseline.json"
  - "docs/harness-authoring-rules.md"
---

# Harness Authoring Rule

This file is written once, here in `.agents/rules/`; `.claude/rules/` and `.codex/rules/`
hold symlinks to it, never copies. Claude Code loads it through its link when it reads,
writes or edits a path listed above (`paths:` scoping). Codex reads `.codex/rules/` only for
execpolicy `*.rules` files, so it reaches this file through `AGENTS.md` and `CLAUDE.md`.
Follow it whenever you create or change an agent, a skill, a board generator or a harness
fact in this repository, whichever harness you run in. Each line cites the rules in
`docs/harness-authoring-rules.md` that hold its evidence and say how each is enforced. Run
`npm run validate:harness-rules` before you finish, and never add a baseline entry to go
green.

## Every role

- Per-harness facts live once, in `catalog/harness-profiles.json`. Change one there with
  its status and a primary source, then run `npm run harness-profiles:write`; never retype
  a grant, tool list, forbidden key or export path anywhere else (HR-PROFILE).
- Never hand-edit `model`, `model_reasoning_effort`, `model_provider` or `effort` lines
  (HR-MODEL). Ids are slugs (HR-ID).
- This file and `docs/harness-authoring-rules.md` change together (HR-RULE).

## When you write an agent

- Declare `execution_tier` (HR-TIER). A `static-review` agent gets the explicit read-only
  grant its harness profile names in every adapter (a tool list drawn from the allowlist,
  Cursor's `readonly: true`, Codex's `shell_tool = false`) and none of its forbidden keys
  (HR-GRANT). Omitting the grant is never least privilege.
- A runtime agent (any other declared tier) names an explicit, non-empty tool list with no
  wildcard on every harness whose grant is a tool list, and carries none of its profile's
  grant-widening forbidden keys in any adapter; the existing omissions are baselined and may
  only shrink (HR-GRANT-RUNTIME). The gate checks that the list exists, not what it holds:
  what it holds is a review item. Name shell or web access as a profile capability
  (`local-shell`, `web-fetch`) and an MCP tool by server and tool name (`mcp_tools`, or an
  `mcp_sets` entry in the hand-written map), never a server group; an agent with no board
  generator takes its grant from `scripts/runtime_grants/hand-written.json` through
  `scripts/apply_runtime_grants.py`.
- A maestro is `static-review`, holds no dispatch tool on any harness, and carries the base's
  dispatch-plan sentence in every adapter and `AGENT.md` (HR-DISPATCH).
- An agent with a companion skill carries the fail-closed sentence wherever the skill is not
  exported (HR-SKILL).
- Every adapter parses with its harness's own parser, at the path `harness_variants` names
  (HR-PARSE); Codex `developer_instructions` round-trip through TOML (HR-TOML).
- A local workspace writer declares `mutating-runtime`, ships only where its harness profile
  supports writers, names every writer capability there, and leaves command and path limits
  to the host policy in its skill; never give a reviewer or maestro a write tool (HR-WRITE).

## When you write a skill

- `SKILL.md` is at most 70 lines; detail goes into `references/` (HR-SIZE). Safety rules stay
  in `SKILL.md` (HR-SAFE). The skill is self-contained (HR-SELF).
- External claims cite a primary source in the evidence ledger, and version-sensitive API
  claims are checked in Context7 too (HR-CITE). A read-only skill also declares
  `disallowed-tools` (HR-TOOLS).
- Eval inputs hold only what the agent would see (HR-EVAL). Kiro `POWER.md` keeps its five
  fields (HR-KIRO-POWER).

## When you write a board generator

- Supply id, name, summary and body, and render through `adapter(harness).render(...)` from
  `scripts/lib/harness_base.py`; spell no grant of your own, in Python or any other script
  (HR-BASE). For more than the read-only grant on a harness, name a capability its profile
  defines (`grants={"copilot": ("web-fetch",)}`), never a tool. A change to a generator must
  leave every adapter parse-equivalent unless the commit discloses the difference. HR-BASE
  scans source, so passing it proves nothing about the output.
  HR-GRANT, which checks every shipped `static-review` adapter, is the check that holds.
  A runtime agent names a tool list wherever its harness grant is one (HR-GRANT-RUNTIME);
  what the list holds, only review checks.

## When you review

- A delegate's or a refuter's report is a lead: reproduce it before you act on it.
- Reject a grant, tier or profile fact that a gate cannot see but the rule forbids, such as an
  adapter file name assembled from pieces or a list retyped in prose.

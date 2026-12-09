# Harness Authoring Rules for Agents and Skills

> Status: enforced from 2026-12-09 by `npm run validate:harness-rules` (ratchet).
> Sources fetched 2026-12-08 and 2026-12-09; re-check them before changing a rule.

These rules came out of the review of the Rust engineering board (PR 260). Each one closes
a defect that the review actually found in an adapter, a skill, or a generator. They
apply to every new agent and skill. Each rule carries its evidence class: **documented
fact** (an official page, linked) or **repository observation** (this repo's code or
an ADR).

## How the rules are enforced

`tests/validate-harness-rules.py` enforces the rules marked **gated** below as a ratchet:

- It reads each adapter the way the exporter ships it: through the `harness_variants`
  paths in the agent's `metadata.json`, each of which must be
  `agents/<provider>/<id>/harnesses/<file>`. It pairs companion skills the way the
  exporter does: an explicit `companion_skills` list (an empty list means no pair), or
  else the skill directory named after the agent id without `-agent`.
- The baseline in `tests/fixtures/harness-rules-baseline.json` records each problem
  separately (for example `tool:Bash` or `tools:omitted`), not just the file. A new
  problem fails, even in a file that is already baselined.
- A baselined `SKILL.md` that grows past its recorded line count fails.
- A baseline entry that is fixed, or whose agent is gone, fails until
  `python3 tests/validate-harness-rules.py --prune` removes it, so the baseline only
  shrinks.
- Re-tiering or unpairing an agent does not clear its debt. If the rule stops applying to
  an agent that still exists, the gate fails and `--prune` keeps the entry. Fix the
  adapter, or remove the entry in a reviewed hand edit whose commit says why the agent
  changed.
- HR-PARSE failures are never baselined. A broken adapter fails until someone fixes it.
- Nothing adds to the baseline. Listing new debt there to get green is the bypass these
  rules exist to stop. Fix the adapter instead.
- `--report` prints how much legacy debt remains for each rule.

`tests/validate-agent-tool-tiers.py` checks Copilot grants separately. The rules marked
**review** have no gate; a reviewer checks them.

## Skills

| ID | Rule | Enforced |
|---|---|---|
| HR-SIZE | Every `SKILL.md` under `skills/`, `.claude/skills/`, `plugins/` and `templates/` is at most **70 lines**, counting the whole file including frontmatter. Keep the entry point to purpose, triggers, exclusions, workflow, safety rules and a reference-loading map. Move contracts, decision tables, examples and evidence into `references/`. Use many small references, each with a "load when" condition. A symlink under those roots fails, because the gate cannot see past it. | gated |
| HR-SELF | A skill is self-contained. The exporter copies only the skill's own directory, so a skill never links to a sibling skill's files, and every relative link resolves. | Relative links in `SKILL.md` and `references/`: gated by `validate:skill-references`. No sibling dependency: gated only by the Rust board's export test |
| HR-SAFE | Safety rules stay in `SKILL.md`, never only in a reference: no execution, untrusted input handling, no secrets. A reference loads on demand, and a safety rule that never loads protects nothing. | review |
| HR-CITE | Every external claim in a reference cites a primary source in that skill's evidence ledger, with what the source does and does not support. A version-sensitive library or API claim is checked in Context7 as well as against the vendor docs. If a claim cannot be verified, leave it out. | review |
| HR-TOOLS | `allowed-tools` only pre-approves tools. A read-only skill also declares `disallowed-tools` (for example `Write Edit NotebookEdit Bash`), which removes them. In the main conversation, Claude Code clears that removal after the next user message ([skills](https://code.claude.com/docs/en/skills)). | gated only in the Rust and agentic board suites |

## Agents: tool grants per harness

A `static-review` agent gets an explicit read-only grant in every adapter. Leaving the
grant out is never least privilege. On Claude Code and Gemini CLI an omitted grant
inherits every tool, Bash included (documented below). On Codex the sandbox, approval
settings and MCP servers always come from the parent session. What Kiro and Cursor grant
when the field is omitted was not verified, so the rule requires the field there too.

Every agent declares `execution_tier` (**HR-TIER**, gated), because HR-GRANT keys off the
tier. Choosing the tier is a review decision: a reviewer rejects an agent that reads like
static review but claims a runtime tier to avoid HR-GRANT.

A `static-review` adapter also carries no key that adds tools, runs commands or lifts
permission checks outside its grant. The gate rejects `hooks`, `mcpServers` and
`permissionMode` on Claude Code; `hooks` and `mcpServers` on Gemini; and `hooks`,
`mcpServers` and `toolAliases` on Kiro (Markdown and JSON). Codex is not on the list,
because its documentation says those settings in a custom agent file do not override the
parent.

| ID | Harness | Required grant | Evidence |
|---|---|---|---|
| HR-GRANT-CC | Claude Code | `tools:` drawn from `Read, Grep, Glob, WebFetch, WebSearch` | Documented fact: an omitted `tools` field "inherits every tool available to subagents" ([sub-agents](https://code.claude.com/docs/en/sub-agents)) |
| HR-GRANT-GEM | Gemini CLI | `tools:` drawn from `read_file, grep_search, glob, list_directory` | Documented fact: "If omitted, it inherits all tools from the parent session" ([subagents](https://geminicli.com/docs/core/subagents/)). The four names are listed with kind `Read` or `Search` in the [tools reference](https://geminicli.com/docs/reference/tools/). Other tool names are added only with a cited source |
| HR-GRANT-CX | Codex | `[features]` with `shell_tool = false`. Never rely on `sandbox_mode` | **Partial.** Documented fact: "To reduce a custom agent's capabilities, set supported feature keys to `false`", and `features.shell_tool` is one of them. That removes the shell tool only. "Subagents inherit the parent turn's current sandbox and approval settings", MCP servers come from the parent too, and agent instructions "don't create a separate read-only sandbox" ([subagents](https://developers.openai.com/codex/subagents), which now redirects to learn.chatgpt.com) |
| HR-GRANT-CUR | Cursor | `readonly: true`, as a YAML boolean. The string `"true"` fails, and so do YAML 1.1 forms such as `yes` and `on` | **Partial.** Repository observation: `readonly` restricts edits and state-changing shell commands, per the source cited in [execution tiers](execution-tiers.md). Re-checking it on 2026-12-09 failed: Cursor's subagents URLs now redirect to docs.grok.com, so what an omitted grant inherits on Cursor is not verified here |
| HR-GRANT-KIRO | Kiro | `tools:` drawn from `read, web` in both adapters (`kiro-ide.agent.md` frontmatter and `kiro-cli.agent.json`). Never `write`, `shell`, `subagent`, `@builtin` or `*` | Documented fact: `tools` "lists all tools that the agent can potentially use" ([configuration reference](https://kiro.dev/docs/custom-agents/configuration-reference/)). Not verified: that Markdown frontmatter honours the field as the JSON configuration does, and what an omitted field grants. So the rule requires the field in both. ADR 0006 calls the Cilium board's Kiro adapters prompt-only; that remains true of adapters without `tools` |
| HR-GRANT-COP | Copilot | `tools:` read and search aliases only | Gated by `validate:agent-tool-tiers` |

HR-GRANT is **gated** for `static-review` agents on Claude Code, Gemini, Cursor, Kiro and
Codex. A gated grant on Cursor or Codex is still a partial restriction. `read-only-runtime` and `mutating-runtime` agents need grants designed one agent
at a time, so they are reviewed rather than gated. Network tools (`WebFetch`, `web`) are
allowed, matching `validate:agent-tool-tiers`, which reports egress rather than failing
it.

## Agents: behaviour across harnesses

| ID | Rule | Enforced |
|---|---|---|
| HR-DISPATCH | A maestro holds no dispatch tool on any harness, whatever its tier. It returns a dispatch plan (a routing table plus one handoff per specialist), the caller dispatches, and the maestro synthesises only the findings the caller returns. On Claude Code this means an explicit `tools:` without `Agent` or `Task`. The rule covers agent adapters. A maestro's companion skill may list `Agent` in `allowed-tools`: a skill runs in the caller's conversation, and the caller is the one that dispatches. `allowed-tools` only pre-approves a tool and grants nothing to a maestro subagent that lacks it (see HR-TOOLS). Documented fact: in a subagent definition the type list in `Agent(...)` is ignored, so a grant cannot be narrowed to the board's specialists ([sub-agents](https://code.claude.com/docs/en/sub-agents)). Repository observation: decision D-2 in [ADR 0006](adr/0006-cilium-agent-board.md). | gated for Claude Code adapters |
| HR-SKILL | An agent with a companion skill carries this sentence in its Cursor, Kiro IDE and Kiro CLI adapters: "If that skill is not installed in this workspace (some harness exports ship the agent without its companion skill), say so and stop: never substitute a review from memory." Repository observation: `scripts/export-marketplace-agents.mjs` exports Cursor and Kiro agents without skills. | Gated: the whole sentence (whitespace aside) must appear in the adapter body, outside frontmatter and HTML comments. Pairing follows the exporter. Whether the agent's other instructions honour the sentence is review |
| HR-PARSE | Every shipped adapter parses with the parser its harness uses: YAML frontmatter with only YAML 1.2 booleans and no duplicate keys, TOML, or JSON. It is UTF-8 without a byte-order mark, and it is the file `harness_variants` names. A test reads a grant with that parser, never with a regex or substring, because comments, flow lists and quoted booleans all defeat text matching. | Parsing, encoding and paths: gated, never baselined. Tests elsewhere: review |
| HR-TOML | Generated Codex `developer_instructions` must round-trip through a TOML parser. A multi-line basic string processes backslash escapes, a `"""` inside the value ends the string, and the newline before the closing delimiter is part of the value ([TOML v1.0.0](https://toml.io/en/v1.0.0#string)). | gated only in the Rust generator |
| HR-MODEL | Never hand-edit `model`, `model_reasoning_effort`, `model_provider` or `effort` lines. Set them in `catalog/model-policy.json` and run `npm run model-policy:apply`. | gated by `validate:model-policy` |
| HR-ID | Agent and skill ids are slugs (`[a-z0-9][a-z0-9-]*`). A skill category is read from the enum in `schemas/skill.frontmatter.schema.json`, never retyped. A generator rejects any other value before it writes a path. | Ids: `validate:catalog`. Skill name: `validate:skill-schema`. Generator rejection: only in `scripts/gen_rust_agents.py` |
| HR-EVAL | An eval input holds only what the agent would see: the prompt, the execution context and the supplied evidence. Case ids, agent ids, expected kinds and every other grading label live in the manifest. | The Rust board suite checks that no case id, agent id or expected kind appears in an input; other labels are review |
| HR-KIRO-POWER | Kiro Power frontmatter has exactly five fields: `name`, `displayName`, `description`, `keywords` and `author`. | gated by `validate:kiro-powers` |

## Known gaps (not yet fixed)

- **Skill export to Cursor and Kiro.** The exporter skips skills for both, citing
  [cross-harness skills](cross-harness-skills.md) (last reviewed 2026-05-05), which says
  neither harness has a skill primitive. Current official sources disagree. The
  [Cursor 2.4 changelog](https://cursor.com/changelog/2-4) (January 22, 2026) announces
  Agent Skills. [Kiro skills](https://kiro.dev/docs/skills/) documents `.kiro/skills/`,
  and custom agents reference skills with `skill://` resources. Until the exporter ships
  skills to those harnesses, HR-SKILL makes the adapters fail closed.
- **Legacy debt.** The baseline lists the agents and skills that broke these rules when
  the gate landed. Run `--report` for the current counts. Grant debt is a security gap:
  on Claude Code and Gemini, an adapter with no grant holds every tool, even when its
  metadata says `static-review`.
- **Gemini CLI's successor.** A banner on the Gemini CLI docs (fetched 2026-12-09) reads:
  "Unpaid tier and Google One users: Gemini CLI was replaced by Antigravity CLI on June
  18th, 2026." The Gemini rules here describe Gemini CLI. They have not been checked
  against Antigravity CLI.
- **A line limit can be gamed** with very long lines. Reviewers should reject a
  `SKILL.md` that keeps to 70 lines by joining paragraphs instead of moving detail into
  references.

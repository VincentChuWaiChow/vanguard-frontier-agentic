---
layout: default
title: "Harness Authoring Rules"
permalink: /docs/harness-authoring-rules/
---

# Harness Authoring Rules for Agents and Skills

> Status: enforced from 2026-12-09 by `npm run validate:harness-rules` (ratchet).
> Sources fetched 2026-12-08 and 2026-12-09, and grounded in Context7 on 2026-12-09; re-check
> them before changing a rule.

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
  rules exist to stop. Fix the adapter instead. The one exception is a new rule: its
  legacy debt is seeded once, in the same reviewed commit that adds the rule, and only
  shrinks after that. A seed in any other commit is the bypass.
- HR-PROFILE failures (a profile that breaks `schemas/harness-profiles.schema.json`, or a
  stale generated block on this page) are never baselined either.
- `--report` prints how much legacy debt remains for each rule.

`tests/validate-agent-tool-tiers.py` also checks Copilot grants by tier: no execution tool,
under any documented alias, outside its executor allowlist. The rules marked **review** have
no gate; a reviewer checks them.

## One harness base

Every per-harness fact lives once, in `catalog/harness-profiles.json`: the adapter file
and format, the static-review grant, the forbidden keys, the skill-export status and the
evidence for each. A harness entry inherits `base` and states only what differs. It may
`extends` one other harness (`kiro-cli` extends `kiro-ide`), which inherits everything but
the adapter and the facts, since evidence belongs to the surface it was gathered on.

| ID | Rule | Enforced |
|---|---|---|
| HR-BASE | A board generator renders adapters through `scripts/lib/harness_base.py`: it supplies the agent's id, name, summary and body, calls `adapter(harness).render(...)`, and the base supplies the file name, frontmatter shape and grant. It spells no grant of its own. A board generator is any script under `scripts/` (outside `scripts/lib/` and `__pycache__`) that names an adapter file from the profiles or imports the base, which names its files through `adapter(h).file`. Every board generator now renders through the base. A board that needs more than the read-only grant on a harness names a capability that harness's profile defines (`grants={"copilot": ("web-fetch",)}`), never a tool; a static-review agent may name read-only capabilities only. A migration onto the base is proven by regenerating and comparing each adapter parsed, the way its harness reads it (parse-equivalence), not by bytes: the base writes a few documented no-ops differently, such as Gemini's default `kind: local`. Any other difference is a deliberate output change, disclosed in its commit. HR-BASE is a drift check, not a security boundary: it reads source, and an author who means to hide a grant from a source scan can. The boundary is HR-GRANT, which checks the grant of every shipped `static-review` adapter, whatever wrote it. A runtime agent must name a tool list where its harness grant is one (HR-GRANT-RUNTIME); what that list holds is a review item. | Gated. A Python script is read through the AST, so comments, docstrings and other bare strings count for nothing: `base:not-imported` (no import of `harness_base`, `lib.harness_base` or `scripts.lib.harness_base`); `base:not-rendering` (no call to that module's `adapter` under the name the import bound, or a name the script rebinds in any way: definition, assignment, loop, `with` or `except` target, walrus, parameter, another import, or a patch of the module attribute, which drops every binding of it; so does any rebinding the AST cannot follow: `globals()`, `vars()`, `locals()`, `exec`, `eval`, `__import__`, `sys.modules`, or `setattr` on anything but a name); and `grant:literal` (a string holding a grant field from the profiles as a YAML or JSON key at the start of a line or a quoted string, a `true` Cursor flag, or a `false` Codex feature in a table, dotted key or inline table, or a grant field set by dict literal, keyword, subscript store or `setdefault`). A Python script that imports the base but names no adapter file writes none of its own (a doc block, say), so only `grant:literal` counts against it. Any other script cannot import the base, so one that names an adapter file is checked for `grant:literal` only, in its text with `\n` escapes read as newlines. A script that is not UTF-8 is an HR-PARSE error, never skipped. Never baselined: every legacy generator has moved onto the base, and the gate rejects a baseline that carries a `generator_base` key. Review: an adapter file name assembled from pieces, a grant field named through a variable, an `adapter(...)` call that never runs, and any non-Python script that writes adapters at all |
| HR-PROFILE | A harness fact changes only in `catalog/harness-profiles.json`, never in a generator, the gate or the exporter. Each fact carries a status: `documented` (an official page says it), `observed` (source code, read on the date in `read_on`), `house-rule` (this repository's choice, with its reason) or `unverified` (needs a live install). Do not promote `unverified` without that evidence. The gate, `scripts/export-marketplace-agents.mjs` and the block below all read the file. Rule cells on this page point at the block for each harness's grant, allowlist, forbidden keys and skill export. The evidence bullets under HR-GRANT name the keys their sources document, so a change to a profile list changes its bullet in the same commit. Run `npm run harness-profiles:write` after any edit. | Gated, never baselined: the schema (checked before the base loads, so a malformed or non-JSON file fails as `HR-PROFILE` lines, never a traceback); the base's checks at import (types, the harnesses a consumer names, a grant check the adapter format can render, a file suffix that matches the format, and `forbidden_keys_exempt` only with a documented `parent-settings` fact); the exporter's composite platforms (Kiro's members must share one skill export); and a stale or misordered block below. An evidence bullet that drifts from its profile list: review |
| HR-RULE | `.agents/rules/harness-authoring.md` is the short form of this page for our own agents, grouped by role (every role, agent author, skill author, generator author, reviewer). Each bullet cites the rule ids whose evidence and enforcement this page holds. It is internal: `rules/` is the catalog shipped to consumers, and package.json `files` excludes `.agents/rules/` (`!.agents/rules/`) and covers neither `.claude/` nor `.codex/`. It is written once (DRY): `.claude/rules/harness-authoring.md` and `.codex/rules/harness-authoring.md` are relative symlinks to it, never copies. Claude Code follows symlinks in `.claude/rules/` and loads the rule when it reads, writes or edits a path in its `paths:` frontmatter ([memory](https://code.claude.com/docs/en/memory)); a link whose target lies outside the working directory counts as an external import, and then a rule with `paths` does not load, so start sessions at the repository root. Codex reads `.codex/rules/` only for regular `*.rules` execpolicy files and skips symlinks (`collect_policy_files` in `codex-rs/core/src/exec_policy.rs`), so that link is a pointer, not a loader: Codex and other harnesses reach the rule through the `CLAUDE.md` pointer (`AGENTS.md` and `GEMINI.md` point there). A checkout with `core.symlinks=false` (Windows without symlink support) writes each link as a text file holding the target path; set `core.symlinks true` and check out again. The rule itself is one regular UTF-8 file without a byte-order mark. Its `paths` is a YAML list: Claude Code also accepts a comma-separated string, which this repository does not use (house rule), because commas also separate brace alternatives. Add, rename or remove a rule here and in that file together. | Gated, never baselined: the ids its bullets cite (comments and frontmatter excluded) must equal the ids this page defines (`HR-GRANT-*` count as one family); every `paths` glob, read as Claude Code reads it (`**`, `*`, `?` and `{a,b}`), matches a file inside the repository; `paths` is its only frontmatter key; it parses; it is not a symlink; each harness link exists in a real folder, is tracked in git as a symlink (mode 120000) and resolves to it, and no other file in those folders is a copy of it or a link to it; and a test checks that `npm pack` ships no file under `.agents/rules/`, `.claude/` or `.codex/` |

<!-- harness-profiles:begin (generated by scripts/harness-profiles-doc.py; do not edit) -->

| Harness | Adapter | Static-review grant | Forbidden keys | Skill export | Workspace writer |
|---|---|---|---|---|---|
| claude-code | `claude-code.agent.md` | `tools`: `Read`, `Grep`, `Glob`; also allowed: `WebFetch`, `WebSearch`; never a wildcard: `*`, `mcp__*` or any other `*` name except one server's group `mcp__{server}__*`; capabilities a board may name: `workspace-edit` (`Edit`, `Write`), `local-shell` (`Bash`), `web-fetch` (`WebFetch`) | `hooks`, `mcpServers`, `permissionMode`, `memory`, `mcp-servers` | shipped to `.claude/skills` | supported; a writer names `workspace-edit`, `local-shell` |
| gemini | `gemini.agent.md` | `tools`: `read_file`, `grep_search`, `glob`, `list_directory`; never a wildcard: `*`, `mcp_*` or any other `*` name except one server's group `mcp_{server}_*`; capabilities a board may name: `web-fetch` (`web_fetch`), `local-shell` (`run_shell_command`) | `hooks`, `mcpServers`, `mcp_servers` | shipped to `.gemini/skills` | unsupported: no writer adapter is generated or exported |
| cursor | `cursor.agent.md` | `readonly: true` | `hooks`, `mcpServers` | shipped to `.cursor/skills` | unsupported: no writer adapter is generated or exported |
| kiro-ide | `kiro-ide.agent.md` | `tools`: `read`; also allowed: `web`; never a wildcard: `*`, `@builtin`, `@mcp` or any other `*` name; capabilities a board may name: `web-fetch` (`web`), `local-shell` (`shell`) | `hooks`, `mcpServers`, `toolAliases`; `includeMcpJson`, `includePowers` unless `false` | shipped to `.kiro/skills`; agents list them as `skill://` resources | unsupported: no writer adapter is generated or exported |
| kiro-cli (extends kiro-ide) | `kiro-cli.agent.json` | `tools`: `read`; also allowed: `web`; never a wildcard: `*`, `@builtin`, `@mcp` or any other `*` name; capabilities a board may name: `web-fetch` (`web`), `local-shell` (`shell`) | `hooks`, `mcpServers`, `toolAliases`; `includeMcpJson`, `includePowers` unless `false` | shipped to `.kiro/skills`; agents list them as `skill://` resources | unsupported: no writer adapter is generated or exported |
| codex | `codex.toml` | `[features] shell_tool = false` | exempt from the base list (session settings come from the parent) | shipped to `.codex/skills` | unsupported: no writer adapter is generated or exported |
| copilot | `copilot.agent.md` | `tools`: `read`, `search`, `search/codebase`; also allowed: `read/problems`, `read/terminalLastCommand`, `read/terminalSelection`, `web/fetch`, `web/githubRepo`; never a wildcard: `*` or any other `*` name; capabilities a board may name: `web-fetch` (`web/fetch`), `github-repo` (`web/githubRepo`), `terminal` (`read/problems`, `execute/runInTerminal`, `execute/getTerminalOutput`, `read/terminalLastCommand`), `terminal-selection` (`read/terminalSelection`) | `hooks`, `mcpServers`, `mcp-servers` | shipped to `.github/skills` | unsupported: no writer adapter is generated or exported |

Unverified, each needing a live install to settle:

- **gemini** `antigravity`: These rules have not been checked against Antigravity CLI, which replaced Gemini CLI for free and Google AI Pro / Ultra users on 2026-06-18. ([source](https://github.com/google-gemini/gemini-cli/blob/main/README.md))
- **cursor** `subagent-skill-discovery`: Whether a Cursor custom subagent discovers skills on its own; exported agents keep an explicit read instruction, which the exporter points at .cursor/skills/<name>/SKILL.md. ([source](https://cursor.com/docs/skills))
- **cursor** `unknown-skill-keys`: How Cursor treats `SKILL.md` frontmatter keys outside its documented set, such as `allowed-tools`. ([source](https://cursor.com/docs/skills))
- **kiro-ide** `omitted-grant`: What an omitted `tools` field grants; the documentation does not say, so the grant is always explicit. ([source](https://kiro.dev/docs/custom-agents/configuration-reference/))
- **kiro-ide** `markdown-parity-live`: That a live Kiro IDE install honours `tools` in Markdown frontmatter as documented. ([source](https://kiro.dev/docs/custom-agents/))
- **kiro-ide** `unknown-skill-keys`: How Kiro treats `SKILL.md` frontmatter keys outside its documented set, such as `allowed-tools`, and skill descriptions over its 1024-character limit. ([source](https://kiro.dev/docs/skills/))
- **kiro-ide** `duplicate-agent-files`: How Kiro resolves an agent defined twice when `--platform kiro` writes both `<id>.md` and `<id>.json` into `.kiro/agents/`. ([source](https://kiro.dev/docs/custom-agents/))
- **codex** `metadata-table`: Whether Codex accepts the `[metadata]` table that generated adapters carry. ([source](https://learn.chatgpt.com/docs/agent-configuration/subagents))
- **codex** `relative-skill-path`: Whether a relative `[[skills.config]]` path resolves to the installed skill. ([source](https://learn.chatgpt.com/docs/agent-configuration/subagents))

<!-- harness-profiles:end -->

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
inherits every tool available to subagents, the shell tool included (`Bash` on Claude Code,
`run_shell_command` on Gemini CLI). On Cursor an omitted `readonly` defaults to `false`, and
subagents inherit every parent tool, MCP tools included. On Codex the sandbox, approval
settings and MCP servers always come from the parent session. All of this is documented
below. What Kiro grants when `tools` is omitted was not verified, so the rule requires an
explicit grant there too.

Every agent declares `execution_tier` (**HR-TIER**, gated), because HR-GRANT keys off the
tier. Choosing the tier is a review decision: a reviewer rejects an agent that reads like
static review but claims a runtime tier to avoid HR-GRANT.

A `static-review` adapter also carries no key that adds tools, runs commands or lifts
permission checks outside its grant. The gate rejects the keys in the Forbidden keys column
of the [table](#one-harness-base). The evidence behind each:

- **Claude Code:** `hooks`, `mcpServers`, `permissionMode` and `memory`. With `memory`
  set, "it also gets Read, Write, and Edit", even when an explicit `tools` list leaves them
  out
  ([tools reference](https://code.claude.com/docs/en/tools-reference)). The field has no effect
  when the user turns auto memory off, which the adapter cannot control. Plugin installs ignore
  the first three keys but honour `memory`; an agent exported to `.claude/agents/` honours all
  four ([sub-agents](https://code.claude.com/docs/en/sub-agents),
  [plugin components](https://code.claude.com/docs/en/plugins/components)). It also rejects
  Copilot's `mcp-servers`: Copilot CLI looks for a legacy plugin manifest in
  `.plugin/plugin.json`, `plugin.json`, `.github/plugin/plugin.json` and then
  `.claude-plugin/plugin.json`
  ([CLI plugin reference](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference)).
  This repository ships only the last, so the Copilot CLI marketplace install loads the
  `claude-code.agent.md` adapters, not `copilot.agent.md`, and Copilot would honour its own key
  there.
- **Gemini CLI:** `mcpServers` and `mcp_servers`. The
  [subagents doc](https://geminicli.com/docs/core/subagents/) names the inline-MCP field
  `mcpServers`, but the agent loader's strict frontmatter schema
  (`packages/core/src/agents/agentLoader.ts` on the main branch, read 2026-12-09) reads
  `mcp_servers`, so the gate rejects both spellings. `hooks` is rejected as defence in depth:
  it is not a documented subagent field.
- **Kiro (Markdown and JSON):** `hooks` and `mcpServers`; `includeMcpJson` and
  `includePowers` unless `false`, because `includeMcpJson: true` gives the agent "access to all
  MCP servers defined in the global and local configurations" and `includePowers`
  auto-includes the installed powers; and `toolAliases`, a CLI 2.x field that renames tools
  and that CLI V3 no longer applies
  ([configuration reference](https://kiro.dev/docs/custom-agents/configuration-reference/)).
- **Cursor:** the base `hooks` and `mcpServers`, as a house rule. Neither is a documented
  Cursor subagent field, and subagents already inherit every parent MCP tool
  ([subagents](https://cursor.com/docs/subagents)).
- **Copilot:** the base `hooks` and `mcpServers` as a house rule, and `mcp-servers`, which
  configures MCP servers whose tools the agent can use
  ([create custom agents](https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/create-custom-agents)).

Codex is exempt from the base list. Its documentation says: "Other session settings, including
`sandbox_mode`, `approval_policy`, `model_provider`, and `mcp_servers`, don't override the
parent configuration when placed in a custom agent file."

| ID | Harness | Required grant | Evidence |
|---|---|---|---|
| HR-GRANT-CC | Claude Code | `tools:` drawn from the claude-code allowlist ([table](#one-harness-base)) | Documented fact: an omitted `tools` field "inherits every tool available to subagents" ([sub-agents](https://code.claude.com/docs/en/sub-agents)) |
| HR-GRANT-GEM | Gemini CLI | `tools:` drawn from the gemini allowlist ([table](#one-harness-base)) | Documented fact: "If omitted, it inherits all tools from the parent session" ([subagents](https://geminicli.com/docs/core/subagents/)). The allowlisted names are listed with kind `Read` or `Search` in the [tools reference](https://geminicli.com/docs/reference/tools/). Other tool names are added only with a cited source |
| HR-GRANT-CX | Codex | `[features]` with `shell_tool = false`. Never rely on `sandbox_mode` | **Partial.** Documented fact: "To reduce a custom agent's capabilities, set supported feature keys to `false`", and `features.shell_tool` is one of them. That removes the shell tool only: in the Codex source (`spec_plan.rs`) the `apply_patch` edit tool is registered by model, not by `shell_tool`, so file edits stay possible unless the parent session is read-only. "Subagents inherit the parent turn's current sandbox and approval settings", MCP servers come from the parent too, and agent instructions "don't create a separate read-only sandbox" ([subagents](https://developers.openai.com/codex/subagents), which now redirects to learn.chatgpt.com) |
| HR-GRANT-CUR | Cursor | `readonly: true`, as a YAML boolean. The string `"true"` fails, and so do YAML 1.1 forms such as `yes` and `on` | **Partial.** Documented fact: `readonly` is an optional boolean that defaults to `false`; `true` means "restricted write permissions (no file edits, no state-changing shell commands)". "Subagents inherit all tools from the parent, including MCP tools from configured servers" ([subagents](https://cursor.com/docs/subagents), retrieved through Context7 on 2026-12-09; the live URL now redirects to docs.grok.com). So an omitted `readonly` leaves every parent tool, with write access. The docs do not say that `readonly: true` removes inherited MCP tools, so the grant stays partial |
| HR-GRANT-KIRO | Kiro | `tools:` drawn from the kiro-ide allowlist ([table](#one-harness-base)) in both adapters (`kiro-ide.agent.md` frontmatter and `kiro-cli.agent.json`). Never `write`, `shell`, `subagent`, `@builtin` or `*` | Documented fact: `tools` "lists all tools that the agent can potentially use" ([configuration reference](https://kiro.dev/docs/custom-agents/configuration-reference/)). Documented fact: agent files come in JSON and Markdown, and "Both support identical fields" ([custom agents](https://kiro.dev/docs/custom-agents/)). Not verified: what an omitted field grants, and Markdown parity in a live install. So the rule requires the field in both. ADR 0006 calls the Cilium board's Kiro adapters prompt-only; that remains true of adapters without `tools` |
| HR-GRANT-COP | Copilot | `tools:` drawn from the copilot allowlist ([table](#one-harness-base)), each name matched exactly. Never omitted, never `*` | Documented fact: omitting `tools` or listing `"*"` enables all available tools, MCP server tools included, and aliases are case insensitive, so `shell` and `Bash` are `execute` and `Write` is `edit` ([custom agents configuration](https://docs.github.com/en/copilot/reference/custom-agents-configuration)). The allowlist holds the documented `read` and `search` aliases plus the VS Code tool names in the read, search and web tool sets that the catalog already uses; that selection is a house rule, so any other name fails closed |

HR-GRANT is **gated** for `static-review` agents on every harness in the
[table](#one-harness-base). A gated grant on Cursor or Codex is still a partial restriction. `read-only-runtime` and `mutating-runtime` agents need grants designed one agent
at a time, so what their grants hold is reviewed rather than gated.

**HR-GRANT-RUNTIME** (gated, baselined): an agent with a declared runtime tier names an explicit,
well-formed tool list in every shipped adapter whose harness grant is a tool list (Claude Code,
Gemini CLI, Kiro IDE and CLI, Copilot). The evidence is the HR-GRANT table above: an omitted list
inherits every tool on Claude Code, Gemini CLI and Copilot, and what it grants on Kiro is not
verified. Without the rule a `read-only-runtime` agent with no list gets an edit tool on those
harnesses. The rule checks that the list exists, not what it holds: a runtime agent may need a
shell, and a shell can write, so an explicit list narrows the grant without making it read-only.
A list is explicit only if no name in it is a wildcard (`tools:wildcard`). A wildcard is a
selector the harness profile records under `grant.wildcards`, or any other name holding `*`
that does not fully match one of the profile's `grant.server_groups` templates for one named
server (`mcp__{server}__*` on Claude Code, `mcp_{server}_*` on Gemini CLI). The recorded
selectors are Gemini CLI's `*` and `mcp_*`, Kiro's `*`, `@builtin` and `@mcp`, and Copilot's
`*`, each documented to select every tool of its kind, and a house-rule `*` and `mcp__*` on
Claude Code, where neither is documented for `tools`. So an undocumented glob such as
`mcp__*__*` or `**` fails closed. An empty list is `tools:malformed`, although Copilot reads it
as no tools: an agent that needs no tool is `static-review` and takes HR-GRANT's read-only
grant instead. An explicit list can still be widened from elsewhere in the adapter: Claude
Code's `memory` adds Read, Write and Edit past it (documented fact `memory-adds-tools`), and
Kiro's `includeMcpJson` adds MCP tools. So a runtime agent also carries none of its profile's
forbidden keys, and no unless-`false` key set to anything but `false`, in any adapter (`key:<name>`),
the same keys HR-GRANT forbids a `static-review` agent.
HR-WRITE still rejects an edit tool outside a local workspace writer on Claude Code. A board names
the list through its harness's capabilities or the read-only grant (`grants={"gemini": ()}`),
never as a literal (HR-BASE). Cursor's `readonly` and Codex's `shell_tool` are single switches
that an explicit value would not narrow for an agent that must act, so they stay review items.
An agent with no tier is HR-TIER debt and falls under this rule once it declares one. A board names shell and web access through the capabilities each tool-list profile defines
with a citation (`local-shell`, `web-fetch`; Copilot's shell is `terminal`). It names an MCP
tool by server and tool name (`AgentSpec.mcp_tools`), which the base spells through the
profile's `grant.mcp_tool` template: `mcp__{server}__{tool}` on Claude Code,
`mcp_{server}_{tool}` on Gemini CLI, `@{server}/{tool}` on Kiro and `{server}/{tool}` on
Copilot (fact `mcp-tool-name`; Gemini CLI's spelling is observed in its source, not
documented). A server group would hand over the server's write tools too, so a runtime list
names each tool. Server and tool names are kept to characters Gemini CLI does not rewrite, and
a rendered name over 63 characters, which Gemini CLI would shorten, is refused. So is a server
named after one of the harness's own tools: `mcp`, the namespace of any name the profile's grant
lists (`execute` from Copilot's `execute/runInTerminal`, `builtin` from Kiro's `@builtin`), and
Copilot's documented tool aliases (`grant.reserved_servers`), so that `execute/runInTerminal`
cannot pass as an MCP tool. An agent with no
board generator takes its grant from `scripts/runtime_grants/hand-written.json`, which
`scripts/apply_runtime_grants.py` renders through the base, changing nothing in an adapter but
its grant; a harness-rules test fails if an adapter drifts from that map. Its `mcp_sets`
name MCP tool sets an agent takes by `mcp`. The agents that omitted their lists when the rule
landed were seeded in the baseline under `implicit_grants`; that list may only shrink, and it
is now empty. Network tools are allowed only where a harness
allowlist in the [table](#one-harness-base) names them, matching `validate:agent-tool-tiers`,
which reports egress rather than failing it. A web tool that a harness documents but its allowlist omits fails until it is added to the
profile with a citation.

## Agents: behaviour across harnesses

| ID | Rule | Enforced |
|---|---|---|
| HR-DISPATCH | A maestro holds no dispatch tool on any harness, whatever its tier. It returns a dispatch plan (a routing table plus one handoff per specialist), the caller dispatches, and the maestro synthesises only the findings the caller returns. On Claude Code this means an explicit `tools:` without `Agent` or `Task`. The rule covers agent adapters. A maestro's companion skill may list `Agent` in `allowed-tools`: a skill runs in the caller's conversation, and the caller is the one that dispatches. Inference from the documented resolution rule: `allowed-tools` only pre-approves a tool, so it grants nothing to a maestro subagent whose `tools` lacks it (see HR-TOOLS). Documented facts ([sub-agents](https://code.claude.com/docs/en/sub-agents)): by default "a subagent can spawn subagents of its own, up to three layers below the main conversation", so an `Agent` grant is a live dispatch capability. `Agent(agent_type)` narrows spawning only when the agent runs as the main thread with `claude --agent`; in a subagent definition "any type list inside the parentheses is ignored". An adapter cannot choose its mode, so no `Agent` grant stays narrowed to the board's specialists in both, and withholding it is the only grant that is safe in both. Repository observation: decision D-2 in [ADR 0006](adr/0006-cilium-agent-board.md). A maestro is `static-review`, so the base gives it the read-only grant on every harness, and every adapter body and its `AGENT.md` carry the base's `maestro_plan_sentence`, which tells the agent to return the plan. | Gated: a maestro's `execution_tier` is `static-review`, its `AGENT.md` exists, and every adapter body and the `AGENT.md` body carry `maestro_plan_sentence` (case and whitespace aside, outside frontmatter and HTML comments); all are never baselined. On Claude Code, an explicit `tools:` without `Agent` or `Task` |
| HR-SKILL | An agent with a companion skill carries this sentence in every adapter whose skill export the [table](#one-harness-base) marks not implemented: "If that skill is not installed in this workspace (some harness exports ship the agent without its companion skill), say so and stop: never substitute a review from memory." Repository observation: every profile now ships skills, so the rule checks nothing today; it applies again to a harness whose profile marks the export not implemented. The exporter installs each bundled skill under the profile's directory, points the agent's skill paths there, and on Kiro lists every bundled companion as a `skill://` resource. A `--provider` export also ships each skill from another provider that a selected agent declares or names by catalog path, and lists those on stderr; other providers' skills stay out. | Gated: the whole sentence (whitespace aside) must appear in the adapter body, outside frontmatter and HTML comments. Pairing follows the exporter. Whether the agent's other instructions honour the sentence is review |
| HR-WRITE | A local workspace writer edits files and runs a restricted test command in a workspace an authorized host names. It declares `mutating-runtime`, the only agent tier that may hold a mutation grant (no write tier exists; [execution tiers](execution-tiers.md#local-workspace-writers)), and is never a maestro. It ships only to a harness whose profile marks `workspace_writer` supported ([table](#one-harness-base)), and there it names every writer capability: on Claude Code `workspace-edit` and `local-shell`, so `tools` reads `Read, Grep, Glob, Edit, Write, Bash`. An adapter cannot narrow `Bash` to commands on Claude Code: a subagent's `tools` takes tool names, and restricting Bash needs permission rules in settings ([sub-agents](https://code.claude.com/docs/en/sub-agents)). So the writer's companion skill carries a host policy (`dontAsk` mode, allow rules for named cargo commands, deny rules, `blockWritesOutsideWorkingDirectories`) that the authorized host loads with `--settings`; the export never writes a consumer's settings. Bash patterns that constrain arguments are fragile ([permissions](https://code.claude.com/docs/en/permissions)), and a test runner executes the code it tests, so the host runs a writer only in a disposable workspace. A writer's skill keeps `allowed-tools: Read Grep Glob`, so the skill pre-approves nothing the host has not. | Gated, never baselined: any shipped grant holding a tool of a supported harness's `workspace_writer.marks` capability (on Claude Code, `Edit` or `Write`) makes the agent a writer; it must then declare `mutating-runtime`, not be a maestro, hold every writer tool of that harness, carry none of its forbidden keys, and ship no adapter for an unsupported harness. `scripts/lib/harness_base.py` refuses the same at render time and rejects the marking capability (`workspace-edit` on Claude Code) asked for by any non-writer. A runtime agent that is not a writer may name `local-shell`; its Bash is as unconstrained by the adapter as a writer's, so the command limits in its skill are a review item. Review: whether the host actually loads the policy |
| HR-PARSE | Every shipped adapter parses with the parser its harness uses: YAML frontmatter with only YAML 1.2 booleans and no duplicate keys, TOML, or JSON. It is UTF-8 without a byte-order mark, and it is the file `harness_variants` names. A test reads a grant with that parser, never with a regex or substring, because comments, flow lists and quoted booleans all defeat text matching. | Parsing, encoding and paths: gated, never baselined. Tests elsewhere: review |
| HR-TOML | Generated Codex `developer_instructions` must round-trip through a TOML parser. A multi-line basic string processes backslash escapes, a `"""` inside the value ends the string, and the newline before the closing delimiter is part of the value ([TOML v1.0.0](https://toml.io/en/v1.0.0#string)). | gated only in the Rust generator |
| HR-MODEL | Never hand-edit `model`, `model_reasoning_effort`, `model_provider` or `effort` lines. Set them in `catalog/model-policy.json` and run `npm run model-policy:apply`. | gated by `validate:model-policy` |
| HR-ID | Agent and skill ids are slugs (`[a-z0-9][a-z0-9-]*`). A skill category is read from the enum in `schemas/skill.frontmatter.schema.json`, never retyped. A generator rejects any other value before it writes a path. | Ids: `validate:catalog`. Skill name: `validate:skill-schema`. Generator rejection: only in `scripts/gen_rust_agents.py` |
| HR-EVAL | An eval input holds only what the agent would see: the prompt, the execution context and the supplied evidence. Case ids, agent ids, expected kinds and every other grading label live in the manifest. | The Rust board suite checks that no case id, agent id or expected kind appears in an input; other labels are review |
| HR-KIRO-POWER | Kiro Power (`POWER.md`) frontmatter has exactly five fields: `name`, `displayName`, `description`, `keywords` and `author`. This is a house rule: those are the fields Kiro's power-builder maps ([kirodotdev/powers](https://github.com/kirodotdev/powers)), no Kiro source retrieved here states a five-field limit, and official powers also carry `version`. Kiro calls `POWER.md` its legacy format, being replaced by Agent Plugins; legacy powers continue to work ([create powers](https://kiro.dev/docs/powers/create/)). | gated by `validate:kiro-powers` |

## Known gaps (not yet fixed)

- **Skill export, live.** The exporter ships skills to Cursor (`.cursor/skills/`) and Kiro
  (`.kiro/skills/`, each agent listing its bundled companions as `skill://` resources), and
  points every exported agent at the installed skill; `tests/export-skill-references.test.mjs`
  checks that every skill path an exported agent names exists, including in a `--provider`
  export, which bundles another provider's skill when a selected agent declares or names it
  and lists it on stderr. Not verified on a live install:
  that a Cursor subagent follows the read instruction, and how Kiro treats a description
  over its 1024-character limit, which some skills exceed. Files inside a skill that name
  another skill by its catalog path (`skills/<provider>/<name>/`) are copied unchanged.
- **Copilot CLI tool lists.** In Copilot CLI, `strict-tools-list: true` limits an agent to
  its listed tools without the CLI's default tools; no adapter here sets it, so a Copilot
  `tools:` list may not be strict in the CLI (fact `cli-default-tools`).
- **Legacy debt.** The baseline lists the agents and skills that broke these rules when
  the gate landed. Run `--report` for the current counts. Grant debt on static-review
  agents and HR-SIZE debt on skills are cleared. The Databricks, NetSuite, Rust, Snowflake
  and Terraform generators fail closed when a `SKILL.md` would exceed the limit; the other
  generators that render one do not, so HR-SIZE in `validate:harness-rules` is the check
  that holds for them. Untiered agents remain, and an untiered
  agent gets no grant from the base, so on Claude Code, Gemini and Copilot its adapter
  holds every tool unless its generator names one. No runtime-tier agent is left under
  `implicit_grants`. The four Atlassian runtime agents name their MCP read set tool by tool
  on every tool-list harness, assuming the consumer registers the server as `atlassian`.
  Their Gemini names follow Gemini CLI's source rather than its docs, and no live install of
  any of these adapters has been tested.
- **Antigravity CLI for some Gemini users.** The Gemini CLI README says free individual
  access and Google AI Pro / Ultra "moved to Antigravity CLI on June 18, 2026", while Gemini
  CLI continues for Gemini Code Assist Standard / Enterprise and Code Assist for GitHub
  ([README](https://github.com/google-gemini/gemini-cli/blob/main/README.md)). Releases
  continued after that date (v0.54.0 on 2026-08-06, per the
  [changelog](https://geminicli.com/docs/changelogs/)). The Gemini rules here describe Gemini
  CLI. They have not been checked against Antigravity CLI.
- **A line limit can be gamed** with very long lines. Reviewers should reject a
  `SKILL.md` that keeps to 70 lines by joining paragraphs instead of moving detail into
  references.

---
layout: default
title: "Configuration Reference"
permalink: /docs/configuration/
---

# 🔧 Configuration Reference

All configurable surfaces in the Vanguard Frontier Agentic ecosystem, with file paths and expected values.

---

## 📋 npm Scripts

The `package.json` defines all build, validation, and generation commands.

### Validation Gates (run via `npm run validate`)

These <!-- count:global:gates -->45<!-- /count --> `validate:*` gates run sequentially in CI and must all pass, in the order `npm run validate` invokes them (the table also lists `manifest:check`, which runs in the same sequence but is not a `validate:*` script):

| # | Script | Command | Purpose |
|---|--------|---------|---------|
| 1 | `validate:catalog` | `python3 tests/validate-catalog.py && python3 tests/test-rust-safety-rule.py` | Catalog JSON matches filesystem; the Rust safety rule keeps its packaging contract |
| 2 | `validate:aws` | `python3 tests/validate-aws-skill-quality.py && python3 tests/validate-aws-progressive-disclosure.py` | AWS skill quality + progressive disclosure |
| 3 | `manifest:check` | `python3 tests/validate-skill-manifest.py` | Skill manifest is current |
| 4 | `validate:skill-references` | `python3 tests/validate-skill-references.py` | Relative links in skills and agents (including `references/commands/**`) resolve, external references use allowlisted official hosts, and evidence ledgers are traceable |
| 5 | `validate:nosql-scenarios` | `python3 tests/validate-nosql-scenarios.py` | NoSQL behavioural scenarios are answerable from the exact reference file each skill loads |
| 6 | `validate:nosql-pattern-evals` | `python3 tests/validate-nosql-pattern-evals.py` | Runs the NoSQL pattern skills' offline evals (needs `cfn-lint`, pinned in `tests/requirements-ci.txt`) and fails if the plugin-scanner config would hide their executable files |
| 7 | `validate:nosql-operations` | `python3 tests/validate-nosql-operations.py` | Each NoSQL operations reference has the ten operations sections in order, one status each, valid citations, and no prices in Cost |
| 8 | `validate:nosql-audit` | `python3 tests/validate-nosql-audit.py` | Each NoSQL skill ships a lazy-loaded offline and live audit; commands are checked against a per-mode allowlist (live: read-only control-plane calls citing VERIFIED ledger rows; offline: local tools only) |
| 9 | `validate:allowed-tools` | `python3 tests/validate-skill-allowed-tools.py` | Skills only reference allowed tools |
| 10 | `validate:skill-coherence` | `python3 tests/validate-skill-coherence.py` | Shell examples in a SKILL.md are covered by its declared `allowed-tools` |
| 11 | `validate:skill-schema` | `python3 tests/validate-skill-frontmatter-schema.py` | Skill frontmatter matches schema |
| 12 | `validate:skill-yaml` | `python3 tests/validate-skill-yaml-strict.py` | Every tracked Markdown frontmatter block (agents, harness variants, powers, rules, docs, skills) parses as strict YAML; SKILL.md also needs non-empty `name`/`description` (what the `skills` CLI, skills.sh and harness loaders read) |
| 13 | `validate:agent-schema` | `python3 tests/validate-agent-frontmatter-schema.py` | Agent metadata matches schema |
| 14 | `validate:model-policy` | `node scripts/model-policy.mjs check` | Model/effort assignments resolve against `catalog/model-registry.json` |
| 15 | `validate:model-params` | `python3 tests/validate-model-params.py` | Model parameter groups behave as documented and the policy schema accepts every value the script does |
| 16 | `validate:links` | `python3 tests/validate-links.py --offline` | Internal links resolve |
| 17 | `validate:asset-integrity` | `python3 tests/validate-asset-integrity.py` | SHA-256 hashes match |
| 18 | `validate:tracked-secrets` | `python3 tests/validate-tracked-secrets.py` | No credential-shaped strings in tracked content |
| 19 | `validate:mcp-trust-matrix` | `python3 tests/validate-mcp-trust-matrix.py` | MCP references are trusted |
| 20 | `validate:no-lifecycle-scripts` | `python3 tests/validate-no-lifecycle-scripts.py` | No install/postinstall scripts |
| 21 | `validate:promotion-gatekeeper` | `python3 tests/validate-nvidia-promotion-gatekeeper.py` | NVIDIA promotion rules |
| 22 | `validate:install-coverage` | `node tests/test-vfa-export-coverage.test.mjs` | Export CLI covers all roles |
| 23 | `validate:maestro-routing` | `python3 tests/validate-maestro-routing.py` | Maestro routing scenarios pass |
| 24 | `validate:atlassian-capsule` | `python3 tests/validate-atlassian-case-capsule.py` | Under the skill's own validator, valid case-capsule fixtures pass, each invalid one fires exactly its rule, and every rule has a negative fixture |
| 25 | `validate:plugin-manifest` | `python3 tests/validate-plugin-manifest.py` | Plugin manifests current |
| 26 | `validate:kiro-powers` | `python3 tests/validate-kiro-powers.py` | Kiro Powers valid |
| 27 | `validate:multi-harness-marketplace` | `python3 tests/validate-multi-harness-marketplace.py` | Cross-harness consistency |
| 28 | `validate:codex-marketplace` | `python3 tests/validate-codex-marketplace.py` | Codex marketplace valid |
| 29 | `validate:finops-fixtures` | `python3 tests/validate-finops-price-fixtures.py` | FinOps price fixtures |
| 30 | `validate:readme-counts` | `node tests/validate-readme-counts.mjs && node scripts/generate-readme-counts.mjs --check` | README stats accurate |
| 31 | `validate:board-counts` | `node scripts/generate-board-counts.mjs --check` | Inline `<!-- count:… -->` markers in docs match the catalog |
| 32 | `validate:qa-cluster` | `node tests/eval-qa-cluster.mjs` | QA cluster evaluation |
| 33 | `validate:eval-tooling` | `python3 tests/validate-eval-tooling.py && node --test tests/eval-harness-capsule.test.mjs` | Eval tooling fails closed and the eval-harness capsule matches its contract |
| 34 | `validate:frontend-security-detection` | `python3 tests/validate-frontend-security-detection.py` | Frontend security skills still document their sink keywords and detect the fixture corpus |
| 35 | `validate:agent-tool-tiers` | `python3 tests/validate-agent-tool-tiers.py` | Copilot tool grants match each agent's declared `execution_tier` |
| 36 | `validate:harness-rules` | `python3 tests/validate-harness-rules.py && python3 -m unittest discover -s tests/harness-rules-suite -p "test_*.py" && node tests/export-skill-references.test.mjs` | Per-harness agent rules and the skill size limit hold as a ratchet; exported agents name skills that exist where the export put them |
| 37 | `validate:cilium-board` | `python3 tests/validate-cilium-board.py` | Cilium board safety and structure contracts |
| 38 | `validate:istio-review-suite` | `python3 -m unittest discover -s tests/istio-review-suite -p "test_*.py" -v` | Istio review suite unit tests |
| 39 | `validate:kyverno-board` | `python3 scripts/gen_kyverno_board.py --check && python3 -m unittest discover -s tests/kyverno-board-suite -p "test_*.py"` | Kyverno board generated-output drift, routing, decision-record validator fixtures and starter-kit contracts |
| 40 | `validate:agentic-board` | `python3 -m unittest discover -s tests/agentic-board-suite -p "test_*.py"` | Agentic-board handoff contract fixtures, rule coverage, schema parity and board invariants |
| 41 | `validate:rust-board` | `python3 -m unittest discover -s tests/rust-board-suite -p "test_*.py"` | Rust board artifact, installation and routing contracts (structure only; agent behavior is not evaluated) |
| 42 | `validate:workflow-catalog` | `node scripts/generate-workflow-catalog.mjs --check` | `catalog/workflows.json` matches the `meta` literal in each `.claude/workflows/*.js` |
| 43 | `validate:release-notes` | `node tests/validate-release-notes.mjs` | semantic-release renders notes with the configured preset |
| 44 | `validate:mods` | `python3 tests/validate-mods.py` | Cross-harness mods match their `mod.toml` contract (declared footprint, generated adapters, production-core tests) |
| 45 | `validate:gpui-ci` | `node --test tests/gpui-ci-contracts.test.mjs && python3 .kiro/specs/gpui-desktop/verify.py --tasks --self-test` | GPUI Desktop and vfa-tui CI workflows keep their pinned contracts; the GPUI spec's task plan matches its approved inputs |
| 46 | `validate:export-contracts` | `node --test tests/export-plan.test.mjs tests/export-apply.test.mjs tests/export-review-regressions.test.mjs` | Exporter plan and apply contracts, and exporter review regressions |

### Generation Scripts

| Script | Purpose |
|--------|---------|
| `manifest:write` | Regenerate skill manifest |
| `plugin-manifest:write` | Regenerate Claude plugin manifest |
| `cursor-plugin:write` | Regenerate Cursor plugin |
| `kiro-powers:write` | Regenerate Kiro Powers |
| `asset-integrity:write` | Regenerate asset integrity hashes |
| `readme-counts:write` | Update README catalog counts |
| `manifest:write:all` | Run all generation scripts in parallel |
| `maestro-routing:write` | Regenerate Maestro routing fixtures |

### Test Scripts

| Script | Purpose |
|--------|---------|
| `test:fuzz` | Property-based fuzz tests via fast-check |
| `test:marketplace-validators` | Marketplace validator unit tests |
| `test:copilot-bundling` | Copilot skill bundling tests |
| `test:gemini-bundling` | Gemini skill bundling tests |
| `test:skill-references` | Exported agents name the skills the export installed (Kiro also as `skill://` resources) |
| `test:codex-plugin-marketplace-install` | Codex install path tests |

### Lint Scripts

| Script | Purpose |
|--------|---------|
| `lint:md` | markdownlint-cli2 on all Markdown |
| `lint:spell` | codespell for typos |
| `lint:docs` | Both linters combined |

---

## 🗂️ Catalog Structure

### `catalog/agents.json`

Array of agent entries. Each entry references:
- Agent ID
- Provider
- Install roles
- Skill references
- Harness compatibility

### `catalog/skills.json`

Array of skill entries with frontmatter metadata extracted from each skill's Markdown file.

### `catalog/install-roles.json`

Maps install roles to their agent sets:
- `cloud-security-engineer`
- `cloud-platform-engineer`
- `cloud-dba`
- `cloud-finops-analyst`
- `cloud-solutions-architect`
- `cloud-devops-engineer`

### `catalog/asset-integrity.json`

SHA-256 hashes of critical repository files. Validated by `npm run validate:asset-integrity`. Regenerated by `python3 tests/validate-asset-integrity.py --write`.

---

## 📏 Schema Contracts

Located in `schemas/`:

### `skill.frontmatter.schema.json`

Required fields in skill Markdown frontmatter:
- `title` (string)
- `provider` (string)
- `category` (string)
- `triggers` (array of strings)

### `agent.frontmatter.schema.json`

Required fields in agent `metadata.json`:
- `id` (string)
- `name` (string)
- `provider` (string)
- `roles` (array of install role strings)
- `skills` (array of skill ID references)

### `mcp-reference.schema.json`

Structure for MCP (Model Context Protocol) references defining external tool integrations.

### `rule.schema.json`

Structure for harness rules that constrain agent behavior.

---

## 🧠 Skill File Format

Skills are Markdown files at `skills/<provider>/<skill-id>.md`:

```markdown
---
title: "Descriptive Skill Title"
provider: aws
category: security
triggers:
  - "check S3 bucket policy"
  - "audit IAM permissions"
allowed_tools: []
---

# Skill Content

Step-by-step guidance the agent follows...
```

---

## 🤖 Agent File Format

Agents live at `agents/<provider>/<agent-id>/metadata.json`:

```json
{
  "id": "aws-iam-auditor",
  "name": "AWS IAM Auditor",
  "provider": "aws",
  "description": "Audits IAM policies for least-privilege violations",
  "roles": ["cloud-security-engineer"],
  "skills": ["aws/iam-policy-audit", "aws/iam-access-analyzer"],
  "harnesses": {
    "claude": true,
    "codex": true,
    "copilot": true,
    "cursor": true,
    "gemini": true,
    "kiro": true
  }
}
```

---

## 📄 Steering Files

### `CLAUDE.md` (repo root)

Provides Claude Code with project context, conventions, and constraints.

### `AGENTS.md` (repo root)

Universal agent instructions applicable to all harnesses.

### `.github/copilot-instructions.md`

GitHub Copilot-specific context and instructions.

---

## Jekyll Configuration (`_config.yml`)

```yaml
title: "Vanguard Frontier Agentic"
baseurl: "/vanguard-frontier-agentic"
markdown: kramdown
data_dir: docs/_data
plugins:
  - jekyll-seo-tag
```

The site has no gem theme: layouts live in `_layouts/` and `_includes/`, and their Tailwind CSS and JavaScript are compiled from `_frontend/` by `npm run docs-site:build`. See [GitHub Pages Setup](../github-pages/) for the full layout.

The site's build tools have their own package, `_frontend/package.json`, with a separate lockfile, so the root package never installs them:

```bash
npm run docs-site:install   # npm ci --prefix _frontend --ignore-scripts
npm run docs-site:build     # regenerate docs/_data/catalog.yml, compile CSS/JS/fonts
npm run docs-site:serve     # build, then jekyll serve with live reload
```

`docs/_data/catalog.yml` is a build output (git-ignored): `docs-site:build` regenerates it from the same on-disk count contract as the README, so the site's counts always match the README's.

The `exclude` list prevents Jekyll from processing non-documentation directories (agents, skills, node_modules, etc.).

---

## ✅ How to Verify This Works

```bash
# Validate all schemas are enforced
npm run validate:skill-schema
npm run validate:agent-schema

# Confirm catalog matches filesystem
npm run validate:catalog

# Check all generation outputs are current
npm run manifest:check
npm run validate:plugin-manifest
npm run validate:kiro-powers
```

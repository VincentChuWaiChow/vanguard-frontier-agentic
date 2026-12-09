/**
 * The catalog count contract, shared by every generator that prints catalog
 * numbers (README.md via generate-readme-counts.mjs, the Jekyll site's
 * docs/_data/catalog.yml via generate-docs-data.mjs).
 *
 * Counts are derived from the files on disk, never from a derived index, so
 * two surfaces can never disagree because one of them read a stale index:
 *   skills    = SKILL.md files under skills/ (recursive)
 *   agents    = metadata.json files under agents/ (recursive)
 *   providers = distinct `provider` values across those agent metadata files
 *   roles     = keys under `.roles` in catalog/install-roles.json
 *   rules     = length of the JSON array in catalog/rules.json
 *   mcp       = length of the JSON array in catalog/mcp-references.json
 *
 * tests/validate-readme-counts.mjs re-derives the same contract independently;
 * keep the two in step if the contract ever changes.
 *
 * Deterministic: reads only committed files, and every map/list it returns is
 * sorted, so output is stable across filesystems and runs.
 */

import fs from "node:fs";
import path from "node:path";

/** Recursively list all files under `dir`, relative to `dir`, sorted. */
function listFiles(dir) {
  return fs
    .readdirSync(dir, { recursive: true })
    .map(String)
    .sort();
}

function readJson(repoRoot, rel) {
  return JSON.parse(fs.readFileSync(path.join(repoRoot, rel), "utf8"));
}

/**
 * @param {string} repoRoot absolute path to the repository root
 */
export function computeCatalogCounts(repoRoot) {
  const skillEntryFiles = listFiles(path.join(repoRoot, "skills")).filter(
    (f) => path.basename(f) === "SKILL.md",
  );
  const skillsPerDirectory = new Map();
  for (const f of skillEntryFiles) {
    const directory = f.split(path.sep)[0];
    skillsPerDirectory.set(directory, (skillsPerDirectory.get(directory) ?? 0) + 1);
  }

  const agentMetaFiles = listFiles(path.join(repoRoot, "agents")).filter((f) =>
    f.endsWith("metadata.json"),
  );
  const agentsPerProvider = new Map();
  for (const f of agentMetaFiles) {
    const m = readJson(repoRoot, path.join("agents", f));
    if (m.provider) {
      agentsPerProvider.set(m.provider, (agentsPerProvider.get(m.provider) ?? 0) + 1);
    }
  }
  const providers = [...agentsPerProvider.keys()].sort();

  const rolesData = readJson(repoRoot, "catalog/install-roles.json");
  const roleIds = Object.keys(rolesData.roles).sort();
  const rulesData = readJson(repoRoot, "catalog/rules.json");
  const mcpData = readJson(repoRoot, "catalog/mcp-references.json");
  // Kiro Powers are optional per provider (CLAUDE.md), so they are counted from disk,
  // never inferred from the provider count.
  const powersDir = path.join(repoRoot, "powers");
  const powerList = fs.existsSync(powersDir)
    ? fs.readdirSync(powersDir, { withFileTypes: true })
        .filter((d) => d.isDirectory() && d.name.startsWith("vanguard-")
          && fs.existsSync(path.join(powersDir, d.name, "POWER.md")))
        .map((d) => d.name)
        .sort()
    : [];

  return {
    skills: skillEntryFiles.length,
    agents: agentMetaFiles.length,
    providers: providers.length,
    roles: roleIds.length,
    rules: Array.isArray(rulesData) ? rulesData.length : 0,
    mcp: Array.isArray(mcpData) ? mcpData.length : 0,
    powers: powerList.length,
    ...computeGateCounts(repoRoot),
    providerList: providers,
    roleIds,
    powerList,
    agentsPerProvider,
    skillsPerDirectory,
  };
}

/**
 * Validation-gate and maestro-routing counts (shared by generate-board-counts.mjs
 * and generate-docs-data.mjs):
 *   gates     = distinct validate:* scripts the `validate` chain actually runs
 *               (a script that exists but is not wired in is not an enforced gate)
 *   maestros  = tests/fixtures/*-maestro-routing directories
 *   scenarios = what validate-maestro-routing.py counts: inputs/*.json in each
 *               *-maestro-routing directory that has a taxonomy.json
 *
 * @param {string} repoRoot absolute path to the repository root
 */
export function computeGateCounts(repoRoot) {
  const pkg = readJson(repoRoot, "package.json");
  const gates = new Set((pkg.scripts?.validate ?? "").match(/validate:[a-z0-9-]+/g) ?? []).size;

  const fixturesDir = path.join(repoRoot, "tests", "fixtures");
  const routingDirs = fs.existsSync(fixturesDir)
    ? fs.readdirSync(fixturesDir).filter((d) => d.endsWith("-maestro-routing"))
    : [];
  let scenarios = 0;
  for (const d of routingDirs) {
    const inputs = path.join(fixturesDir, d, "inputs");
    if (!fs.existsSync(path.join(fixturesDir, d, "taxonomy.json")) || !fs.existsSync(inputs)) continue;
    scenarios += fs.readdirSync(inputs).filter((f) => f.endsWith(".json")).length;
  }
  return { gates, maestros: routingDirs.length, scenarios };
}

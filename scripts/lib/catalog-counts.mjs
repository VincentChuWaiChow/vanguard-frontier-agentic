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

  return {
    skills: skillEntryFiles.length,
    agents: agentMetaFiles.length,
    providers: providers.length,
    roles: roleIds.length,
    rules: Array.isArray(rulesData) ? rulesData.length : 0,
    mcp: Array.isArray(mcpData) ? mcpData.length : 0,
    providerList: providers,
    roleIds,
    agentsPerProvider,
    skillsPerDirectory,
  };
}

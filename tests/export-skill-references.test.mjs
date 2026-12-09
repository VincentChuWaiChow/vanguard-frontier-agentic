#!/usr/bin/env node
/**
 * Every exported agent must name skills that exist where the export put them.
 *
 * Catalog adapters spell the repository path skills/<provider>/<name>/SKILL.md, which a
 * consumer repository does not have. The exporter installs each bundled skill under the
 * platform's skill directory (catalog/harness-profiles.json skill_export.dir) and points
 * the agent there; Kiro agents also list the skill as a skill:// resource, since a Kiro
 * custom agent loads a skill only that way. Under --no-skills nothing is rewritten, so the
 * adapter's fail-closed sentence still applies to the missing skill.
 *
 * Run: node tests/export-skill-references.test.mjs
 */

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { addSkillResources, rewriteSkillReferences } from "../scripts/export-marketplace-agents.mjs";
import { loadHarnessProfiles, skillExportDirs } from "../scripts/lib/harness-profiles.mjs";

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const exporter = path.join(repoRoot, "scripts", "export-marketplace-agents.mjs");
const DIRS = skillExportDirs(loadHarnessProfiles());

// A Rust agent whose adapters name its companion skill on every harness.
const AGENT = "rust-maestro-agent";
const SKILL = "rust-maestro";
const CATALOG_REF = /(?<![\w./-])skills\/[a-z0-9-]+\/[a-z0-9-]+\//;

function exportTo(platform, extra = [], agent = AGENT) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "vfa-skillref-"));
  const r = spawnSync(
    process.execPath,
    [exporter, "--platform", platform, "--agents", agent, "--repo", dir, ...extra],
    { encoding: "utf8", cwd: dir },
  );
  assert.equal(r.status, 0, `[${platform}] export failed:\n${r.stderr}`);
  return dir;
}

function agentFiles(dir) {
  const out = [];
  for (const sub of fs.readdirSync(dir)) {
    const agents = path.join(dir, sub, "agents");
    if (!fs.existsSync(agents)) continue;
    for (const f of fs.readdirSync(agents)) out.push(path.join(agents, f));
  }
  return out;
}

/** Workspace-relative SKILL.md paths an exported agent names, in any spelling. */
function namedSkillFiles(text) {
  return [...text.matchAll(/([.\w-]+(?:\/[.\w-]+)*\/[a-z0-9-]+)\/SKILL\.md/g)].map((m) => `${m[1]}/SKILL.md`);
}

for (const platform of ["cursor", "kiro", "kiro-ide", "kiro-cli", "claude-code", "copilot", "gemini"]) {
  const dir = exportTo(platform);
  try {
    const root = DIRS[platform];
    assert.ok(root, `[${platform}] profile ships no skill export`);
    assert.ok(
      fs.existsSync(path.join(dir, root, SKILL, "SKILL.md")),
      `[${platform}] ${root}/${SKILL}/SKILL.md was not installed`,
    );
    for (const file of agentFiles(dir)) {
      const text = fs.readFileSync(file, "utf8");
      const rel = path.relative(dir, file);
      assert.ok(!CATALOG_REF.test(text), `[${platform}] ${rel} still names a catalog skill path`);
      const named = namedSkillFiles(text).filter((p) => !p.startsWith("skill://"));
      assert.ok(named.includes(`${root}/${SKILL}/SKILL.md`), `[${platform}] ${rel} does not name ${root}/${SKILL}/SKILL.md`);
      for (const p of named) {
        assert.ok(fs.existsSync(path.join(dir, p)), `[${platform}] ${rel} names ${p}, which the export did not install`);
      }
      const uri = `skill://${root}/${SKILL}/SKILL.md`;
      if (platform.startsWith("kiro")) {
        const resources = file.endsWith(".json")
          ? JSON.parse(text).resources
          : /^resources:\n((?:  - .*\n)+)/m.exec(text)?.[1];
        assert.ok(resources && String(resources).includes(uri), `[${platform}] ${rel} does not list ${uri}`);
      } else {
        assert.ok(!text.includes("skill://"), `[${platform}] ${rel} lists a skill:// resource`);
      }
    }
    console.log(`PASS  ${platform}: skill installed under ${root} and every named skill path resolves`);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

// --no-skills: no skill tree, and the adapter keeps its catalog path and no resources.
for (const platform of ["cursor", "kiro"]) {
  const dir = exportTo(platform, ["--no-skills"]);
  try {
    assert.ok(!fs.existsSync(path.join(dir, DIRS[platform])), `[${platform}] --no-skills installed skills`);
    for (const file of agentFiles(dir)) {
      const text = fs.readFileSync(file, "utf8");
      assert.ok(CATALOG_REF.test(text), `[${platform}] --no-skills rewrote ${path.relative(dir, file)}`);
      assert.ok(!text.includes("skill://"), `[${platform}] --no-skills added a resource`);
    }
    console.log(`PASS  ${platform} --no-skills: nothing bundled, nothing rewritten`);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

// Kiro lists every bundled companion as a resource, even one the adapter names by id only
// (it never spells the catalog path, so the rewrite alone finds nothing to list).
{
  const BY_ID = "wordpress-security-agent";
  const catalog = JSON.parse(fs.readFileSync(path.join(repoRoot, "catalog", "agents.json"), "utf8"));
  const entry = (Array.isArray(catalog) ? catalog : catalog.agents).find((a) => a.id === BY_ID);
  assert.ok(entry?.companion_skills?.length, `${BY_ID} must declare companion_skills`);
  const dir = exportTo("kiro", [], BY_ID);
  try {
    const files = agentFiles(dir);
    assert.equal(files.length, 2, `[kiro] expected the kiro-ide and kiro-cli adapters, got ${files.length}`);
    for (const file of files) {
      const text = fs.readFileSync(file, "utf8");
      for (const skill of entry.companion_skills) {
        const uri = `skill://${DIRS.kiro}/${skill}/SKILL.md`;
        assert.ok(text.includes(JSON.stringify(uri)), `[kiro] ${path.basename(file)} does not list ${uri}`);
        assert.ok(fs.existsSync(path.join(dir, DIRS.kiro, skill, "SKILL.md")), `[kiro] ${skill} not installed`);
      }
    }
    console.log(`PASS  kiro: ${BY_ID} lists every companion skill as a resource`);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

// A --provider export ships every skill its agents declare or name, even one another
// provider owns, so no exported agent points at a skill that is not there; the exporter
// names each such skill on stderr. Skills nobody asked for stay out (role skills and the
// name-paired fallback keep the provider scope).
{
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "vfa-skillref-"));
  try {
    const run = (provider) => spawnSync(
      process.execPath,
      [exporter, "--platform", "cursor", "--provider", provider, "--repo", dir, "--dry-run"],
      { encoding: "utf8", cwd: dir },
    );
    const scoped = run("kubernetes");
    assert.equal(scoped.status, 0, scoped.stderr);
    assert.match(scoped.stderr, /--provider kubernetes: bundling \d+ skill\(s\) owned by another provider/);
    assert.match(scoped.stderr, /kubernetes-live-network-policy-guard-agent -> cilium-network-policy-review \(cilium\)/);
    assert.match(scoped.stdout, /export skill: cilium-network-policy-review/, "a declared companion was dropped");
    assert.doesNotMatch(scoped.stdout, /export skill: cilium-dataplane-diagnostics\b/, "a skill no kubernetes agent needs was bundled");
    const own = run("cilium");
    assert.equal(own.status, 0, own.stderr);
    assert.doesNotMatch(own.stderr, /owned by another provider/, "a board whose skills are its own was warned");
    console.log("PASS  --provider: cross-provider companions are bundled and named");
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

// A bulk selection skips an agent without the platform's variants and names it; --agents
// fails on the same agent instead of exporting something incomplete.
{
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "vfa-skillref-"));
  try {
    const gap = "nvidia-model-promotion-gatekeeper-agent"; // ships claude-code and cursor only
    const role = spawnSync(process.execPath,
      [exporter, "--platform", "kiro", "--role", "cloud-ai-platform-engineer", "--repo", dir, "--dry-run"],
      { encoding: "utf8", cwd: dir });
    assert.equal(role.status, 0, role.stderr);
    assert.match(role.stderr, new RegExp(`--role cloud-ai-platform-engineer on platform 'kiro': skipped \\d+ agent\\(s\\).*${gap}`));
    assert.doesNotMatch(role.stdout, new RegExp(`export agent: ${gap}`));
    const one = spawnSync(process.execPath,
      [exporter, "--platform", "kiro", "--agents", gap, "--repo", dir, "--dry-run"],
      { encoding: "utf8", cwd: dir });
    assert.equal(one.status, 1, "--agents must not skip silently");
    assert.match(one.stderr, /does not have a kiro-ide harness variant/);
    console.log("PASS  --role skips and names an agent without the variant; --agents fails");
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

// A mistyped flag fails before anything is written, and names the flag it resembles.
{
  const r = spawnSync(process.execPath, [exporter, "--platform", "cursor", "--jprovider", "aws"], { encoding: "utf8" });
  assert.equal(r.status, 1, "a mistyped flag must fail");
  assert.match(r.stderr, /Unknown option '--jprovider'/);
  assert.match(r.stderr, /Did you mean --provider\?/);
  const far = spawnSync(process.execPath, [exporter, "--platform", "cursor", "--zzzzzz", "x"], { encoding: "utf8" });
  assert.equal(far.status, 1);
  assert.doesNotMatch(far.stderr, /Did you mean/, "an unrelated flag got a suggestion");
  console.log("PASS  unknown flag: fails and suggests the nearest real flag");
}

// Unit: only a bundled skill under its own provider is rewritten.
{
  const bundled = new Map([["a", "skills/p/a"]]);
  const text = "read `skills/p/a/SKILL.md`, `skills/q/a/SKILL.md`, `skills/p/b/SKILL.md`, `.claude/skills/p/a/x`";
  const { content, skills } = rewriteSkillReferences(text, bundled, ".cursor/skills");
  assert.equal(
    content,
    "read `.cursor/skills/a/SKILL.md`, `skills/q/a/SKILL.md`, `skills/p/b/SKILL.md`, `.claude/skills/p/a/x`",
  );
  assert.deepEqual(skills, ["a"]);
  console.log("PASS  rewriteSkillReferences: bundled skill under its own provider only");
}

// Unit: resources are added once, and an agent that already declares them is refused.
{
  const md = '---\nname: "x"\n---\n\nbody\n';
  const out = addSkillResources(md, "markdown", "skill", ".kiro/skills", ["a"]);
  assert.equal(out, '---\nname: "x"\nresources:\n  - "skill://.kiro/skills/a/SKILL.md"\n---\n\nbody\n');
  assert.throws(() => addSkillResources(out, "markdown", "skill", ".kiro/skills", ["a"]), /already declares resources/);
  assert.throws(() => addSkillResources("no frontmatter\n", "markdown", "skill", ".kiro/skills", ["a"]), /no YAML frontmatter/);
  const json = addSkillResources('{"name":"x","resources":["skill://.kiro/skills/a/SKILL.md"]}', "json", "skill", ".kiro/skills", ["a", "b"]);
  assert.deepEqual(JSON.parse(json).resources, ["skill://.kiro/skills/a/SKILL.md", "skill://.kiro/skills/b/SKILL.md"]);
  assert.equal(addSkillResources(md, "markdown", "skill", ".kiro/skills", []), md);
  console.log("PASS  addSkillResources: markdown and JSON, no duplicates, refusals");
}

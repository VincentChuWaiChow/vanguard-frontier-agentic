import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";
import { exportPlatforms, resolveHarnessProfiles } from "../scripts/lib/harness-profiles.mjs";

// Regression tests for exporter review findings. Each runs a copy of the exporter over the
// export-plan fixture package, as tests/export-plan.test.mjs does.
process.umask(0o022);

const repository = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixtures = path.join(repository, "tests/fixtures/export-plan");
// The same probe as tests/export-apply.test.mjs (a test file cannot import another without
// running its tests): on Windows a symbolic link needs SeCreateSymbolicLinkPrivilege
// (Developer Mode or elevation); without it a link case is skipped, never passed.
const symlinkCapability = process.platform !== "win32" || (() => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "vfa-symlink-probe-"));
  try {
    fs.writeFileSync(path.join(dir, "f"), "");
    fs.symlinkSync(path.join(dir, "f"), path.join(dir, "l"), "file");
    return true;
  } catch (error) {
    if (error.code === "EPERM") return false;
    throw error;
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
})();
const NO_SYMLINK = "UNVERIFIED on this host: a file or directory symbolic link needs SeCreateSymbolicLinkPrivilege (Developer Mode or elevation), which this Windows runner lacks";

function setup(t) {
  const root = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), "vfa-review-"));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const source = path.join(root, "package");
  fs.cpSync(path.join(fixtures, "package"), source, { recursive: true });
  fs.mkdirSync(path.join(source, "scripts/lib"), { recursive: true });
  const script = path.join(source, "scripts/export-marketplace-agents.mjs");
  fs.copyFileSync(path.join(repository, "scripts/export-marketplace-agents.mjs"), script);
  fs.copyFileSync(path.join(repository, "scripts/lib/harness-profiles.mjs"), path.join(source, "scripts/lib/harness-profiles.mjs"));
  fs.copyFileSync(path.join(repository, "catalog/harness-profiles.json"), path.join(source, "catalog/harness-profiles.json"));
  const target = path.join(root, "consumer");
  const planFile = path.join(root, "approved.json");
  function run(args, options = {}) {
    const result = spawnSync(process.execPath, [...(options.preload ? ["--import", pathToFileURL(options.preload).href] : []), script, ...args], {
      cwd: root, encoding: "utf8", timeout: 60000, maxBuffer: 10 * 1024 * 1024,
    });
    assert.ifError(result.error);
    assert.equal(result.signal, null, result.stderr);
    return result;
  }
  function preview(args) {
    const result = run([...args, "--repo", target, "--plan-json"]);
    assert.equal(result.status, 0, result.stderr);
    fs.writeFileSync(planFile, result.stdout, { mode: 0o600 });
    return JSON.parse(result.stdout);
  }
  return { root, source, script, target, planFile, run, preview };
}

const codexAlpha = ["--platform", "codex", "--agents", "alpha-agent", "--no-skills"];

test("F0: a size limit met while --apply-plan re-plans is PLAN_LIMIT, not a generic PLAN_INVALID", (t) => {
  const env = setup(t);
  env.preview(codexAlpha);
  assert.equal(env.run(["--apply-plan", env.planFile]).status, 0);
  env.preview([...codexAlpha, "--force"]);
  const destination = path.join(env.target, ".codex/agents/alpha-agent.toml");
  // A sparse file: the planner refuses it by size, before reading it.
  fs.truncateSync(destination, 257 * 1024 * 1024);
  const applied = env.run(["--apply-plan", env.planFile]);
  assert.equal(applied.status, 1);
  assert.equal(applied.stdout, "");
  assert.match(applied.stderr, /^\[vfa\] PLAN_LIMIT: destination file exceeds 256 MiB: .*alpha-agent\.toml\n$/);
});

test("F2: a failed --apply-plan write names its cause on stderr, never on protocol stdout", (t) => {
  const env = setup(t);
  env.preview(["--platform", "codex", "--agents", "alpha-agent"]);
  const hook = path.join(env.root, "mkdir-fault.mjs");
  fs.writeFileSync(hook, `import fs from "node:fs";
const real = fs.mkdirSync;
fs.mkdirSync = function (directory, ...rest) {
  if (String(directory).endsWith(${JSON.stringify(path.join(".codex", "skills"))})) {
    throw Object.assign(new Error("EACCES: permission denied, mkdir '" + directory + "'"), { code: "EACCES" });
  }
  return real.call(this, directory, ...rest);
};
`);
  const applied = env.run(["--apply-plan", env.planFile], { preload: hook });
  assert.equal(applied.status, 1);
  const records = applied.stdout.trim().split("\n").map((line) => JSON.parse(line));
  assert.equal(records.at(-1).code, "WRITE_FAILED");
  assert.ok(!applied.stdout.includes("EACCES"), "the cause stays off protocol stdout");
  assert.match(applied.stderr, /^EACCES: permission denied, mkdir '.*skills'\n\[vfa\] WRITE_FAILED: /);
});

test("F3: --role with --provider skips a role id missing from the catalog that the provider drops, as develop did", (t) => {
  const env = setup(t);
  const roles = path.join(env.source, "catalog/install-roles.json");
  const data = JSON.parse(fs.readFileSync(roles, "utf8"));
  data.roles.reviewers.agents.push("ghost-agent");
  fs.writeFileSync(roles, JSON.stringify(data));
  const scoped = env.run(["--platform", "claude-code", "--role", "reviewers", "--provider", "aws", "--no-skills", "--dry-run", "--repo", env.target]);
  assert.equal(scoped.status, 0, scoped.stderr);
  assert.match(scoped.stdout, /^export agent: alpha-agent \[provider=aws\]$/m);
  // Without --provider the missing id is still refused, in develop's words.
  const whole = env.run(["--platform", "claude-code", "--role", "reviewers", "--no-skills", "--dry-run", "--repo", env.target]);
  assert.equal(whole.status, 1);
  assert.match(whole.stderr, /Role 'reviewers' references unknown agent id: ghost-agent\./);
  // A plan still refuses it, with --provider too.
  const planned = env.run(["--platform", "claude-code", "--role", "reviewers", "--provider", "aws", "--no-skills", "--plan-json", "--repo", env.target]);
  assert.equal(planned.status, 1);
  assert.equal(planned.stdout, "");
  assert.match(planned.stderr, /Role 'reviewers' references unknown agent id: ghost-agent\./);
});

test("F6: a legacy export skips a symlinked skill directory, as develop did; --plan-json still refuses it by path", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const link = path.join(env.source, "skills/aws/zz-linked");
  fs.symlinkSync("../azure/rival", link, "dir");
  const args = ["--platform", "claude-code", "--agents", "alpha-agent", "--repo", env.target];
  const dry = env.run([...args, "--dry-run"]);
  assert.equal(dry.status, 0, dry.stderr);
  assert.doesNotMatch(dry.stdout, /zz-linked/);
  const real = env.run(args);
  assert.equal(real.status, 0, real.stderr);
  assert.equal(fs.existsSync(path.join(env.target, ".claude/skills/zz-linked")), false);
  fs.rmSync(env.target, { recursive: true, force: true });
  const planned = env.run([...args, "--plan-json"]);
  assert.equal(planned.status, 1);
  assert.equal(planned.stdout, "");
  assert.equal(planned.stderr, `Refusing symbolic link in skill source: ${link}\n`);
});

test("F7: malformed skill metadata JSON is refused with the file's path", (t) => {
  const env = setup(t);
  const metadata = path.join(env.source, "skills/aws/gamma/metadata.json");
  fs.writeFileSync(metadata, "{");
  const result = env.run(["--platform", "claude-code", "--agents", "alpha-agent", "--dry-run", "--repo", env.target]);
  assert.equal(result.status, 1);
  assert.equal(result.stderr, `Malformed skill metadata: ${metadata}\n`);
});

test("F8: a legacy export ignores a symlinked catalog index it never reads, as develop did; --plan-json still refuses it", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const manifest = path.join(env.source, "catalog/skill-manifest.json");
  fs.writeFileSync(path.join(env.source, "catalog/skill-manifest.real.json"), "{}\n");
  fs.symlinkSync("skill-manifest.real.json", manifest);
  const args = ["--platform", "codex", "--agents", "alpha-agent", "--no-skills", "--repo", env.target];
  const dry = env.run([...args, "--dry-run"]);
  assert.equal(dry.status, 0, dry.stderr);
  const real = env.run(args);
  assert.equal(real.status, 0, real.stderr);
  assert.match(real.stdout, /^installed\talpha-agent\tcodex\t/m);
  fs.rmSync(env.target, { recursive: true, force: true });
  const planned = env.run([...args, "--plan-json"]);
  assert.equal(planned.status, 1);
  assert.equal(planned.stdout, "");
  assert.equal(planned.stderr, `Refusing to read catalog: symbolic link ${manifest}\n`);
});

test("F9: agent metadata without harness_variants is listed and skipped in a bulk export, as develop did", (t) => {
  const env = setup(t);
  const dir = path.join(env.source, "agents/aws/delta-agent");
  fs.mkdirSync(dir);
  fs.writeFileSync(path.join(dir, "metadata.json"), JSON.stringify({ id: "delta-agent", name: "delta-agent", provider: "aws", summary: "Placeholder" }));
  const listed = env.run(["--list"]);
  assert.equal(listed.status, 0, listed.stderr);
  assert.match(listed.stdout, /^delta-agent\taws\tdelta-agent$/m);
  const bulk = env.run(["--platform", "claude-code", "--provider", "aws", "--no-skills", "--dry-run", "--repo", env.target]);
  assert.equal(bulk.status, 0, bulk.stderr);
  assert.match(bulk.stderr, /skipped 1 agent\(s\) without claude-code harness variant\(s\): delta-agent\./);
  // A harness_variants of the wrong type is still malformed.
  fs.writeFileSync(path.join(dir, "metadata.json"), JSON.stringify({ id: "delta-agent", provider: "aws", harness_variants: [] }));
  const wrong = env.run(["--list"]);
  assert.equal(wrong.status, 1);
  assert.equal(wrong.stderr, `Malformed agent metadata: ${path.join(dir, "metadata.json")}\n`);
});

test("F1: --platform naming an inherited object key is an unsupported platform, not a TypeError", (t) => {
  const env = setup(t);
  for (const platform of ["constructor", "__proto__", "CONSTRUCTOR"]) {
    const result = env.run(["--platform", platform, "--agents", "alpha-agent", "--repo", env.target]);
    assert.equal(result.status, 1, platform);
    assert.match(result.stderr, new RegExp(`^Unsupported platform: ${platform}\\n`), platform);
    assert.equal(fs.existsSync(env.target), false, platform);
  }
});

const profilesDocument = () => JSON.parse(fs.readFileSync(path.join(repository, "catalog/harness-profiles.json"), "utf8"));

test("F12: composite members whose skill_export holds the same values in another key order agree", () => {
  const document = profilesDocument();
  const own = resolveHarnessProfiles(document)["kiro-ide"].skill_export;
  document.harnesses["kiro-cli"].skill_export = Object.fromEntries(Object.entries(own).reverse());
  assert.notEqual(JSON.stringify(document.harnesses["kiro-cli"].skill_export), JSON.stringify(own), "precondition: key order differs");
  assert.ok(exportPlatforms(resolveHarnessProfiles(document)).kiro);
  // Different values still disagree.
  document.harnesses["kiro-cli"].skill_export = { ...own, dir: ".kiro/other-skills" };
  assert.throws(() => exportPlatforms(resolveHarnessProfiles(document)), /composite platform kiro .* needs one skill_export for every member/);
});

test("F13: extends naming an inherited object key is refused, as harness_base.py refuses it", () => {
  for (const parent of ["constructor", "toString", "__proto__"]) {
    const document = profilesDocument();
    const resolved = resolveHarnessProfiles(profilesDocument())["kiro-cli"];
    document.harnesses["kiro-cli"] = { ...resolved, extends: parent };
    assert.throws(() => resolveHarnessProfiles(document), /kiro-cli: extends must name a harness that extends nothing/, parent);
  }
});

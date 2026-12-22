import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";

// The exporter creates a new agent file under the umask it inherits (0o666 & ~umask, as
// develop's open() did), and the fixed mode oracles below hold under 022: pin it, so the
// gate does not depend on the runner's umask. A test that needs another umask sets it in
// the exporter it runs with a preload, without a shell (umaskPreload, exportTo's mask).
// A skill file keeps its source's mode, and the checkout gave the fixtures modes under the
// cloner's umask (0664 under 002), so setup() sets the copied fixtures to git's 644/755.
process.umask(0o022);

const repository = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixtures = path.join(repository, "tests/fixtures/export-plan");
// Captured with the unmodified legacy CLI BEFORE implementation. These final
// bytes, modes, stdout and stderr are fixed oracles, not planner-generated data.
const contracts = JSON.parse(fs.readFileSync(path.join(fixtures, "legacy-contracts.json"), "utf8"));
const hash = (value) => createHash("sha256").update(value).digest("hex");
function canonical(value) {
  if (Array.isArray(value)) return `[${value.map(canonical).join(",")}]`;
  if (value && typeof value === "object") return `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canonical(value[key])}`).join(",")}}`;
  return JSON.stringify(value);
}
// Windows has no POSIX permission bits: Node reports a writable file or directory as
// 0o666 and a read-only one (FILE_ATTRIBUTE_READONLY) as 0o444, and chmod only toggles
// that attribute. On win32 a POSIX mode oracle is compared as the outcome Windows can
// show, writable or read-only, so a stray read-only attribute still fails; elsewhere the
// oracle is used unchanged. (D6 specifies no Windows counterpart to its mode rules:
// evals/windows-unverified.md.)
const winMode = (mode) => process.platform === "win32" ? ((mode & 0o200) ? 0o666 : 0o444) : mode;
// Creating a file or directory symbolic link on Windows needs SeCreateSymbolicLinkPrivilege
// (Developer Mode or an elevated runner). Without it, a case about a linked directory uses
// a directory junction, which needs no privilege and which the exporter refuses as a
// symbolic link; a case that needs a file link is reported as skipped with the reason,
// never as passed. Off Windows, links are always created as before.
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
const NO_SYMLINK = "UNVERIFIED on this host: a file symbolic link needs SeCreateSymbolicLinkPrivilege (Developer Mode or elevation), which this Windows runner lacks";
const dirLink = (target, link) => fs.symlinkSync(target, link, process.platform === "win32" && !symlinkCapability ? "junction" : "dir");
function digest(plan) {
  const { digest: _digest, ...body } = plan;
  return hash(canonical(body));
}
function setup(t) {
  const root = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), "vfa-plan-Ω "));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const source = path.join(root, "package 東京");
  fs.cpSync(path.join(fixtures, "package"), source, { recursive: true });
  for (const entry of fs.readdirSync(source, { recursive: true })) {
    const stat = fs.lstatSync(path.join(source, entry));
    if (stat.isFile()) fs.chmodSync(path.join(source, entry), stat.mode & 0o111 ? 0o755 : 0o644);
  }
  fs.mkdirSync(path.join(source, "scripts/lib"), { recursive: true });
  const script = path.join(source, "scripts/export-marketplace-agents.mjs");
  fs.copyFileSync(path.join(repository, "scripts/export-marketplace-agents.mjs"), script);
  // The exporter reads its platform paths from the harness profiles it ships with.
  fs.copyFileSync(path.join(repository, "scripts/lib/harness-profiles.mjs"), path.join(source, "scripts/lib/harness-profiles.mjs"));
  fs.copyFileSync(path.join(repository, "catalog/harness-profiles.json"), path.join(source, "catalog/harness-profiles.json"));
  const target = path.join(root, "consumer Ω", "not yet created");
  function run(args, options = {}) {
    const result = spawnSync(process.execPath, [script, ...args, "--repo", target], {
      cwd: root, encoding: "utf8", timeout: 30000, maxBuffer: 10 * 1024 * 1024, ...options,
    });
    assert.ifError(result.error);
    assert.equal(result.signal, null, result.stderr);
    return result;
  }
  return { root, source, script, target, run };
}
function readOpenedFile(file) {
  const fd = fs.openSync(file, fs.constants.O_RDONLY | (fs.constants.O_NOFOLLOW ?? 0));
  try {
    return { stat: fs.fstatSync(fd, { bigint: true }), bytes: fs.readFileSync(fd) };
  } finally {
    fs.closeSync(fd);
  }
}
function snapshot(root, directories = false) {
  if (!fs.existsSync(root)) return null;
  const result = {};
  function visit(dir) {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const file = path.join(dir, entry.name);
      const relative = path.relative(root, file).split(path.sep).join("/");
      if (entry.isSymbolicLink()) result[relative] = { link: fs.readlinkSync(file) };
      else if (entry.isDirectory()) {
        if (directories) {
          const stat = fs.lstatSync(file, { bigint: true });
          result[relative] = { directory: true, mtime: String(stat.mtimeNs), mode: Number(stat.mode & 0o777n) };
        }
        visit(file);
      } else {
        // Read metadata and bytes from one descriptor so they describe the same file.
        const { bytes, stat } = readOpenedFile(file);
        result[relative] = { base64: bytes.toString("base64"), mode: Number(stat.mode & 0o777n), ...(directories ? { mtime: String(stat.mtimeNs) } : {}) };
      }
    }
  }
  visit(root);
  return result;
}
function expectedFiles(contract, target) {
  return Object.fromEntries(Object.entries(contract.files).map(([relative, value]) => {
    const original = Buffer.from(value.base64, "base64");
    const bytes = relative.endsWith(".toml") ? Buffer.from(original.toString("utf8").replace(/"<TARGET>\/([^"\n]+)"/g, (_match, suffix) => JSON.stringify(path.join(target, suffix)))) : original;
    return [relative, { base64: bytes.toString("base64"), mode: winMode(value.mode) }];
  }));
}
// develop overwrites an agent file in place (O_TRUNC, no chmod), so it keeps the
// existing file's permission bits; a skill file is copied with its source mode. The
// legacy oracles predate that writer (they were captured from copyFileSync), so an
// overwritten agent file's mode is the one the test gave it.
const isAgentFile = (relative) => /^\.[^/]+\/agents\//.test(relative);
function keptAgentModes(files, mode) {
  return Object.fromEntries(Object.entries(files).map(([relative, value]) => [relative, isAgentFile(relative) ? { ...value, mode: winMode(mode) } : value]));
}
function expectedStdout(value) {
  return value.replace(/^(installed\t[^\n]*\t)([^\t\n]+)$/gm, (_match, prefix, relative) => prefix + relative.split("/").join(path.sep));
}
function argsFor(contract) { return contract.args.filter((arg) => arg !== "--dry-run"); }
function readPlan(result, status = 0) {
  assert.equal(result.status, status, result.stderr);
  const plan = JSON.parse(result.stdout);
  assert.equal(plan.protocol, "vfa-export/1");
  assert.equal(plan.type, "export-plan");
  assert.equal(plan.canonicalization, "sorted-keys-json/v1");
  assert.equal(result.stdout, canonical(plan) + "\n", "stdout is canonical protocol only");
  assert.equal(plan.digest, digest(plan));
  return plan;
}
function verifyFixedPlan(plan, env, contract) {
  assert.equal(plan.protocol, "vfa-export/1");
  assert.equal(plan.digest, digest(plan));
  assert.equal(plan.destination.root, env.target);
  assert.equal(plan.source.root, env.source);
  assert.equal(plan.source.sha256, hash(canonical(plan.source.inputs)));
  for (const input of plan.source.inputs) assert.equal(input.sha256, hash(fs.readFileSync(path.join(env.source, input.path))));
  // Platform paths, skill directories and resource schemes come from the harness profiles.
  for (const profile of ["catalog/harness-profiles.json", "scripts/lib/harness-profiles.mjs"]) {
    assert.ok(plan.source.inputs.some((input) => input.path === profile), `${profile} is a plan input`);
  }
  assert.deepEqual(plan.source.catalogs.map((item) => [item.path, item.exists]), [
    ["catalog/agents.json", true], ["catalog/skills.json", true],
    ["catalog/install-roles.json", true], ["catalog/skill-manifest.json", false],
  ]);
  assert.equal(plan.selection_sha256, hash(canonical(plan.selection)));
  assert.equal(plan.options_sha256, hash(canonical(plan.options)));
  const platform = contract.name === "codex" ? "codex" : contract.name === "cursor" ? "cursor" : contract.name === "kiro" ? "kiro" : "claude-code";
  assert.deepEqual(plan.options, { platform, force: false, noSkills: contract.name === "no-skills" });
  const agents = contract.name === "provider" ? ["alpha-agent", "gamma-agent"] : ["alpha-agent"];
  assert.deepEqual(plan.selection.agents, agents);
  // alpha-agent declares rival (azure) as a companion, so it ships with --provider aws too.
  const skills = ["role-provider", "provider"].includes(contract.name) ? ["alpha", "gamma", "rival", "shared-ref"] : ["alpha", "rival", "shared-ref"];
  assert.deepEqual(plan.selection.skills, contract.name === "no-skills" ? [] : skills);
  const expected = expectedFiles(contract, env.target);
  assert.deepEqual(plan.files.map((file) => file.destination.relative).sort(), Object.keys(expected).sort());
  for (const file of plan.files) {
    const rel = file.destination.relative;
    assert.equal(file.destination.path, path.join(env.target, rel));
    assert.equal(file.destination.exists, false);
    assert.equal(file.destination.sha256, null);
    assert.equal(file.action, "create");
    const bytes = Buffer.from(expected[rel].base64, "base64");
    assert.deepEqual(file.final, { sha256: hash(bytes), size: bytes.length, mode: expected[rel].mode });
    assert.equal(file.source.sha256, hash(fs.readFileSync(path.join(env.source, file.source.path))));
    if (file.kind === "agent") {
      const variantFile = { codex: "codex.toml", "claude-code": "claude.md", cursor: "cursor.md", "kiro-ide": "kiro.md", "kiro-cli": "kiro.json" }[file.variant];
      assert.equal(file.source.path, `agents/aws/${file.id}/${variantFile}`);
      // Agent artifacts carry the `# VFA-EXPORT:` marker, except `.json` (kiro-cli).
      // The fixture agents declare no version, so the marker payload is the id alone.
      const marker = { assetId: file.id, version: null };
      // Kiro agents list every bundled companion as a skill:// resource.
      const resources = { skillsDirectory: ".kiro/skills", resourceScheme: "skill", resourceSkills: ["alpha", "rival", "shared-ref"] };
      assert.deepEqual(file.transformation, platform === "codex" ? {
        id: "codex-skill-paths+vfa-export-marker/v1",
        options: { ...marker, targetRoot: env.target, skillsDirectory: ".codex/skills" },
      } : file.variant === "kiro-cli" ? { id: "skill-resources/v1", options: resources }
        : file.variant === "kiro-ide" ? { id: "skill-resources+vfa-export-marker/v1", options: { ...resources, ...marker } }
        : { id: "vfa-export-marker/v1", options: marker });
    } else {
      const provider = file.id === "rival" ? "azure" : file.id === "shared-ref" ? "shared" : "aws";
      assert.equal(file.source.path, `skills/${provider}/${file.id}/${rel.split(`/skills/${file.id}/`)[1]}`);
      assert.deepEqual(file.transformation, { id: "identity/v1", options: {} });
    }
  }
  assert.equal(plan.confirmable, true);
  assert.deepEqual(plan.conflicts, []);
}

test("fixed pre-change legacy stdout/stderr, final bytes and modes remain compatible", (t) => {
  for (const contract of contracts) {
    const env = setup(t);
    const result = env.run(contract.args);
    assert.equal(result.status, 0, `${contract.name}: ${result.stderr}`);
    assert.equal(result.stdout.replaceAll(env.target, "<TARGET>"), expectedStdout(contract.stdout), contract.name);
    assert.equal(result.stderr.replaceAll(env.target, "<TARGET>"), contract.stderr, contract.name);
    assert.deepEqual(snapshot(env.target) ?? {}, expectedFiles(contract, env.target), contract.name);
    if (contract.overwrite) {
      for (const relative of Object.keys(contract.overwrite.files)) {
        const file = path.join(env.target, relative);
        fs.writeFileSync(file, "stale overwrite bytes\r\n");
        fs.chmodSync(file, 0o700);
      }
      const forced = env.run([...contract.args, "--force"]);
      assert.equal(forced.status, 0, forced.stderr);
      assert.equal(forced.stdout, expectedStdout(contract.overwrite.stdout));
      assert.equal(forced.stderr, contract.overwrite.stderr);
      assert.deepEqual(snapshot(env.target), keptAgentModes(expectedFiles(contract.overwrite, env.target), 0o700), `${contract.name} overwrite`);
    }
  }
});

test("real CLI previews all legacy selections with fixed artifact oracles and no missing-root effects", (t) => {
  for (const contract of contracts.filter((item) => item.name !== "dry-run")) {
    const env = setup(t);
    const before = snapshot(env.root, true);
    const plan = readPlan(env.run([...argsFor(contract), "--plan-json"]));
    verifyFixedPlan(plan, env, contract);
    assert.equal(fs.existsSync(path.dirname(env.target)), false);
    assert.deepEqual(snapshot(env.root, true), before, contract.name);
    const second = readPlan(env.run([...argsFor(contract), "--plan-json"]));
    assert.equal(second.digest, plan.digest, "unchanged input identities are stable");
  }
});

test("existing trees have explicit no-force conflicts; dry-run refuses them too; force matches final bytes", (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "claude");
  assert.equal(env.run(contract.args).status, 0);
  const destination = path.join(env.target, ".claude/agents/alpha-agent.md");
  fs.writeFileSync(destination, "existing user bytes\n");
  fs.chmodSync(destination, 0o600);
  const before = snapshot(env.target, true);
  const blocked = readPlan(env.run([...contract.args, "--plan-json"]), 1);
  assert.equal(blocked.confirmable, false);
  assert.equal(blocked.conflicts.length, 10);
  assert.ok(blocked.files.every((file) => file.action === "conflict"));
  assert.equal(blocked.files[0].destination.sha256, hash("existing user bytes\n"));
  // master 9d970af0: --dry-run runs the same collision check as a real run, and both
  // report every existing destination at once, as develop's collision check did.
  const refusal = "Refusing to install: 10 destination(s) already exist and --force was not given. Nothing was written.\n" +
    Object.keys(contract.files).map((relative) => `  ${relative.split("/").join(path.sep)}\n`).join("");
  const preview = env.run([...contract.args, "--dry-run"]);
  assert.equal(preview.status, 1, "a preview must not report success for a refused install");
  assert.equal(preview.stderr, refusal);
  assert.equal(preview.stdout, "", "a refused preview lists no would-be exports");
  assert.equal(env.run([...contract.args, "--dry-run", "--force"]).status, 0);
  const refused = env.run(contract.args);
  assert.equal(refused.status, 1);
  assert.equal(refused.stderr, refusal);
  assert.deepEqual(snapshot(env.target, true), before);
  const forced = readPlan(env.run([...contract.args, "--plan-json", "--force"]));
  assert.ok(forced.files.every((file) => file.action === "overwrite"));
  assert.equal(forced.files[0].final.mode, winMode(0o600), "an overwritten agent file keeps its mode");
  assert.deepEqual(snapshot(env.target, true), before);
  const result = env.run([...contract.args, "--force"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, expectedStdout(contract.stdout));
  assert.deepEqual(snapshot(env.target), keptAgentModes(expectedFiles(contract, env.target), 0o600));
});

test("Codex installer preflight refuses a colliding export before any marketplace mutation", (t) => {
  if (process.platform === "win32") return t.skip("the fake codex launcher is a POSIX shell script");
  const env = setup(t);
  const installer = path.join(env.source, "scripts/install-codex-home.mjs");
  fs.copyFileSync(path.join(repository, "scripts/install-codex-home.mjs"), installer);
  const bin = path.join(env.root, "fake bin");
  fs.mkdirSync(bin);
  const log = path.join(env.root, "codex calls.log");
  fs.writeFileSync(path.join(bin, "codex"), '#!/bin/sh\nprintf \'%s\\n\' "$*" >> "$VFA_FAKE_CODEX_LOG"\n', { mode: 0o755 });
  const install = () => spawnSync(process.execPath, [installer, "--repo", env.target, "--marketplace", "example/fixture-market"], {
    cwd: env.root, encoding: "utf8", timeout: 30000, maxBuffer: 10 * 1024 * 1024,
    env: { ...process.env, PATH: `${bin}${path.delimiter}${process.env.PATH}`, VFA_FAKE_CODEX_LOG: log },
  });
  // Positive: a clean target passes the preflight, updates the marketplace, then exports.
  const first = install();
  assert.equal(first.status, 0, first.stderr);
  assert.deepEqual(fs.readFileSync(log, "utf8").trim().split("\n"), [
    "plugin marketplace add example/fixture-market",
    "plugin marketplace upgrade fixture-market",
  ]);
  assert.ok(fs.existsSync(path.join(env.target, ".codex/agents/alpha-agent.toml")));
  // Negative: a reinstall collides, so the preflight stops before codex runs and nothing changes.
  fs.rmSync(log);
  const before = snapshot(env.target, true);
  const blocked = install();
  assert.notEqual(blocked.status, 0);
  assert.match(blocked.stderr, /\[preflight\] exited 1/);
  assert.match(blocked.stderr, /^Refusing to install: \d+ destination\(s\) already exist and --force was not given\. Nothing was written\.$/m);
  assert.equal(fs.existsSync(log), false, "marketplace must not be touched after a refused preflight");
  assert.deepEqual(snapshot(env.target, true), before);
});

test("a source swapped for a symlink between its check and its read is refused, not exported", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const source = path.join(env.source, "agents/aws/alpha-agent/claude.md");
  // Windows has no O_NOFOLLOW (Node fs "File open constants"), so there the open follows
  // the swapped link and the fstat identity proof refuses the outside file before any read.
  const refusal = process.platform === "win32" ? `Source changed while reading: ${source}\n` : /Refusing to read source: symbolic link/;
  const secret = path.join(env.root, "outside secret.txt");
  fs.writeFileSync(secret, "OUTSIDE-SECRET\n");
  // Replays the race deterministically (master 21f6d9e0): right after the
  // exporter lstat()s the vetted source, swap it for a symlink to an outside
  // file; on the next lstat of that path, put the original back first, so a
  // second path-based identity check sees the vetted file again.
  const hook = path.join(env.root, "swap-hook.mjs");
  const swaps = path.join(env.root, "swaps.log");
  fs.writeFileSync(hook, `import fs from "node:fs";
const target = ${JSON.stringify(source)};
const log = ${JSON.stringify(swaps)};
const real = fs.lstatSync;
let phase = 0;
fs.lstatSync = function (file, ...rest) {
  if (file === target && phase === 1) { fs.unlinkSync(target); fs.renameSync(target + ".vetted", target); fs.appendFileSync(log, "restored\\n"); phase = 2; }
  const stat = real.call(this, file, ...rest);
  if (file === target && phase === 0) { fs.renameSync(target, target + ".vetted"); fs.symlinkSync(${JSON.stringify(secret)}, target); fs.appendFileSync(log, "swapped\\n"); phase = 1; }
  return stat;
};
`);
  // The plan comes first: one won race already puts the outside file's digest
  // (and, for a preview, its rendering) in front of the user. A real install
  // re-reads the source before writing, so the attacker must also win again.
  for (const mode of [["--plan-json"], ["--dry-run"], []]) {
    if (fs.existsSync(`${source}.vetted`)) {
      fs.unlinkSync(source);
      fs.renameSync(`${source}.vetted`, source);
    }
    fs.rmSync(swaps, { force: true });
    const result = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, env.script,
      "--platform", "claude", "--agents", "alpha-agent", ...mode, "--repo", env.target], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assert.ifError(result.error);
    assert.match(fs.readFileSync(swaps, "utf8"), /^swapped\n/, "precondition: the swap happened");
    assert.notEqual(result.status, 0, `${mode}: ${result.stdout}`);
    if (typeof refusal === "string") assert.equal(result.stderr, refusal, String(mode));
    else assert.match(result.stderr, refusal);
    assert.equal(result.stdout.includes("OUTSIDE-SECRET"), false);
    assert.equal(result.stdout.includes(hash("OUTSIDE-SECRET\n")), false, "no plan records the outside file");
    assert.equal(fs.existsSync(path.dirname(env.target)), false, "nothing was written");
  }
});

test("a source under a file lease is retried until the holder releases it, on a bounded schedule", (t) => {
  if (process.platform === "win32") return t.skip("O_NONBLOCK lease refusals are a POSIX open(2) behavior");
  const env = setup(t);
  const source = path.join(env.source, "agents/aws/alpha-agent/claude.md");
  const log = path.join(env.root, "lease.log");
  // Replays a lease deterministically: open() of the leased source fails with
  // EAGAIN, as Linux reports a conflicting lease to an O_NONBLOCK open
  // (fcntl(2), "Leases"), until `releaseAfter` attempts. The exporter's sleeps
  // are recorded instead of slept, so the bound is checked without waiting it out.
  // With `phase`, only opens made inside that exporter function are refused.
  function hook(releaseAfter, phase = null) {
    const file = path.join(env.root, `lease-hook-${releaseAfter}-${phase}.mjs`);
    fs.writeFileSync(file, `import fs from "node:fs";
const target = ${JSON.stringify(source)};
const log = ${JSON.stringify(log)};
const open = fs.openSync;
let refused = 0;
fs.openSync = function (file, ...rest) {
  if (file === target && refused < ${releaseAfter}${phase ? ` && new Error().stack.includes(${JSON.stringify(`at ${phase} `)})` : ""}) {
    refused += 1;
    fs.appendFileSync(log, "refused\\n");
    throw Object.assign(new Error("EAGAIN: resource temporarily unavailable, open '" + file + "'"), { code: "EAGAIN", errno: -11, syscall: "open", path: file });
  }
  return open.call(this, file, ...rest);
};
Atomics.wait = (_array, _index, _value, delay) => { fs.appendFileSync(log, "wait " + delay + "\\n"); return "timed-out"; };
`);
    return pathToFileURL(file).href;
  }
  function exportWith(releaseAfter, mode, phase = null) {
    fs.rmSync(log, { force: true });
    const result = spawnSync(process.execPath, ["--import", hook(releaseAfter, phase), env.script,
      "--platform", "claude", "--agents", "alpha-agent", ...mode, "--repo", env.target], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assert.ifError(result.error);
    const lines = fs.existsSync(log) ? fs.readFileSync(log, "utf8").trim().split("\n") : [];
    const waits = lines.filter((line) => line.startsWith("wait ")).map((line) => Number(line.slice(5)));
    return { result, refused: lines.filter((line) => line === "refused").length, waits };
  }

  // A holder that releases: the export succeeds with the real source bytes,
  // after one sleep per refusal, as a blocking open would have after waiting.
  const released = exportWith(3, ["--plan-json"]);
  assert.equal(released.result.status, 0, released.result.stderr);
  assert.equal(released.refused, 3);
  assert.deepEqual(released.waits, [10, 20, 40]);
  const plan = JSON.parse(released.result.stdout);
  const record = plan.files.find((file) => file.source.path === "agents/aws/alpha-agent/claude.md");
  assert.equal(record.source.sha256, hash(fs.readFileSync(source)));
  assert.equal(fs.existsSync(path.dirname(env.target)), false, "a preview writes nothing");

  // A real install reads every source again before writing; it retries too. Only that
  // pre-write read is refused, so the planning reads cannot use up the refusals.
  const installed = exportWith(2, [], "writeArtifact");
  assert.equal(installed.result.status, 0, installed.result.stderr);
  assert.equal(installed.refused, 2, "precondition: the pre-write read met the lease");
  assert.deepEqual(installed.waits, [10, 20]);
  assert.equal(fs.readFileSync(path.join(env.target, ".claude/agents/alpha-agent.md"), "utf8").includes("VFA-EXPORT"), true);
  fs.rmSync(path.dirname(env.target), { recursive: true, force: true });

  // A holder that never releases: the retries stop once the kernel's default
  // lease-break-time (45 s) has passed, with a message that names the cause.
  for (const mode of [["--plan-json"], ["--dry-run"], []]) {
    const held = exportWith(Number.MAX_SAFE_INTEGER, mode);
    assert.equal(held.result.status, 1, `${mode}: ${held.result.stdout}`);
    assert.equal(held.result.stdout, "");
    assert.match(held.result.stderr, /Cannot read source: another process kept a file lease on .*claude\.md for 46 s/);
    const total = held.waits.reduce((sum, delay) => sum + delay, 0);
    assert.ok(total >= 46000 && total < 46500, `waited ${total} ms in ${held.waits.length} sleeps`);
    assert.ok(held.waits.every((delay) => delay <= 500), "no single sleep exceeds the cap");
    assert.equal(fs.existsSync(path.dirname(env.target)), false, "nothing was written");
  }
});

test("a real Linux file lease on a source delays the export instead of failing it", async (t) => {
  if (process.platform !== "linux") return t.skip("F_SETLEASE is Linux-only");
  const env = setup(t);
  const source = path.join(env.source, "agents/aws/alpha-agent/claude.md");
  // The holder takes a write lease, then releases it 300 ms after the kernel
  // signals the lease break that the exporter's open starts.
  const holder = spawn("python3", ["-I", "-c", `
import fcntl, os, signal, sys, time
fd = os.open(sys.argv[1], os.O_RDONLY)
def release(signum, frame):
    sys.stdout.write("break\\n"); sys.stdout.flush()
    time.sleep(0.3)
    fcntl.fcntl(fd, fcntl.F_SETLEASE, fcntl.F_UNLCK)
signal.signal(signal.SIGIO, release)
try:
    fcntl.fcntl(fd, fcntl.F_SETLEASE, fcntl.F_WRLCK)
except OSError as error:
    sys.stdout.write("unsupported %s\\n" % error); sys.stdout.flush(); sys.exit(0)
sys.stdout.write("ready\\n"); sys.stdout.flush()
time.sleep(20)
`, source], { stdio: ["ignore", "pipe", "inherit"] });
  t.after(() => holder.kill());
  let output = "";
  holder.stdout.setEncoding("utf8");
  const first = await new Promise((resolve, reject) => {
    holder.once("error", (error) => (error.code === "ENOENT" ? resolve("no python3") : reject(error)));
    // "close" follows the last stdout data, so a report the holder printed is never lost.
    holder.once("close", (code, signal) => reject(new Error(`the lease holder exited (${code ?? signal}) before it reported`)));
    holder.stdout.on("data", (chunk) => {
      output += chunk;
      if (output.includes("\n")) resolve(output.split("\n")[0]);
    });
  });
  if (first === "no python3") return t.skip("python3 is unavailable here");
  if (first.startsWith("unsupported")) return t.skip(`this kernel or filesystem refused F_SETLEASE: ${first}`);
  assert.equal(first, "ready");
  const result = env.run(["--platform", "claude", "--agents", "alpha-agent", "--plan-json"]);
  assert.equal(result.status, 0, result.stderr);
  // spawnSync held the event loop, so the holder's report is read only now.
  await new Promise((resolve) => {
    const check = () => (output.includes("break") || holder.exitCode !== null ? resolve() : setTimeout(check, 20));
    check();
  });
  assert.match(output, /break/, "precondition: the export met the lease and started its break");
  const plan = JSON.parse(result.stdout);
  const record = plan.files.find((file) => file.source.path === "agents/aws/alpha-agent/claude.md");
  assert.equal(record.source.sha256, hash(fs.readFileSync(source)));
});

test("an existing destination swapped for a symlink between its check and its read is refused, not digested", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  assert.equal(env.run(["--platform", "claude", "--agents", "alpha-agent"]).status, 0);
  const destination = path.join(env.target, ".claude/agents/alpha-agent.md");
  // As for the source race: without O_NOFOLLOW on Windows, the fstat identity proof refuses.
  const refusal = process.platform === "win32" ? `Destination changed while reading: ${destination}\n` : /Refusing to inspect destination: symbolic link/;
  assert.equal(fs.existsSync(destination), true, "precondition: the destination exists");
  const secret = path.join(env.root, "outside secret.txt");
  fs.writeFileSync(secret, "OUTSIDE-SECRET\n");
  // The source race test's replay, aimed at the destination that a forced
  // re-export digests: swap right after its lstat, restore on the next one.
  const hook = path.join(env.root, "destination-swap-hook.mjs");
  const swaps = path.join(env.root, "destination-swaps.log");
  fs.writeFileSync(hook, `import fs from "node:fs";
const target = ${JSON.stringify(destination)};
const log = ${JSON.stringify(swaps)};
const real = fs.lstatSync;
let phase = 0;
fs.lstatSync = function (file, ...rest) {
  if (file === target && phase === 1) { fs.unlinkSync(target); fs.renameSync(target + ".vetted", target); fs.appendFileSync(log, "restored\\n"); phase = 2; }
  const stat = real.call(this, file, ...rest);
  if (file === target && phase === 0) { fs.renameSync(target, target + ".vetted"); fs.symlinkSync(${JSON.stringify(secret)}, target); fs.appendFileSync(log, "swapped\\n"); phase = 1; }
  return stat;
};
`);
  for (const mode of [["--plan-json"], ["--dry-run"], []]) {
    if (fs.existsSync(`${destination}.vetted`)) {
      fs.unlinkSync(destination);
      fs.renameSync(`${destination}.vetted`, destination);
    }
    fs.rmSync(swaps, { force: true });
    const before = fs.readFileSync(destination);
    const result = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, env.script,
      "--platform", "claude", "--agents", "alpha-agent", "--force", ...mode, "--repo", env.target], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assert.ifError(result.error);
    assert.match(fs.readFileSync(swaps, "utf8"), /^swapped\n/, "precondition: the swap happened");
    assert.notEqual(result.status, 0, `${mode}: ${result.stdout}`);
    if (typeof refusal === "string") assert.equal(result.stderr, refusal, String(mode));
    else assert.match(result.stderr, refusal);
    assert.equal(result.stdout.includes(hash("OUTSIDE-SECRET\n")), false, "no plan records the outside file");
    assert.equal(fs.readFileSync(secret, "utf8"), "OUTSIDE-SECRET\n", "the outside file is untouched");
    const restored = fs.existsSync(`${destination}.vetted`) ? `${destination}.vetted` : destination;
    assert.deepEqual(fs.readFileSync(restored), before, "the destination is not rewritten");
  }
});

test("every platform's O_NOFOLLOW refusal of a symbolic link reads as the symlink refusal", (t) => {
  if (process.platform === "win32") return t.skip("O_NOFOLLOW is a POSIX open(2) flag");
  const env = setup(t);
  const source = path.join(env.source, "agents/aws/alpha-agent/claude.md");
  // Linux and macOS report ELOOP; FreeBSD reports EMLINK and NetBSD EFTYPE.
  for (const code of ["ELOOP", "EMLINK", "EFTYPE"]) {
    const hook = path.join(env.root, `nofollow-${code}.mjs`);
    fs.writeFileSync(hook, `import fs from "node:fs";
const target = ${JSON.stringify(source)};
const open = fs.openSync;
fs.openSync = function (file, ...rest) {
  if (file === target) throw Object.assign(new Error("${code}: open '" + file + "'"), { code: "${code}", syscall: "open", path: file });
  return open.call(this, file, ...rest);
};
`);
    const result = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, env.script,
      "--platform", "claude", "--agents", "alpha-agent", "--plan-json", "--repo", env.target], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, `${code}: ${result.stdout}`);
    assert.equal(result.stdout, "");
    assert.match(result.stderr, /Refusing to read source: symbolic link .*claude\.md/, code);
  }
});

test("a symlinked harness profile is refused, never followed, before any mode uses it", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const profiles = path.join(env.source, "catalog/harness-profiles.json");
  const copy = path.join(env.root, "profiles copy.json");
  const outside = path.join(env.root, "outside secret.txt");
  fs.copyFileSync(profiles, copy);
  fs.writeFileSync(outside, "OUTSIDE-SECRET\n");
  // A valid copy shows the link is not resolved; an outside non-JSON file shows its
  // bytes never reach a parser (whose error would quote them).
  for (const linkTarget of [copy, outside]) {
    fs.rmSync(profiles, { force: true });
    fs.symlinkSync(linkTarget, profiles);
    for (const mode of [["--platform", "claude", "--agents", "alpha-agent", "--plan-json"], ["--help"]]) {
      const label = `${path.basename(linkTarget)} ${mode.join(" ")}`;
      const result = env.run(mode);
      assert.equal(result.status, 1, `${label}: ${result.stdout}`);
      assert.equal(result.stdout, "", label);
      assert.match(result.stderr, /^Refusing to read source: symbolic link .*harness-profiles\.json$/m, label);
      assert.equal(result.stderr.includes("OUTSIDE-SECRET"), false, label);
      assert.doesNotMatch(result.stderr, /^\s+at /m, `${label}: no stack trace`);
      assert.equal(fs.existsSync(path.dirname(env.target)), false, label);
    }
  }
});

test("an unusable harness profile is one line that names the file, not a stack trace", (t) => {
  const env = setup(t);
  const profiles = path.join(env.source, "catalog/harness-profiles.json");
  const cases = [
    ["{ not JSON", /^catalog\/harness-profiles\.json: not valid JSON \(.+\)$/],
    ['{"harnesses": null}', /^catalog\/harness-profiles\.json: harnesses must be an object$/],
    ['{"harnesses": {"base": []}}', /^catalog\/harness-profiles\.json: base: must be an object$/],
  ];
  for (const [content, message] of cases) {
    fs.writeFileSync(profiles, content);
    for (const mode of [["--platform", "claude", "--agents", "alpha-agent", "--plan-json"], ["--help"]]) {
      const label = `${content} ${mode.join(" ")}`;
      const result = env.run(mode);
      assert.equal(result.status, 1, `${label}: ${result.stdout}`);
      assert.equal(result.stdout, "", label);
      assert.deepEqual(result.stderr.trimEnd().split("\n").length, 1, `${label}: ${result.stderr}`);
      assert.match(result.stderr.trimEnd(), message, label);
      assert.equal(fs.existsSync(path.dirname(env.target)), false, label);
    }
  }
});

test("the harness profile is opened once per run and the plan records the bytes it resolved", (t) => {
  const env = setup(t);
  const profiles = path.join(env.source, "catalog/harness-profiles.json");
  const original = fs.readFileSync(profiles);
  // Valid profiles that resolve differently: a plan built from them is visible.
  const swapped = path.join(env.root, "swapped profiles.json");
  const document = JSON.parse(original);
  document.harnesses["claude-code"].adapter.export_dir = ".claude/agents-swapped";
  fs.writeFileSync(swapped, `${JSON.stringify(document, null, 2)}\n`);
  const log = path.join(env.root, "profile-opens.log");
  // Counts every open of the profile path (readFileSync's UTF-8 path skips openSync, so it
  // counts too). With `swap`, the path is replaced by other bytes once the first read is
  // done: a second read by path would see them, the one read that was resolved would not.
  function hook(swap) {
    const file = path.join(env.root, `profile-hook-${swap}.mjs`);
    fs.writeFileSync(file, `import fs from "node:fs";
const target = ${JSON.stringify(profiles)};
const log = ${JSON.stringify(log)};
const open = fs.openSync;
const close = fs.closeSync;
const readFile = fs.readFileSync;
let count = 0;
let descriptor = null;
function read() {
  if (${swap} && count === 1) {
    fs.copyFileSync(${JSON.stringify(swapped)}, target + ".next");
    fs.renameSync(target + ".next", target);
  }
}
fs.openSync = function (file, ...rest) {
  const fd = open.call(this, file, ...rest);
  if (file === target) { count += 1; fs.appendFileSync(log, "open\\n"); descriptor = fd; }
  return fd;
};
fs.closeSync = function (fd, ...rest) {
  const result = close.call(this, fd, ...rest);
  if (fd === descriptor) { descriptor = null; read(); }
  return result;
};
fs.readFileSync = function (file, ...rest) {
  const bytes = readFile.call(this, file, ...rest);
  if (file === target) { count += 1; fs.appendFileSync(log, "open\\n"); read(); }
  return bytes;
};
`);
    return pathToFileURL(file).href;
  }
  function exportWith(swap, mode) {
    fs.rmSync(log, { force: true });
    const result = spawnSync(process.execPath, ["--import", hook(swap), env.script,
      "--platform", "claude", "--agents", "alpha-agent", ...mode, "--repo", env.target], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assert.ifError(result.error);
    assert.equal(result.signal, null, result.stderr);
    const opens = fs.existsSync(log) ? fs.readFileSync(log, "utf8").split("\n").filter(Boolean).length : 0;
    return { result, opens };
  }

  for (const mode of [["--plan-json"], ["--dry-run"], []]) {
    const { result, opens } = exportWith(false, mode);
    assert.equal(result.status, 0, `${mode}: ${result.stderr}`);
    assert.equal(opens, 1, `${mode}: the profile was opened ${opens} times`);
  }
  fs.rmSync(path.dirname(env.target), { recursive: true, force: true });

  const { result, opens } = exportWith(true, ["--plan-json"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(opens, 1);
  assert.equal(hash(fs.readFileSync(profiles)), hash(fs.readFileSync(swapped)), "precondition: the swap happened");
  const plan = JSON.parse(result.stdout);
  const input = plan.source.inputs.find((item) => item.path === "catalog/harness-profiles.json");
  assert.equal(input.sha256, hash(original), "the recorded digest is of the bytes that were resolved");
  assert.deepEqual(plan.files.filter((file) => file.kind === "agent").map((file) => file.destination.relative),
    [".claude/agents/alpha-agent.md"], "the plan was resolved from the original bytes");
});

test("Codex rendering binds final Unicode destination; binary, CRLF, no-final-newline and executable companions are exact", (t) => {
  const env = setup(t);
  const args = ["--platform", "codex", "--agents", "alpha-agent", "--plan-json"];
  const plan = readPlan(env.run(args, { cwd: os.tmpdir() }));
  const changedRoot = path.join(env.root, "another 東京 path");
  // Use the real CLI for an independently located destination.
  const relocatedResult = spawnSync(process.execPath, [env.script, ...args, "--repo", changedRoot], { cwd: os.tmpdir(), encoding: "utf8" });
  const relocated = readPlan(relocatedResult);
  assert.notEqual(plan.files[0].source.sha256, plan.files[0].final.sha256);
  assert.equal(relocated.files[0].source.sha256, plan.files[0].source.sha256);
  assert.notEqual(relocated.files[0].final.sha256, plan.files[0].final.sha256);
  assert.notEqual(relocated.digest, plan.digest);
  assert.equal(fs.existsSync(changedRoot), false);
  assert.equal(env.run(args.slice(0, -1)).status, 0);
  for (const file of plan.files) {
    const bytes = fs.readFileSync(file.destination.path);
    assert.equal(hash(bytes), file.final.sha256);
    assert.equal(bytes.length, file.final.size);
    assert.equal(fs.statSync(file.destination.path).mode & 0o777, file.final.mode);
  }
});

test("a Codex [[skills.config]] path is the installed skill even when the target path spells a catalog skill path", (t) => {
  // The catalog-reference rewrite matches skills/<provider>/<name>/ after a character
  // outside [\w./-]. Run over the absolute [[skills.config]] path, this target's " @skills/
  // aws/alpha/" would become " @.codex/skills/alpha/": a directory the export never made.
  const contract = contracts.find((item) => item.name === "codex");
  const exportTo = (env, extra = []) => {
    const target = path.join(env.root, "work @skills/aws/alpha", "consumer");
    const result = spawnSync(process.execPath, [env.script, ...contract.args, ...extra, "--repo", target], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assert.ifError(result.error);
    return { target, result };
  };
  const configPaths = (target) => [...fs.readFileSync(path.join(target, ".codex/agents/alpha-agent.toml"), "utf8")
    .matchAll(/^path = (".*")$/gm)].map((match) => JSON.parse(match[1]));

  const env = setup(t);
  const { target, result: preview } = exportTo(env, ["--plan-json"]);
  const plan = readPlan(preview);
  const { result } = exportTo(env);
  assert.equal(result.status, 0, result.stderr);
  const expected = expectedFiles(contract, target);
  assert.deepEqual(snapshot(target), expected, "bytes match the legacy oracle at this target");
  const skillDir = path.join(target, ".codex/skills/alpha");
  assert.deepEqual(configPaths(target), [skillDir]);
  assert.ok(fs.existsSync(path.join(skillDir, "SKILL.md")), "the configured skill directory was installed");
  const agent = plan.files.find((file) => file.kind === "agent");
  assert.equal(agent.final.sha256, hash(Buffer.from(expected[".codex/agents/alpha-agent.toml"].base64, "base64")));
  assert.equal(agent.transformation.id, "codex-skill-paths+vfa-export-marker/v1");

  // Catalog references on the lines around [[skills.config]] are still rewritten.
  const named = setup(t);
  fs.writeFileSync(path.join(named.source, "agents/aws/alpha-agent/codex.toml"),
    'name = "alpha-agent"\n# read skills/aws/alpha/SKILL.md first\n[[skills.config]]\npath = "skills/aws/alpha/SKILL.md"\nenabled = true\n# then skills/aws/alpha/references/\n');
  const namedPlan = readPlan(exportTo(named, ["--plan-json"]).result);
  const exported = exportTo(named);
  assert.equal(exported.result.status, 0, exported.result.stderr);
  const bytes = fs.readFileSync(path.join(exported.target, ".codex/agents/alpha-agent.toml"));
  assert.equal(bytes.toString("utf8"),
    `# VFA-EXPORT: {"id":"alpha-agent"}\nname = "alpha-agent"\n# read .codex/skills/alpha/SKILL.md first\n[[skills.config]]\npath = ${JSON.stringify(path.join(exported.target, ".codex/skills/alpha"))}\nenabled = true\n# then .codex/skills/alpha/references/\n`);
  const namedAgent = namedPlan.files.find((file) => file.kind === "agent");
  assert.equal(namedAgent.final.sha256, hash(bytes));
  assert.deepEqual(namedAgent.transformation, {
    id: "codex-skill-paths+skill-references+vfa-export-marker/v1",
    options: { targetRoot: exported.target, skillsDirectory: ".codex/skills", referencedSkills: ["alpha"], assetId: "alpha-agent", version: null },
  });
});

test("fixed semantic and canonical-digest oracles reject negative mutations even with recomputed digests", (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const plan = readPlan(env.run([...contract.args, "--plan-json"]));
  verifyFixedPlan(plan, env, contract);
  for (const mutate of [
    (p) => { p.files[0].final.sha256 = p.files[0].source.sha256; },
    (p) => { p.files[0].destination.relative = "../escaped.toml"; },
    (p) => { p.files[0].transformation.id = "identity/v1"; },
    (p) => { p.selection.agents = ["beta-agent"]; },
    (p) => { p.source.inputs[0].sha256 = "0".repeat(64); },
  ]) {
    const mutated = structuredClone(plan);
    mutate(mutated);
    mutated.digest = digest(mutated);
    assert.throws(() => verifyFixedPlan(mutated, env, contract));
  }
  const changed = structuredClone(plan);
  changed.options.force = true;
  assert.notEqual(changed.digest, digest(changed));
});

test("a Kiro adapter that cannot list its bundled skills is refused before any preview or write", (t) => {
  const env = setup(t);
  // Kiro agents load a skill only through a skill:// resource, which goes in YAML
  // frontmatter; this adapter has none.
  fs.writeFileSync(path.join(env.source, "agents/aws/alpha-agent/kiro.md"), "alpha-agent — café 東京\r\nkiro-ide\r\n");
  for (const extra of [[], ["--dry-run"], ["--plan-json"]]) {
    const result = env.run(["--platform", "kiro", "--agents", "alpha-agent", ...extra]);
    assert.equal(result.status, 1, extra.join(" "));
    assert.equal(result.stdout, "", extra.join(" "));
    assert.equal(result.stderr, "alpha-agent (kiro-ide): Refusing to add skill resources: the agent has no YAML frontmatter. Nothing was written.\n");
    assert.equal(fs.existsSync(path.dirname(env.target)), false, extra.join(" "));
  }
  // With no skill bundled there is nothing to list, so the same adapter still exports.
  const plan = readPlan(env.run(["--platform", "kiro", "--agents", "alpha-agent", "--no-skills", "--plan-json"]));
  assert.deepEqual(plan.files.map((file) => file.transformation.id), ["vfa-export-marker/v1", "identity/v1"]);
});

test("provider, role, fallback and no-pair companion rules also cover --all and no-skills", (t) => {
  const env = setup(t);
  const all = readPlan(env.run(["--platform", "claude-code", "--all", "--plan-json"]));
  assert.deepEqual(all.selection.agents, ["alpha-agent", "gamma-agent", "beta-agent"]);
  assert.deepEqual(all.selection.skills, ["alpha", "gamma", "rival", "shared-ref"]);
  const role = readPlan(env.run(["--platform", "claude-code", "--role", "reviewers", "--plan-json"]));
  assert.deepEqual(role.selection.agents, ["alpha-agent", "beta-agent"]);
  assert.deepEqual(role.selection.skills, ["alpha", "gamma", "rival", "shared-ref"]);
  const beta = readPlan(env.run(["--platform", "claude-code", "--agents", "beta-agent", "--plan-json"]));
  assert.deepEqual(beta.selection.skills, []);
  const gamma = readPlan(env.run(["--platform", "claude-code", "--agents", "gamma-agent", "--plan-json"]));
  assert.deepEqual(gamma.selection.skills, ["gamma"]);
  const noSkills = readPlan(env.run(["--platform", "codex", "--all", "--no-skills", "--plan-json"]));
  assert.equal(noSkills.files.length, 3);
  assert.deepEqual(noSkills.selection.skills, []);
});

test("unknown/malformed/ambiguous selections and unavailable apply mode fail before stdout or writes", (t) => {
  const env = setup(t);
  for (const args of [
    ["--agents", "unknown"], ["--provider", "unknown"], ["--role", "unknown"],
    ["--agents", "alpha-agent,"], ["--agents", "alpha-agent,alpha-agent"],
    ["--agents", "alpha-agent", "--all"], ["--role", "reviewers", "--all"],
    ["--agents", "alpha-agent", "--provider", "aws"], [],
    ["--agents", "alpha-agent", "--dry-run"], ["--list"],
    ["--apply-plan", "anything.json"],
  ]) {
    const result = env.run(["--platform", "codex", "--plan-json", ...args]);
    assert.notEqual(result.status, 0, JSON.stringify(args));
    assert.equal(result.stdout, "", JSON.stringify(args));
    assert.ok(result.stderr.length > 0);
    assert.equal(fs.existsSync(path.dirname(env.target)), false);
  }
});

function mutateJson(file, mutate) {
  const data = JSON.parse(fs.readFileSync(file, "utf8"));
  mutate(data);
  fs.writeFileSync(file, JSON.stringify(data));
}

test("unsafe source metadata, traversal and duplicate destination definitions fail closed", (t) => {
  for (const mutate of [
    (e) => mutateJson(path.join(e.source, "agents/aws/alpha-agent/metadata.json"), (m) => { m.harness_variants.codex = "../outside.toml"; }),
    (e) => mutateJson(path.join(e.source, "agents/aws/alpha-agent/metadata.json"), (m) => { m.harness_variants.codex = "/tmp/outside.toml"; }),
    (e) => mutateJson(path.join(e.source, "agents/aws/alpha-agent/metadata.json"), (m) => { m.companion_skills = "alpha"; }),
    (e) => mutateJson(path.join(e.source, "agents/azure/beta-agent/metadata.json"), (m) => { m.id = "alpha-agent"; }),
    (e) => fs.writeFileSync(path.join(e.source, "skills/aws/alpha/metadata.json"), "{broken"),
    (e) => fs.cpSync(path.join(e.source, "skills/aws/alpha"), path.join(e.source, "skills/azure/alpha"), { recursive: true }),
    (e) => fs.rmSync(path.join(e.source, "agents/aws/alpha-agent/codex.toml")),
  ]) {
    const env = setup(t);
    mutate(env);
    const before = snapshot(env.root, true);
    const result = env.run(["--platform", "codex", "--agents", "alpha-agent", "--plan-json", "--force"]);
    assert.notEqual(result.status, 0, result.stdout);
    assert.equal(result.stdout, "");
    assert.ok(result.stderr.length > 0);
    assert.deepEqual(snapshot(env.root, true), before);
  }
  const env = setup(t);
  mutateJson(path.join(env.source, "catalog/install-roles.json"), (m) => { m.roles.reviewers.agents.push("missing-agent"); });
  assert.notEqual(env.run(["--platform", "codex", "--role", "reviewers", "--provider", "aws", "--plan-json"]).status, 0);
});

test("an adapter path that climbs with backslashes is refused on every platform, and a missing adapter is named", (t) => {
  const modes = [["--plan-json"], ["--dry-run"], []];
  for (const variant of ["x\\..\\codex.toml", "..\\codex.toml"]) {
    const env = setup(t);
    // On POSIX a backslash is part of a name: give that name a file, so only the traversal
    // check can refuse it.
    if (process.platform !== "win32") fs.copyFileSync(path.join(env.source, "agents/aws/alpha-agent/codex.toml"), path.join(env.source, variant));
    mutateJson(path.join(env.source, "agents/aws/alpha-agent/metadata.json"), (m) => { m.harness_variants.codex = variant; });
    for (const mode of modes) {
      const result = env.run(["--platform", "codex", "--agents", "alpha-agent", ...mode]);
      assert.equal(result.status, 1, `${variant} ${mode}: ${result.stdout}`);
      assert.equal(result.stdout, "");
      assert.equal(result.stderr, `Agent alpha-agent codex harness path '${variant}' is invalid: must be a relative path within ` +
        "the repository, no '..' traversal, no absolute paths.\n");
      assert.equal(fs.existsSync(path.dirname(env.target)), false);
    }
  }
  // D6: a missing harness source is refused as `Missing source file: <path>`, not a raw ENOENT.
  const env = setup(t);
  const missing = path.join(env.source, "agents/aws/alpha-agent/codex.toml");
  fs.rmSync(missing);
  for (const mode of modes) {
    const result = env.run(["--platform", "codex", "--agents", "alpha-agent", ...mode]);
    assert.equal(result.status, 1, `${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "");
    assert.equal(result.stderr, `Missing source file: ${missing}\n`, String(mode));
  }
  assert.equal(fs.existsSync(path.dirname(env.target)), false);
});

test("a link anywhere in the agents tree is refused in every mode, even under an agent that is not selected", async (t) => {
  // Without the Windows symlink privilege the link is a directory junction, which the
  // exporter refuses with the same message; the file-link variant is reported as skipped.
  if (!symlinkCapability) await t.test("file link linked.md", { skip: NO_SYMLINK }, () => {});
  const env = setup(t);
  const link = path.join(env.source, symlinkCapability ? "agents/azure/beta-agent/linked.md" : "agents/azure/beta-agent/linked");
  if (symlinkCapability) fs.symlinkSync(path.join(env.source, "agents/aws/alpha-agent/codex.toml"), link);
  else dirLink(path.join(env.source, "agents/aws/alpha-agent"), link);
  for (const args of [["--list"], ["--list-roles"], ["--platform", "codex", "--agents", "alpha-agent", "--dry-run"],
    ["--platform", "codex", "--agents", "alpha-agent"]]) {
    const result = env.run(args);
    assert.equal(result.status, 1, `${args}: ${result.stdout}`);
    assert.equal(result.stdout, "", String(args));
    assert.equal(result.stderr, `Refusing symbolic link in source tree: ${link}\n`, String(args));
    assert.equal(fs.existsSync(path.dirname(env.target)), false);
  }
});

// A link at or above the target root is resolved (see the resolved-root test below);
// every link below it, and every non-regular destination, is still refused.
// A case marked as a file link cannot be built without the Windows symlink privilege (a
// junction only names a directory), so there it is reported as skipped, not passed.
const fileLinkCase = (name, prepare) => Object.assign(prepare, { fileLink: name });
test("symlink ancestors/leaves below the target root and non-regular destinations are rejected without target effects", async (t) => {
  for (const prepare of [
    (e) => { fs.mkdirSync(path.join(e.target, ".codex"), { recursive: true }); dirLink(e.source, path.join(e.target, ".codex/agents")); },
    fileLinkCase("dangling destination leaf link", (e) => { fs.mkdirSync(path.join(e.target, ".codex/agents"), { recursive: true }); fs.symlinkSync(path.join(e.root, "missing"), path.join(e.target, ".codex/agents/alpha-agent.toml")); }),
    (e) => { fs.mkdirSync(path.join(e.target, ".codex/agents/alpha-agent.toml"), { recursive: true }); },
    (e) => { fs.mkdirSync(e.target, { recursive: true }); fs.writeFileSync(path.join(e.target, ".codex"), "not a directory"); },
    fileLinkCase("source codex.toml link", (e) => { const source = path.join(e.source, "agents/aws/alpha-agent/codex.toml"); fs.unlinkSync(source); fs.symlinkSync(path.join(e.source, "agents/aws/gamma-agent/codex.toml"), source); }),
    (e) => { const source = path.join(e.source, "skills/aws/alpha/references"); fs.rmSync(source, { recursive: true }); dirLink(e.root, source); },
    (e) => { const source = path.join(e.source, "agents/aws/alpha-agent"); fs.rmSync(source, { recursive: true }); dirLink(path.join(e.source, "agents/aws/gamma-agent"), source); },
  ]) {
    if (prepare.fileLink && !symlinkCapability) { await t.test(prepare.fileLink, { skip: NO_SYMLINK }, () => {}); continue; }
    const env = setup(t);
    prepare(env);
    const before = snapshot(env.root, true);
    for (const preview of [true, false]) {
      const result = env.run(["--platform", "codex", "--agents", "alpha-agent", "--force", ...(preview ? ["--plan-json"] : [])]);
      assert.notEqual(result.status, 0, result.stdout);
      assert.equal(result.stdout, "");
      assert.match(result.stderr, /symbolic link|is not a directory|non-regular/i);
      assert.deepEqual(snapshot(env.root, true), before);
    }
  }
});

test("PLAN_LIMIT rejects oversized artifacts before output; never emits truncated success", (t) => {
  const env = setup(t);
  const source = path.join(env.source, "agents/aws/alpha-agent/codex.toml");
  fs.truncateSync(source, 64 * 1024 * 1024 + 1);
  const result = env.run(["--platform", "codex", "--agents", "alpha-agent", "--plan-json"]);
  assert.notEqual(result.status, 0);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /PLAN_LIMIT/);
  assert.equal(fs.existsSync(path.dirname(env.target)), false);
});


test("existing hard-link destination aliases cannot mutate sources or collide with other artifacts", (t) => {
  for (const aliasSource of [true, false]) {
    const env = setup(t);
    const agentsDir = path.join(env.target, ".codex/agents");
    fs.mkdirSync(agentsDir, { recursive: true });
    const destination = path.join(agentsDir, "alpha-agent.toml");
    const source = path.join(env.source, "agents/aws/alpha-agent/codex.toml");
    if (aliasSource) fs.linkSync(source, destination);
    else {
      fs.writeFileSync(destination, "shared existing destination\n");
      fs.linkSync(destination, path.join(agentsDir, "gamma-agent.toml"));
    }
    const before = snapshot(env.root, true);
    const result = env.run(["--platform", "codex", "--agents", aliasSource ? "alpha-agent" : "alpha-agent,gamma-agent", "--force", "--plan-json"]);
    assert.notEqual(result.status, 0);
    assert.equal(result.stdout, "");
    assert.match(result.stderr, /collision.*aliased/i);
    assert.deepEqual(snapshot(env.root, true), before);
  }
});

test("serialized protocol overflow fails explicitly with empty stdout and no target directory", (t) => {
  const env = setup(t);
  const references = path.join(env.source, "skills/aws/alpha/references");
  for (let index = 0; index < 7000; index += 1) {
    fs.writeFileSync(path.join(references, `${String(index).padStart(4, "0")}-${"x".repeat(180)}.txt`), "x");
  }
  const result = env.run(["--platform", "codex", "--agents", "alpha-agent", "--plan-json"], { timeout: 60000 });
  assert.notEqual(result.status, 0);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /PLAN_LIMIT: export plan exceeds 8 MiB/);
  assert.equal(fs.existsSync(path.dirname(env.target)), false);
});

test("hard-linked metadata, catalogs, executable and outside-target sentinels are never writable effects", (t) => {
  for (const sourceName of ["metadata", "catalog", "executable", "outside"]) {
    const env = setup(t);
    const protectedFile = {
      metadata: path.join(env.source, "agents/aws/alpha-agent/metadata.json"),
      catalog: path.join(env.source, "catalog/agents.json"),
      executable: env.script,
      outside: path.join(env.root, "outside-target-sentinel"),
    }[sourceName];
    if (sourceName === "outside") fs.writeFileSync(protectedFile, "outside content must survive\r\n");
    const destination = path.join(env.target, ".codex/agents/alpha-agent.toml");
    fs.mkdirSync(path.dirname(destination), { recursive: true });
    fs.linkSync(protectedFile, destination);
    const before = snapshot(env.root, true);
    for (const preview of [true, false]) {
      const result = env.run(["--platform", "codex", "--agents", "alpha-agent", "--force", ...(preview ? ["--plan-json"] : [])]);
      assert.notEqual(result.status, 0, `${sourceName}: unexpected success`);
      assert.equal(result.stdout, "");
      assert.match(result.stderr, /collision.*aliased/i);
      assert.deepEqual(snapshot(env.root, true), before);
    }
  }
});

test("JSON plan and help cannot report a successful human-only response", (t) => {
  const env = setup(t);
  const result = env.run(["--plan-json", "--help"]);
  assert.notEqual(result.status, 0);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /plan-json.*help/);
  assert.equal(fs.existsSync(path.dirname(env.target)), false);
  const help = env.run(["--help"]);
  assert.equal(help.status, 0);
  assert.match(help.stdout, /Usage:/);
});

// ── Legacy-mode parity with develop (design D6, R8.2, R15.4) ─────────────────
// develop's direct-write exporter is the oracle for these: each expectation below was
// compared byte for byte with develop's output on this fixture package.

// Node arguments that run a child exporter under another umask without a shell: a module
// given as a data: URL and preloaded with --import sets it before the exporter's first line
// runs, and nothing is written to disk.
function umaskPreload(mask) {
  assert.match(mask, /^[0-7]{3}$/, "an octal umask");
  return ["--import", `data:text/javascript,process.umask(0o${mask})`];
}
function exportTo(env, args, repo, { mask = null, ...options } = {}) {
  const preload = mask === null ? [] : umaskPreload(mask);
  const result = spawnSync(process.execPath, [...preload, env.script, ...args, "--repo", repo], {
    cwd: env.root, encoding: "utf8", timeout: 30000, maxBuffer: 10 * 1024 * 1024, ...options,
  });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr);
  return result;
}
function fileModes(root) {
  return Object.fromEntries(Object.entries(snapshot(root)).map(([relative, value]) => [relative, value.mode]));
}

test("a --repo reached through a symbolic link is resolved, not refused, and every output names the resolved root", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const contract = contracts.find((item) => item.name === "codex");
  // macOS reaches /tmp and /var/folders through links into /private: the root itself, or
  // an ancestor of a root that does not exist yet, is a link to a separate real directory.
  for (const layout of ["root link", "ancestor link"]) {
    const env = setup(t);
    const real = path.join(env.root, "real 東京");
    const link = path.join(env.root, "link Ω");
    fs.mkdirSync(real);
    fs.symlinkSync(real, link, "dir");
    const repo = layout === "root link" ? link : path.join(link, "not yet created");
    const resolved = layout === "root link" ? real : path.join(real, "not yet created");
    const plan = readPlan(exportTo(env, [...contract.args, "--plan-json"], repo));
    assert.equal(plan.destination.root, resolved, layout);
    assert.equal(plan.destination.requested, repo, layout);
    assert.equal(plan.destination.exists, layout === "root link");
    for (const file of plan.files) assert.ok(file.destination.path.startsWith(resolved + path.sep), file.destination.path);
    assert.equal(plan.files.find((file) => file.kind === "agent").transformation.options.targetRoot, resolved);
    const preview = exportTo(env, [...contract.args, "--dry-run"], repo);
    assert.equal(preview.status, 0, preview.stderr);
    assert.equal(fs.existsSync(path.join(real, ".codex")) || fs.existsSync(path.join(real, "not yet created")), false, "a preview writes nothing");
    const result = exportTo(env, contract.args, repo);
    assert.equal(result.status, 0, `${layout}: ${result.stderr}`);
    assert.equal(result.stdout, expectedStdout(contract.stdout));
    assert.equal(result.stderr, contract.stderr);
    // The [[skills.config]] path names the resolved root, like every other output.
    assert.deepEqual(snapshot(resolved), expectedFiles(contract, resolved), layout);
    assert.ok(fs.lstatSync(link).isSymbolicLink(), "the link itself is left alone");
  }
});

test("a dangling symbolic link at or above the target root is refused with one line and no writes", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  for (const layout of ["root", "ancestor"]) {
    const env = setup(t);
    const missing = path.join(env.root, "missing target");
    const link = path.join(env.root, "dangling Ω");
    fs.symlinkSync(missing, link, "dir");
    const repo = layout === "root" ? link : path.join(link, "child");
    const before = snapshot(env.root, true);
    for (const mode of [["--plan-json"], ["--dry-run"], []]) {
      const result = exportTo(env, ["--platform", "claude-code", "--agents", "alpha-agent", ...mode], repo);
      assert.equal(result.status, 1, `${layout} ${mode}: ${result.stdout}`);
      assert.equal(result.stdout, "");
      assert.equal(result.stderr, `Refusing to use destination root: '${link}' is a dangling symbolic link (its target does not exist). Remove or fix the symlink and retry.\n`);
      assert.deepEqual(snapshot(env.root, true), before, `${layout} ${mode}`);
      assert.equal(fs.existsSync(missing), false, "the link target is never created");
    }
  }
});

test("a --repo below a regular file is refused at that file in one line, with no writes", (t) => {
  const env = setup(t);
  const file = path.join(env.root, "a file Ω");
  fs.writeFileSync(file, "not a directory\n");
  const before = snapshot(env.root, true);
  for (const repo of [path.join(file, "child"), path.join(file, "child", "grandchild")]) {
    for (const mode of [["--plan-json"], ["--dry-run"], []]) {
      const result = exportTo(env, ["--platform", "claude-code", "--agents", "alpha-agent", ...mode], repo);
      const label = `--repo ${path.relative(env.root, repo)} ${mode}`;
      assert.equal(result.status, 1, `${label}: ${result.stdout}`);
      assert.equal(result.stdout, "", label);
      assert.equal(result.stderr, `Refusing to use destination root: non-directory path ${file}\n`, label);
      assert.deepEqual(snapshot(env.root, true), before, label);
    }
  }
});

test("a --repo link whose target climbs with '..' out of another link is resolved where the kernel leads", (t) => {
  // Windows applies a relative link target's '..' to the text ("Creating Symbolic Links",
  // Microsoft Learn), so there the kernel and the text lead to the same directory and this
  // layout cannot tell them apart.
  if (process.platform === "win32") return t.skip("Windows resolves '..' in a relative link target textually, so the kernel and the decoy name one directory");
  const contract = contracts.find((item) => item.name === "codex");
  const env = setup(t);
  // base/link -> "a/../target" and base/a -> "../elsewhere/deep/dir". The kernel follows a
  // first, so ".." climbs from elsewhere/deep/dir and the root is elsewhere/deep/target.
  // Applying ".." to the text would name base/target instead: an empty decoy here.
  const base = path.join(env.root, "base Ω");
  const resolved = path.join(env.root, "elsewhere", "deep", "target 東京");
  fs.mkdirSync(path.join(env.root, "elsewhere", "deep", "dir"), { recursive: true });
  fs.mkdirSync(resolved);
  fs.mkdirSync(path.join(base, "target 東京"), { recursive: true });
  fs.symlinkSync(path.join("..", "elsewhere", "deep", "dir"), path.join(base, "a"), "dir");
  // The target is spelled as text: path.join would fold "a/.." away before the link exists.
  fs.symlinkSync("a/../target 東京", path.join(base, "link"), "dir");
  const repo = path.join(base, "link");
  const plan = readPlan(exportTo(env, [...contract.args, "--plan-json"], repo));
  assert.equal(plan.destination.root, resolved);
  for (const file of plan.files) assert.ok(file.destination.path.startsWith(resolved + path.sep), file.destination.path);
  const result = exportTo(env, contract.args, repo);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, expectedStdout(contract.stdout));
  assert.equal(result.stderr, contract.stderr);
  assert.deepEqual(snapshot(resolved), expectedFiles(contract, resolved));
  assert.deepEqual(fs.readdirSync(path.join(base, "target 東京")), [], "nothing is written at the textual spelling");
});

test("a link loop, or a link through a file, at or above the target root is refused in one line wherever it stands, with no writes", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const loop = path.join(env.root, "loop Ω");
  const back = path.join(env.root, "loop back");
  fs.symlinkSync(back, loop, "dir");
  fs.symlinkSync(loop, back, "dir");
  const through = path.join(env.root, "through Ω");
  fs.writeFileSync(path.join(env.root, "file Ω"), "not a directory\n");
  fs.symlinkSync(path.join(env.root, "file Ω", "sub"), through, "dir");
  const before = snapshot(env.root, true);
  // The link is the root itself, or an ancestor of a root that does not exist yet.
  // Windows reports a path through a file as not found (ERROR_PATH_NOT_FOUND, which libuv
  // maps to ENOENT; its Windows error table has no ENOTDIR), so there the exporter names
  // the link as dangling.
  const throughDetail = process.platform === "win32"
    ? "is a dangling symbolic link (its target does not exist)"
    : "is a symbolic link through a non-directory";
  for (const [link, detail] of [[loop, "is a symbolic link loop"], [through, throughDetail]]) {
    for (const repo of [link, path.join(link, "child"), path.join(link, "child", "grandchild")]) {
      for (const mode of [["--plan-json"], ["--dry-run"], []]) {
        const result = exportTo(env, ["--platform", "claude-code", "--agents", "alpha-agent", ...mode], repo);
        const label = `--repo ${path.relative(env.root, repo)} ${mode}`;
        assert.equal(result.status, 1, `${label}: ${result.stdout}`);
        assert.equal(result.stdout, "", label);
        assert.equal(result.stderr, `Refusing to use destination root: '${link}' ${detail}. Remove or fix the symlink and retry.\n`, label);
        assert.deepEqual(snapshot(env.root, true), before, label);
      }
    }
  }
});

test("a --repo whose resolved path is longer than the system allows is refused in one line, with no writes", (t) => {
  if (process.platform !== "linux") return t.skip("the layout is sized for Linux's 4096-byte PATH_MAX");
  const env = setup(t);
  // Each link is short and the kernel follows them one at a time, but the directory they
  // reach has a full path of more than 5,600 bytes, so realpath fails with ENAMETOOLONG.
  const segment = (index) => String(index).padStart(3, "0") + "x".repeat(197);
  const first = Array.from({ length: 14 }, (_, index) => segment(index));
  const second = Array.from({ length: 14 }, (_, index) => segment(index + 14));
  const link = path.join(env.root, "l1");
  fs.mkdirSync(path.join(env.root, "real", ...first), { recursive: true });
  fs.symlinkSync(path.join(env.root, "real", ...first), link, "dir");
  fs.mkdirSync(path.join(link, ...second), { recursive: true });
  fs.symlinkSync(second.join("/"), path.join(link, "l2"), "dir");
  const repo = path.join(link, "l2");
  try {
    assert.equal(fs.statSync(repo).isDirectory(), true, "precondition: the kernel reaches the directory");
    const refusal = `Refusing to use destination root: '${repo}' leads to a directory whose full path is longer than ` +
      "this system allows. Use a shorter path and retry.\n";
    for (const mode of [["--plan-json"], ["--dry-run"], []]) {
      const result = exportTo(env, ["--platform", "claude-code", "--agents", "alpha-agent", ...mode], repo);
      assert.equal(result.status, 1, `${mode}: ${result.stdout}`);
      assert.equal(result.stdout, "", String(mode));
      assert.equal(result.stderr, refusal, String(mode));
      assert.deepEqual(fs.readdirSync(repo), [], `${mode}: nothing written`);
    }
  } finally {
    // A path below the long directory is too long from the temporary root, so remove that
    // tree through the link before the root is removed.
    fs.rmSync(path.join(link, second[0]), { recursive: true, force: true });
  }
});

test("a link put above the resolved root after it was resolved is refused, not followed", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const parent = path.join(env.root, "parent Ω");
  const repo = path.join(parent, "root 東京");
  const moved = `${parent} moved`;
  const elsewhere = path.join(env.root, "elsewhere");
  fs.mkdirSync(repo, { recursive: true });
  fs.mkdirSync(path.join(elsewhere, "root 東京"), { recursive: true });
  // The root is resolved once and then vetted by checkPath, which refuses any link in it.
  // Replay the window between the two: right after the root's identity lstat (the first
  // bigint lstat of the resolved root), move its parent aside and put a link to another
  // directory in its place, where following it would write into `elsewhere`.
  const hook = path.join(env.root, "swap-hook.mjs");
  const swaps = path.join(env.root, "swaps.log");
  fs.writeFileSync(hook, `import fs from "node:fs";
const real = fs.lstatSync;
let swapped = false;
fs.lstatSync = function (file, ...rest) {
  const stat = real.call(this, file, ...rest);
  if (!swapped && file === ${JSON.stringify(repo)} && rest[0]?.bigint) {
    swapped = true;
    fs.renameSync(${JSON.stringify(parent)}, ${JSON.stringify(moved)});
    fs.symlinkSync(${JSON.stringify(elsewhere)}, ${JSON.stringify(parent)});
    fs.appendFileSync(${JSON.stringify(swaps)}, "swapped\\n");
  }
  return stat;
};
`);
  const args = ["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"];
  const planFile = path.join(env.root, "approved.json");
  const approved = exportTo(env, [...args, "--plan-json"], repo);
  assert.equal(approved.status, 0, approved.stderr);
  fs.writeFileSync(planFile, approved.stdout);
  const refusal = `Refusing to use destination root: symbolic link ancestor ${parent}\n`;
  for (const [mode, expected] of [[["--plan-json"], refusal], [["--dry-run"], refusal], [[], refusal],
    [["--apply-plan", planFile], "[vfa] PLAN_INVALID: Cannot validate the approved export plan.\n"]]) {
    if (fs.existsSync(moved)) {
      fs.unlinkSync(parent);
      fs.renameSync(moved, parent);
    }
    fs.rmSync(swaps, { force: true });
    const command = mode[0] === "--apply-plan" ? mode : [...args, ...mode, "--repo", repo];
    const result = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, env.script, ...command], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assert.ifError(result.error);
    assert.equal(fs.readFileSync(swaps, "utf8"), "swapped\n", `${mode}: precondition: the swap happened`);
    assert.notEqual(result.status, 0, `${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "", `${mode}`);
    assert.equal(result.stderr, expected, `${mode}`);
    assert.deepEqual(fs.readdirSync(path.join(moved, "root 東京")), [], `${mode}: nothing written in the root`);
    assert.deepEqual(fs.readdirSync(path.join(elsewhere, "root 東京")), [], `${mode}: nothing written through the link`);
  }
});

test("a link whose target's name is not valid UTF-8 is refused instead of being resolved to another spelling", (t) => {
  if (process.platform !== "linux") return t.skip("only Linux filesystems here hold a name that is not valid UTF-8");
  const env = setup(t);
  // "caf" and the Latin-1 byte 0xe9: develop wrote through the link, where the kernel
  // follows its bytes. fs.realpathSync reads the target as UTF-8 text and gets "caf�",
  // which names nothing, or a sibling directory of that spelling.
  const name = Buffer.from([0x63, 0x61, 0x66, 0xe9]);
  const real = Buffer.concat([Buffer.from(env.root + path.sep), name]);
  try { fs.mkdirSync(real); } catch (error) {
    if (error.code === "EILSEQ" || error.code === "EINVAL") return t.skip("this filesystem refuses a name that is not valid UTF-8");
    throw error;
  }
  const link = path.join(env.root, "lnk");
  fs.symlinkSync(name, link, "dir");
  const sibling = path.join(env.root, "caf�");
  const refusal = `Refusing to use destination root: '${link}' leads to a directory whose path cannot be spelled as UTF-8 text, ` +
    "or it changed while it was resolved. Rename that directory or retry.\n";
  const args = ["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"];
  for (const withSibling of [false, true]) {
    if (withSibling) fs.mkdirSync(sibling);
    for (const repo of [link, path.join(link, "child")]) {
      for (const mode of [["--plan-json"], ["--dry-run"], []]) {
        const result = exportTo(env, [...args, ...mode], repo);
        const label = `${withSibling ? "with" : "without"} the U+FFFD sibling, --repo ${path.basename(repo)} ${mode}`;
        assert.equal(result.status, 1, `${label}: ${result.stdout}`);
        assert.equal(result.stdout, "", label);
        assert.equal(result.stderr, refusal, label);
        assert.deepEqual(fs.readdirSync(real), [], `${label}: nothing written through the link`);
        if (withSibling) assert.deepEqual(fs.readdirSync(sibling), [], `${label}: nothing written in the other spelling`);
      }
    }
  }
});

test("run from a directory whose name is not valid UTF-8, the exporter lists and refuses that directory as the default root in one line", (t) => {
  if (process.platform !== "linux") return t.skip("only Linux filesystems here hold a name that is not valid UTF-8");
  const env = setup(t);
  // "caf" and 0xe9, and a link at its U+FFFD spelling that leads back to it. The working
  // directory reads back as that spelling: fs.realpathSync follows the link to the same
  // text forever, so a run that resolved it that way printed nothing and never exited.
  // Develop used the working directory as reported and listed the catalog.
  const name = Buffer.from([0x63, 0x61, 0x66, 0xe9]);
  const real = Buffer.concat([Buffer.from(env.root + path.sep), name]);
  try { fs.mkdirSync(real); } catch (error) {
    if (error.code === "EILSEQ" || error.code === "EINVAL") return t.skip("this filesystem refuses a name that is not valid UTF-8");
    throw error;
  }
  const lossy = path.join(env.root, "caf�");
  fs.symlinkSync(name, lossy, "dir");
  // Starting the exporter in the link puts its working directory in the real directory.
  const run = (args, cwd = lossy) => {
    const result = spawnSync(process.execPath, [env.script, ...args], { cwd, encoding: "utf8", timeout: 30000 });
    // A timeout sets both error and signal: test the signal first, so a hang names its run.
    assert.equal(result.signal, null, `${args.join(" ")}: did not exit`);
    assert.ifError(result.error);
    return result;
  };
  const listed = run(["--list"]);
  assert.equal(listed.status, 0, listed.stderr);
  assert.equal(listed.stderr, "");
  assert.equal(listed.stdout, run(["--list"], env.root).stdout, "the same list as from an ordinary directory");
  const refusal = `Refusing to use destination root: '${lossy}' leads to a directory whose path cannot be spelled as UTF-8 text, ` +
    "or it changed while it was resolved. Rename that directory or retry.\n";
  for (const mode of [["--plan-json"], ["--dry-run"], []]) {
    const result = run(["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills", ...mode]);
    assert.equal(result.status, 1, `${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "", `${mode}`);
    assert.equal(result.stderr, refusal, `${mode}`);
    assert.deepEqual(fs.readdirSync(real), [], `${mode}: nothing written`);
  }
});

test("a working directory or --repo whose name is not valid UTF-8 is refused instead of naming another directory", (t) => {
  if (process.platform !== "linux") return t.skip("only Linux filesystems here hold a name that is not valid UTF-8");
  const env = setup(t);
  // "caf" and 0xe9 reads back as "caf�" (U+FFFD): a spelling that names nothing, or another
  // directory. Develop created that spelling beside the directory the user was in or named.
  const name = Buffer.from([0x63, 0x61, 0x66, 0xe9]);
  const real = Buffer.concat([Buffer.from(env.root + path.sep), name]);
  try { fs.mkdirSync(real); } catch (error) {
    if (error.code === "EILSEQ" || error.code === "EINVAL") return t.skip("this filesystem refuses a name that is not valid UTF-8");
    throw error;
  }
  const lossy = path.join(env.root, "caf\uFFFD");
  // Start the exporter inside the directory by its bytes: no link names it.
  const runInside = (args) => {
    const result = spawnSync("/bin/sh", ["-c", 'cd "$(printf "%s/caf\\351" "$1")" && shift && exec "$@"', "sh",
      env.root, process.execPath, env.script, ...args], { encoding: "utf8", timeout: 30000 });
    assert.ifError(result.error);
    assert.equal(result.signal, null, result.stderr);
    return result;
  };
  const cwdRefusal = `Refusing to use destination root: '${lossy}' leads to a directory whose path cannot be spelled as UTF-8 text, ` +
    "or it changed while it was resolved. Rename that directory or retry.\n";
  const listed = runInside(["--list"]);
  assert.equal(listed.status, 0, listed.stderr);
  assert.equal(listed.stderr, "");
  const args = ["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"];
  for (const withOther of [false, true]) {
    if (withOther) fs.mkdirSync(lossy);
    for (const repo of [[], ["--repo", "sub"]]) {
      for (const mode of [["--plan-json"], ["--dry-run"], []]) {
        const label = `${withOther ? "with" : "without"} a directory at the U+FFFD spelling, ${repo.join(" ") || "default root"} ${mode}`;
        const result = runInside([...args, ...mode, ...repo]);
        assert.equal(result.status, 1, `${label}: ${result.stdout}`);
        assert.equal(result.stdout, "", label);
        assert.equal(result.stderr, cwdRefusal, label);
        assert.deepEqual(fs.readdirSync(real), [], `${label}: nothing written in the working directory`);
        if (withOther) assert.deepEqual(fs.readdirSync(lossy), [], `${label}: nothing written in the other directory`);
        else assert.equal(fs.existsSync(lossy), false, `${label}: no directory of that spelling created`);
      }
    }
  }
  fs.rmdirSync(lossy);
  // A --repo whose name is not valid UTF-8 arrives with the same spelling.
  const missingRefusal = `Refusing to use destination root: '${lossy}' does not exist and holds U+FFFD, ` +
    "which stands for a name that is not valid UTF-8. Rename that directory or retry.\n";
  for (const mode of [["--plan-json"], ["--dry-run"], []]) {
    const result = exportTo(env, [...args, ...mode], lossy);
    assert.equal(result.status, 1, `--repo ${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "", `--repo ${mode}`);
    assert.equal(result.stderr, missingRefusal, `--repo ${mode}`);
    assert.equal(fs.existsSync(lossy), false, `--repo ${mode}: no directory of that spelling created`);
    assert.deepEqual(fs.readdirSync(real), [], `--repo ${mode}: nothing written`);
  }
  // From inside, an absolute --repo elsewhere still plans, and is warned about as develop
  // warned: the working directory is compared as reported.
  const elsewhere = path.join(env.root, "elsewhere");
  const planned = runInside([...args, "--dry-run", "--repo", elsewhere]);
  assert.equal(planned.status, 0, planned.stderr);
  assert.match(planned.stderr, /is outside the current working directory/);
  // Even where that spelling is a link to the --repo's directory: following it would hide
  // the warning for a root outside the directory the user is in.
  fs.mkdirSync(elsewhere);
  fs.symlinkSync(elsewhere, lossy);
  const linked = runInside([...args, "--dry-run", "--repo", path.join(elsewhere, "sub")]);
  assert.equal(linked.status, 0, linked.stderr);
  assert.match(linked.stderr, /is outside the current working directory/);
  fs.unlinkSync(lossy);
  // A relative --apply-plan path is spelled through the working directory too, so the plan
  // that spelling names (here another directory's, for another target) is not applied.
  fs.mkdirSync(lossy);
  const other = path.join(env.root, "other");
  const plan = exportTo(env, [...args, "--plan-json"], other);
  assert.equal(plan.status, 0, plan.stderr);
  fs.writeFileSync(path.join(lossy, "plan.json"), plan.stdout);
  const applied = runInside(["--apply-plan", "plan.json"]);
  assert.equal(applied.status, 1, applied.stdout);
  assert.equal(applied.stdout, "");
  assert.equal(applied.stderr, `[vfa] PLAN_INVALID: Refusing to read approved plan: '${lossy}' leads to a directory whose path ` +
    "cannot be spelled as UTF-8 text, or it changed while it was resolved. Give the plan's absolute path or rename that directory.\n");
  assert.equal(fs.existsSync(other), false, "nothing written where the other plan points");
  assert.deepEqual(fs.readdirSync(real), [], "nothing written in the working directory");
});

// Drive-relative ('C:foo'), UNC, verbatim (\\?\) and device (\\.\) spellings. path.resolve
// leaves 'C:foo' relative when the drive has no current directory in the process: no '=C:'
// variable (only cmd.exe sets one) and a working directory on a share. Windows then reads it
// from the drive's root, so develop planned and wrote there.
const WINDOWS_SPELLINGS = "drive-relative, UNC, verbatim and device paths are Windows spellings";
function windowsSpellings(t) {
  const env = setup(t);
  const drive = path.parse(env.root).root.slice(0, 2);
  const unc = (absolute) => `\\\\localhost\\${drive[0]}$${absolute.slice(2)}`;
  let reachable = false;
  try { reachable = fs.statSync(unc(env.root), { bigint: true }).ino === fs.statSync(env.root, { bigint: true }).ino; } catch { /* not reachable */ }
  const environment = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("=")));
  const run = (args, cwd) => {
    const result = spawnSync(process.execPath, [env.script, ...args], { cwd, env: environment, encoding: "utf8", timeout: 30000, maxBuffer: 10 * 1024 * 1024 });
    assert.equal(result.signal, null, `${args.join(" ")}: did not exit`);
    assert.ifError(result.error);
    return result;
  };
  return { env, drive, unc, reachable, run, args: ["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"] };
}
const driveRelativeRefusal = (value, drive) => `'${value}' is relative to drive ${drive}, which has no current directory in this process. Give its full path and retry.`;
const verbatimRefusal = (value) => `'${value}' is a verbatim (\\\\?\\) or device (\\\\.\\) path, which is not supported. Use its drive-letter or UNC form and retry.`;

test("a drive-relative --repo or --apply-plan whose drive has no current directory is refused before planning", (t) => {
  if (process.platform !== "win32") return t.skip(WINDOWS_SPELLINGS);
  const { env, drive, unc, reachable, run, args } = windowsSpellings(t);
  if (!reachable) return t.skip(`${unc(env.root)} is not reachable without elevation`);
  // 'C:' and this test's path without its leading backslash: read from C:\, a target in here.
  const target = path.join(env.root, "drive relative");
  const value = drive + target.slice(3);
  for (const mode of [["--dry-run"], ["--plan-json"], []]) {
    const result = run([...args, ...mode, "--repo", value], unc(env.root));
    assert.equal(result.status, 1, `${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "", `${mode}`);
    assert.equal(result.stderr, `Refusing to use destination root: ${driveRelativeRefusal(value, drive)}\n`, `${mode}`);
    assert.equal(fs.existsSync(target), false, `${mode}: nothing written at ${target}`);
  }
  const planned = path.join(env.root, "planned");
  const plan = exportTo(env, [...args, "--plan-json"], planned);
  assert.equal(plan.status, 0, plan.stderr);
  const planFile = path.join(env.root, "plan.json");
  fs.writeFileSync(planFile, plan.stdout);
  const planValue = drive + planFile.slice(3);
  const applied = run(["--apply-plan", planValue], unc(env.root));
  assert.equal(applied.status, 1, applied.stdout);
  assert.equal(applied.stdout, "");
  assert.equal(applied.stderr, `[vfa] PLAN_INVALID: Refusing to read approved plan: ${driveRelativeRefusal(planValue, drive)}\n`);
  assert.equal(fs.existsSync(planned), false, "nothing written where the plan points");
});

test("a verbatim or device spelling of the destination root or the plan is refused as unsupported", (t) => {
  if (process.platform !== "win32") return t.skip(WINDOWS_SPELLINGS);
  const { env, run, args } = windowsSpellings(t);
  // fs.realpathSync fails on these spellings (EISDIR), which develop reported as a path that
  // cannot be spelled as UTF-8 text.
  const target = path.join(env.root, "verbatim");
  for (const prefix of ["\\\\?\\", "\\\\.\\"]) {
    const result = run([...args, "--dry-run", "--repo", prefix + target], env.root);
    assert.equal(result.status, 1, `${prefix}: ${result.stdout}`);
    assert.equal(result.stdout, "", prefix);
    assert.equal(result.stderr, `Refusing to use destination root: ${verbatimRefusal(prefix + target)}\n`, prefix);
  }
  const fromCwd = run([...args, "--dry-run"], `\\\\?\\${env.root}`);
  assert.equal(fromCwd.status, 1, fromCwd.stdout);
  assert.equal(fromCwd.stdout, "");
  assert.equal(fromCwd.stderr, `Refusing to use destination root: ${verbatimRefusal(`\\\\?\\${env.root}`)}\n`);
  const plan = exportTo(env, [...args, "--plan-json"], target);
  assert.equal(plan.status, 0, plan.stderr);
  const planFile = path.join(env.root, "plan.json");
  fs.writeFileSync(planFile, plan.stdout);
  const applied = run(["--apply-plan", `\\\\?\\${planFile}`], env.root);
  assert.equal(applied.status, 1, applied.stdout);
  assert.equal(applied.stdout, "");
  assert.equal(applied.stderr, `[vfa] PLAN_INVALID: Refusing to read approved plan: ${verbatimRefusal(`\\\\?\\${planFile}`)}\n`);
  assert.equal(fs.existsSync(target), false, "nothing written");
});

test("a drive-relative --repo from a working directory on its drive, and a UNC --repo, still export", async (t) => {
  if (process.platform !== "win32") return t.skip(WINDOWS_SPELLINGS);
  const { env, drive, unc, reachable, run, args } = windowsSpellings(t);
  const exportsTo = (value, cwd, root) => {
    const plan = readPlan(run([...args, "--plan-json", "--repo", value], cwd));
    assert.equal(plan.confirmable, true, value);
    assert.equal(plan.destination.root, root, value);
    const previewed = run([...args, "--dry-run", "--repo", value], cwd);
    assert.equal(previewed.status, 0, previewed.stderr);
    const written = run([...args, "--repo", value], cwd);
    assert.equal(written.status, 0, written.stderr);
    for (const file of plan.files) assert.equal(fs.existsSync(file.destination.path), true, file.destination.path);
  };
  exportsTo(`${drive}foo`, env.root, path.join(env.root, "foo"));
  await t.test("a UNC --repo", { skip: reachable ? false : `${unc(env.root)} is not reachable without elevation` }, () => {
    const target = unc(path.join(env.root, "unc target"));
    exportsTo(target, env.root, target);
  });
});

test("below a directory the runner cannot search, the exporter fails with the raw permission error", (t) => {
  if (process.platform !== "linux") return t.skip("the layout needs POSIX permissions and setpriv as root");
  // Root searches any directory unless setpriv drops that override.
  const restricted = process.getuid() === 0 ? ["setpriv", "--bounding-set=-dac_override,-dac_read_search", "--"] : [];
  if (restricted.length > 0 && spawnSync(restricted[0], [...restricted.slice(1), "true"]).status !== 0) {
    return t.skip("setpriv cannot drop root's permission override here");
  }
  const env = setup(t);
  const locked = path.join(env.root, "locked");
  const inner = path.join(locked, "inner");
  fs.mkdirSync(inner, { recursive: true });
  // Enter the working directory first, then take search permission off its parent.
  const runInside = (args) => {
    const result = spawnSync("/bin/sh", ["-c", 'cd "$1" && chmod 0 "$2" && shift 2 && exec "$@"', "sh", inner, locked,
      ...restricted, process.execPath, env.script, ...args], { encoding: "utf8", timeout: 30000 });
    fs.chmodSync(locked, 0o755);
    assert.ifError(result.error);
    assert.equal(result.signal, null, result.stderr);
    return result;
  };
  const listed = runInside(["--list"]);
  assert.equal(listed.status, 0, listed.stderr);
  for (const mode of [["--dry-run"], []]) {
    const result = runInside(["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills", ...mode]);
    assert.equal(result.status, 1, `${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "", `${mode}`);
    assert.equal(result.stderr, `EACCES: permission denied, lstat '${inner}'\n`, `${mode}`);
    assert.deepEqual(fs.readdirSync(inner), [], `${mode}: nothing written`);
  }
});

test("stderr shows control and bidirectional characters in a resolved path or an argument as \\u escapes", (t) => {
  // Windows file names cannot hold characters 1 through 31 ("Naming Files, Paths, and
  // Namespaces", Microsoft Learn): mkdir of this layout's directory fails with EINVAL.
  if (process.platform === "win32") return t.skip("Windows file names cannot hold the C0 control characters this layout's directory name carries");
  const env = setup(t);
  // A directory the user reaches through a link they did not name: its name carries an OSC
  // title, BEL, a screen clear and a C1 CSI, then every other C0 and C1 control character
  // but NUL, tab and newline, and every bidirectional formatting character. A tab is shown
  // as it is, like the newlines between message lines.
  const controls = [];
  for (let code = 0x01; code <= 0x9f; code += 1) {
    if (code !== 0x09 && code !== 0x0a && (code < 0x20 || code >= 0x7f)) controls.push(String.fromCharCode(code));
  }
  const bidi = ["\u061c", "\u200e", "\u200f", "\u202a", "\u202b", "\u202c", "\u202d", "\u202e", "\u2066", "\u2067", "\u2068", "\u2069"];
  const hidden = new Set([...controls, ...bidi]);
  const show = (text) => [...text].map((character) =>
    hidden.has(character) ? `\\u${character.charCodeAt(0).toString(16).padStart(4, "0")}` : character).join("");
  const unsafe = new RegExp(`[${[...hidden].map((character) => `\\u${character.charCodeAt(0).toString(16).padStart(4, "0")}`).join("")}]`);
  const payload = `\u001b]0;PWNED\u0007\u001b[2J\u009b31m${controls.join("")}${bidi.join("")}`;
  const name = `evil${payload}\tend`;
  const shown = show(name);
  const outside = path.join(env.root, "outside");
  const cwd = path.join(env.root, "cwd");
  fs.mkdirSync(outside);
  fs.mkdirSync(cwd);
  fs.mkdirSync(path.join(env.root, name));
  fs.symlinkSync(outside, path.join(env.root, name, ".codex"), "dir");
  fs.symlinkSync(path.join(env.root, name), path.join(cwd, "benign"), "dir");
  const root = path.join(env.root, shown);
  const expected = `[vfa] Warning: --repo '${root}' is outside the current working directory.\n` +
    "[vfa] Verify this is the intended target before continuing.\n" +
    `Refusing to write file destination: symbolic link ancestor '${path.join(root, ".codex")}' would redirect writes outside '${root}'. ` +
    "Remove the symlink and retry.\n";
  for (const mode of [[], ["--dry-run"], ["--plan-json"]]) {
    const result = exportTo(env, ["--platform", "codex", "--agents", "alpha-agent", "--force", ...mode], "benign", { cwd });
    assert.equal(result.status, 1, `${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "", String(mode));
    assert.equal(result.stderr, expected, String(mode));
    assert.doesNotMatch(result.stderr, unsafe, String(mode));
    assert.deepEqual(fs.readdirSync(outside), [], `${mode}: nothing written outside`);
  }
  // The conflict lines --plan-json writes name the destination's full path.
  const existing = path.join(env.root, name, ".claude", "agents", "alpha-agent.md");
  fs.mkdirSync(path.dirname(existing), { recursive: true });
  fs.writeFileSync(existing, "existing\n");
  const conflict = exportTo(env, ["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills", "--plan-json"], "benign", { cwd });
  assert.equal(conflict.status, 1, conflict.stderr);
  assert.equal(conflict.stderr, `[vfa] Warning: --repo '${root}' is outside the current working directory.\n` +
    "[vfa] Verify this is the intended target before continuing.\n" +
    `Refusing to overwrite existing file without --force: ${path.join(root, ".claude", "agents", "alpha-agent.md")}\n`);
  assert.equal(fs.readFileSync(existing, "utf8"), "existing\n", "the existing file is untouched");
  // An argument the parser rejects, and a platform name, are shown the same way.
  const unknown = exportTo(env, ["--platform", "claude-code", `--x${payload}`], "benign", { cwd });
  assert.equal(unknown.status, 1, unknown.stdout);
  assert.ok(unknown.stderr.startsWith(`Unknown option '--x${show(payload)}'\n`), unknown.stderr);
  assert.doesNotMatch(unknown.stderr, unsafe);
  const platform = exportTo(env, ["--platform", `x${payload}`, "--agents", "alpha-agent"], "benign", { cwd });
  assert.equal(platform.status, 1, platform.stdout);
  assert.ok(platform.stderr.includes(`\nUnsupported platform: x${show(payload)}\n`), platform.stderr);
  assert.doesNotMatch(platform.stderr, unsafe);
});

test("the outside-the-working-directory warning tests and names the resolved root", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const args = ["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"];
  const warning = (root) => `[vfa] Warning: --repo '${root}' is outside the current working directory.\n` +
    "[vfa] Verify this is the intended target before continuing.\n";
  // A link inside the working directory that leads outside it: develop tested --repo as
  // typed and printed nothing while every file landed outside the working directory.
  const project = path.join(env.root, "project");
  const elsewhere = path.join(env.root, "elsewhere");
  fs.mkdirSync(project);
  fs.mkdirSync(elsewhere);
  fs.symlinkSync(path.join("..", "elsewhere"), path.join(project, "link"), "dir");
  for (const [mode, rest] of [
    [["--dry-run"], "export agent: alpha-agent [provider=aws]\n"],
    [["--plan-json"], null],
    [[], expectedStdout("installed\talpha-agent\tclaude-code\t.claude/agents/alpha-agent.md\n")],
  ]) {
    const result = exportTo(env, [...args, ...mode], "link", { cwd: project });
    assert.equal(result.status, 0, result.stderr);
    assert.ok(result.stderr.startsWith(warning(elsewhere)), `${mode}: ${result.stderr}`);
    assert.equal(result.stderr.split("[vfa] Warning:").length, 2, `${mode}: one warning`);
    if (rest !== null) assert.equal(result.stdout, rest, String(mode));
    else assert.equal(readPlan(result).destination.root, elsewhere);
  }
  assert.deepEqual(Object.keys(snapshot(elsewhere)), [".claude/agents/alpha-agent.md"]);
  // A link spelling of a directory inside the (physical) working directory is not outside it.
  const real = path.join(env.root, "real");
  fs.mkdirSync(real);
  fs.symlinkSync(real, path.join(env.root, "alias"), "dir");
  for (const mode of [["--dry-run"], ["--plan-json"]]) {
    const result = exportTo(env, [...args, ...mode], path.join(env.root, "alias", "t"), { cwd: real });
    assert.equal(result.status, 0, result.stderr);
    assert.doesNotMatch(result.stderr, /Warning/, String(mode));
  }
  // A root that does not resolve is refused by the planner; the warning tests it as typed.
  fs.symlinkSync(path.join(env.root, "missing"), path.join(env.root, "dangling"));
  const dangling = exportTo(env, [...args, "--dry-run"], path.join(env.root, "dangling"), { cwd: real });
  assert.equal(dangling.status, 1);
  assert.equal(dangling.stderr, warning(path.join(env.root, "dangling")) + `Refusing to use destination root: '${path.join(env.root, "dangling")}' ` +
    "is a dangling symbolic link (its target does not exist). Remove or fix the symlink and retry.\n");
});

test("a new agent file is created under the umask and an overwritten one keeps its mode; skill files keep their source mode", (t) => {
  if (process.platform === "win32") return t.skip("umask and POSIX permission bits");
  const contract = contracts.find((item) => item.name === "claude");
  const env = setup(t);
  const agent = ".claude/agents/alpha-agent.md";
  const skillModes = Object.fromEntries(Object.entries(expectedFiles(contract, env.target))
    .filter(([relative]) => !isAgentFile(relative)).map(([relative, value]) => [relative, value.mode]));
  assert.equal(skillModes[".claude/skills/alpha/scripts/helper.sh"], 0o755, "precondition: an executable skill file");
  // develop opened a new agent file with no mode argument: 0o666 less the umask.
  for (const [mask, mode] of [["077", 0o600], ["022", 0o644], ["027", 0o640]]) {
    const repo = path.join(env.root, `umask ${mask}`);
    const plan = readPlan(exportTo(env, [...contract.args, "--plan-json"], repo, { mask }));
    assert.equal(plan.files.find((file) => file.kind === "agent").final.mode, mode, `umask ${mask}`);
    const result = exportTo(env, contract.args, repo, { mask });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(fileModes(repo), { [agent]: mode, ...skillModes }, `umask ${mask}`);
  }
  // develop overwrote an agent file in place (O_TRUNC, no chmod) and copied skill files
  // with copyFileSync, which sets the source mode again.
  const repo = path.join(env.root, "umask 022");
  fs.chmodSync(path.join(repo, agent), 0o600);
  fs.chmodSync(path.join(repo, ".claude/skills/alpha/SKILL.md"), 0o600);
  fs.chmodSync(path.join(repo, ".claude/skills/alpha/scripts/helper.sh"), 0o600);
  const plan = readPlan(exportTo(env, [...contract.args, "--force", "--plan-json"], repo, { mask: "077" }));
  assert.deepEqual(plan.files.map((file) => [file.destination.relative, file.final.mode]),
    Object.entries({ [agent]: 0o600, ...skillModes }));
  const result = exportTo(env, [...contract.args, "--force"], repo, { mask: "002" });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(fileModes(repo), { [agent]: 0o600, ...skillModes });
});

test("a new agent file under a default ACL gets the ACL's mode, as develop's open() gave it; an approved plan never widens it", (t) => {
  if (process.platform !== "linux") return t.skip("the test sets a default ACL through a Linux extended attribute");
  const contract = contracts.find((item) => item.name === "no-skills");
  const agent = ".claude/agents/alpha-agent.md";
  // system.posix_acl_default and system.posix_acl_access hold acl_ea v2
  // (linux/posix_acl_xattr.h): a little-endian version 2, then tag, permission and id per
  // entry, in tag order. Tags: user 0x01, named user 0x02, group 0x04, mask 0x10, other 0x20.
  const xattr = (args) => spawnSync("python3", ["-I", "-c", `import errno, os, struct, sys
def run():
    if sys.argv[1] == "set":
        entries = [tuple(int(part) for part in entry.split(":")) for entry in sys.argv[3:]]
        blob = struct.pack("<I", 2) + b"".join(struct.pack("<HHI", tag, perm, ident) for tag, perm, ident in entries)
        os.setxattr(sys.argv[2], "system.posix_acl_default", blob)
    else:
        blob = os.getxattr(sys.argv[2], "system.posix_acl_access")
        print(" ".join("%d:%d" % struct.unpack_from("<HH", blob, 4 + 8 * i) for i in range((len(blob) - 4) // 8)))
try:
    run()
except OSError as error:
    sys.exit(3 if error.errno in (errno.EOPNOTSUPP, errno.ENOTSUP) else 1)
`, ...args], { encoding: "utf8" });
  const any = 0xFFFFFFFF;
  // The owner entry has execute so a non-root runner can enter the directories the export
  // creates under the ACL; a new file still gets the owner `rw-` (open's mode caps it).
  const named = [[0x01, 7, any], [0x02, 6, 12345], [0x04, 4, any], [0x10, 4, any], [0x20, 0, any]];
  const records = (stdout) => stdout.trim().split("\n").filter(Boolean).map((line) => JSON.parse(line));
  // A default ACL replaces the umask for a new file: open(mode) gets mode within the ACL.
  // The first ACL and the named-user ACL (the reported case) are narrower than the recorded
  // mode, the second is wider.
  const cases = [
    { acl: [[0x01, 7, any], [0x04, 0, any], [0x20, 0, any]], mask: "022", mode: 0o600, refused: true },
    { acl: [[0x01, 7, any], [0x04, 7, any], [0x20, 5, any]], mask: "077", mode: 0o664, refused: false },
    { acl: named, mask: "002", mode: 0o640, refused: true },
  ];
  for (const { acl, mask, mode, refused } of cases) {
    const env = setup(t);
    const recorded = 0o666 & ~parseInt(mask, 8);
    const legacy = path.join(env.root, "legacy");
    const approved = path.join(env.root, "approved");
    for (const dir of [legacy, approved]) {
      fs.mkdirSync(dir);
      const set = xattr(["set", dir, ...acl.map((entry) => entry.join(":"))]);
      if (set.error || set.status === 3) return t.skip("python3 or a default ACL is unavailable here");
      assert.equal(set.status, 0, set.stderr);
    }
    const label = `default ACL ${acl.map((entry) => entry[1]).join("")} under umask ${mask}`;
    const result = exportTo(env, contract.args, legacy, { mask });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(fileModes(legacy)[agent], mode, label);
    // The plan records 0o666 less the umask: the planner cannot read the ACL.
    const plan = readPlan(exportTo(env, [...contract.args, "--plan-json"], approved, { mask }));
    assert.equal(plan.files[0].final.mode, recorded, label);
    const planFile = path.join(env.root, "plan.json");
    fs.writeFileSync(planFile, canonical(plan) + "\n", { mode: 0o600 });
    const apply = () => spawnSync(process.execPath, [...umaskPreload(mask), env.script, "--apply-plan", planFile], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    const first = apply();
    const target = path.join(approved, agent);
    if (!refused) {
      // The ACL allows the recorded mode, so an approved plan writes it (R8.9).
      assert.equal(first.status, 0, first.stderr);
      assert.equal(fileModes(approved)[agent], recorded, label);
      continue;
    }
    // Reaching the recorded mode would take an fchmod that widens the ACL mask and other
    // entry, so the run refuses before writing any content and leaves the empty file it
    // created, with the ACL's mode, named on stderr (D6, R8.7).
    assert.equal(first.status, 1, label);
    assert.match(first.stderr, /^Refusing to widen permissions: .*alpha-agent\.md was created empty with mode 0o\d{3}, narrower than the approved 0o\d{3}/m, label);
    assert.match(first.stderr, /\[vfa\] WRITE_FAILED: /, label);
    // apply-start, then the summary: no outcome record for the refused file.
    assert.deepEqual(records(first.stdout).map((record) => record.type), ["apply-start", "apply-summary"], label);
    assert.deepEqual(records(first.stdout).at(-1), {
      protocol: "vfa-export/1", plan_digest: plan.digest, seq: 2, type: "apply-summary", status: "FAILED",
      planned: 1, written: 0, failed_index: 0, unattempted: 0, uncertain: true, code: "WRITE_FAILED",
    }, label);
    assert.equal(fs.statSync(target).size, 0, label);
    assert.equal(fileModes(approved)[agent], mode, label);
    if (acl === named) {
      // The named user keeps read and write capped by the mask at read, and others get nothing.
      const read = xattr(["get", target]);
      assert.equal(read.status, 0, read.stderr);
      assert.equal(read.stdout.trim(), "1:6 2:6 4:4 16:4 32:0", label);
    }
    // The plan no longer matches the destination, so a second apply is stale and leaves it.
    const second = apply();
    assert.equal(second.status, 1, label);
    assert.match(second.stderr, /PLAN_STALE/, label);
    assert.equal(fs.statSync(target).size, 0, label);
    assert.equal(fileModes(approved)[agent], mode, label);
  }
});

test("an approved plan refuses a skill overwrite whose source mode would widen the destination's ACL", (t) => {
  if (process.platform !== "linux") return t.skip("the test sets an access ACL through a Linux extended attribute");
  const contract = contracts.find((item) => item.name === "claude");
  const env = setup(t);
  const repo = path.join(env.root, "repo");
  const skill = ".claude/skills/alpha/SKILL.md";
  assert.equal(exportTo(env, contract.args, repo, { mask: "022" }).status, 0);
  const target = path.join(repo, skill);
  assert.equal(fileModes(repo)[skill], 0o644, "precondition: the skill's source mode");
  // The existing file: 0640 with a named user rw- that the mask r-- limits, other ---.
  fs.writeFileSync(target, "local edit\n");
  fs.chmodSync(target, 0o640);
  const acl = spawnSync("python3", ["-I", "-c", `import errno, os, struct, sys
any = 0xFFFFFFFF
entries = ((0x01, 6, any), (0x02, 6, 12345), (0x04, 4, any), (0x10, 4, any), (0x20, 0, any))
try:
    os.setxattr(sys.argv[1], "system.posix_acl_access", struct.pack("<I", 2) + b"".join(struct.pack("<HHI", *e) for e in entries))
    blob = os.getxattr(sys.argv[1], "system.posix_acl_access")
    print(" ".join("%d:%d" % struct.unpack_from("<HH", blob, 4 + 8 * i) for i in range((len(blob) - 4) // 8)))
except OSError as error:
    sys.exit(3 if error.errno in (errno.EOPNOTSUPP, errno.ENOTSUP) else 1)
`, target], { encoding: "utf8" });
  if (acl.error || acl.status === 3) return t.skip("python3 or an access ACL is unavailable here");
  assert.equal(acl.status, 0, acl.stderr);
  const before = acl.stdout.trim();
  assert.equal(before, "1:6 2:6 4:4 16:4 32:0");
  const plan = readPlan(exportTo(env, [...contract.args, "--force", "--plan-json"], repo, { mask: "022" }));
  const index = plan.files.findIndex((file) => file.destination.relative === skill);
  assert.equal(plan.files[index].action, "overwrite");
  assert.equal(plan.files[index].final.mode, 0o644, "the plan records the source mode");
  const planFile = path.join(env.root, "plan.json");
  fs.writeFileSync(planFile, canonical(plan) + "\n", { mode: 0o600 });
  const apply = spawnSync(process.execPath, [env.script, "--apply-plan", planFile], { cwd: env.root, encoding: "utf8", timeout: 30000 });
  // An fchmod to 0644 would set the mask from the group bits and other to r--: others would
  // gain read. The run refuses before opening the file, which keeps its bytes, mode and ACL.
  assert.equal(apply.status, 1, apply.stderr);
  assert.match(apply.stderr, /^Refusing to widen permissions: .*SKILL\.md has mode 0o640; the approved 0o644 would add 0o004/m);
  const records = apply.stdout.trim().split("\n").map((line) => JSON.parse(line));
  assert.deepEqual(records.at(-1), {
    protocol: "vfa-export/1", plan_digest: plan.digest, seq: index + 2, type: "apply-summary", status: "FAILED",
    planned: plan.files.length, written: index, failed_index: index, unattempted: plan.files.length - index - 1, uncertain: true, code: "WRITE_FAILED",
  });
  assert.equal(fs.readFileSync(target, "utf8"), "local edit\n");
  assert.equal(fileModes(repo)[skill], 0o640);
  const after = spawnSync("python3", ["-I", "-c", `import os, struct, sys
blob = os.getxattr(sys.argv[1], "system.posix_acl_access")
print(" ".join("%d:%d" % struct.unpack_from("<HH", blob, 4 + 8 * i) for i in range((len(blob) - 4) // 8)))
`, target], { encoding: "utf8" });
  assert.equal(after.stdout.trim(), before);
});

test("a re-export without --force reports every existing destination as develop did, in normal and dry-run modes", (t) => {
  const contract = contracts.find((item) => item.name === "provider");
  const env = setup(t);
  assert.equal(env.run(contract.args).status, 0);
  const lines = (count, relatives, more) => `Refusing to install: ${count} destination(s) already exist and --force was not given. Nothing was written.\n` +
    relatives.map((relative) => `  ${relative.split("/").join(path.sep)}\n`).join("") + (more ? `  ... and ${more} more\n` : "");
  const skills = [
    ".claude/skills/alpha/SKILL.md", ".claude/skills/alpha/blob.bin", ".claude/skills/alpha/metadata.json",
    ".claude/skills/alpha/references/nested/note.txt", ".claude/skills/alpha/scripts/helper.sh",
    ".claude/skills/gamma/SKILL.md", ".claude/skills/gamma/metadata.json", ".claude/skills/rival/SKILL.md",
    ".claude/skills/rival/metadata.json", ".claude/skills/shared-ref/SKILL.md",
  ];
  const all = lines(13, [".claude/agents/alpha-agent.md", ".claude/agents/gamma-agent.md", ...skills.slice(0, 8)], 3);
  const before = snapshot(env.target, true);
  for (const mode of [[], ["--dry-run"]]) {
    const result = env.run([...contract.args, ...mode]);
    assert.equal(result.status, 1, String(mode));
    assert.equal(result.stdout, "", String(mode));
    assert.equal(result.stderr, all, String(mode));
  }
  assert.deepEqual(snapshot(env.target, true), before, "nothing was written");
  // --plan-json keeps one conflict per file, in the plan and on stderr.
  const plan = readPlan(env.run([...contract.args, "--plan-json"]), 1);
  assert.equal(plan.conflicts.length, 13);
  assert.ok(plan.conflicts.every((conflict) => conflict.code === "EXISTS_WITHOUT_FORCE"));
  assert.match(env.run([...contract.args, "--plan-json"]).stderr, /^Refusing to overwrite existing file without --force: .*alpha-agent\.md$/m);
  // Only the destinations that exist are counted.
  fs.rmSync(path.join(env.target, ".claude/agents"), { recursive: true });
  const partial = env.run(contract.args);
  assert.equal(partial.status, 1);
  assert.equal(partial.stderr, lines(11, skills, 1));
});

test("an unknown or malformed --role lists the valid roles; control bytes are escaped; stricter selections stay", (t) => {
  const env = setup(t);
  for (const [role, shown] of [
    ["unknown", "unknown"], ["constructor", "constructor"], ["toString", '"toString"'],
    ["Not-A-Role", '"Not-A-Role"'], ["__proto__", '"__proto__"'],
    ["a\u001b[31mred\u009b\u202e", '"a\\u001b[31mred\\u009b\\u202e"'],
  ]) {
    for (const mode of [[], ["--dry-run"], ["--plan-json"]]) {
      const result = env.run(["--platform", "codex", "--role", role, ...mode]);
      assert.equal(result.status, 1, `${shown} ${mode}`);
      assert.equal(result.stdout, "");
      assert.equal(result.stderr, `Unknown role: ${shown}. Valid roles: reviewers\n`, `${shown} ${mode}`);
      assert.equal(fs.existsSync(path.dirname(env.target)), false);
    }
  }
  // An empty --role is a value outside the role-id pattern as well, not "no role": alone or
  // with --provider it is unknown, and beside --all or --agents it is ambiguous, so an unset
  // `--role "$ROLE"` neither widens an export nor is silently ignored, as develop let it.
  const ambiguous = "Ambiguous selection: use --agents, --role [--provider], --provider [--all], or --all.\n";
  for (const [args, message] of [
    [["--role", ""], 'Unknown role: "". Valid roles: reviewers\n'],
    [["--role=", "--provider", "aws"], 'Unknown role: "". Valid roles: reviewers\n'],
    [["--role=", "--all"], ambiguous],
    [["--role=", "--agents", "alpha-agent"], ambiguous],
  ]) {
    for (const mode of [[], ["--dry-run"], ["--plan-json"]]) {
      const result = env.run(["--platform", "codex", ...args, ...mode]);
      assert.equal(result.status, 1, `${args} ${mode}: ${result.stdout}`);
      assert.equal(result.stdout, "", `${args} ${mode}`);
      assert.equal(result.stderr, message, `${args} ${mode}`);
    }
  }
  // Kept stricter than develop, which exported a duplicated id twice and mixed selectors.
  assert.equal(env.run(["--platform", "codex", "--agents", "alpha-agent,alpha-agent"]).stderr, "--agents requires non-empty, unique comma-separated agent ids.\n");
  assert.match(env.run(["--platform", "codex", "--role", "reviewers", "--all"]).stderr, /^Ambiguous selection: /);
  assert.equal(fs.existsSync(path.dirname(env.target)), false);
});

test("a refused destination below the target root names the link and the fix as develop did", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const outside = path.join(env.root, "outside");
  fs.mkdirSync(outside);
  const at = (relative) => path.join(env.target, relative);
  const ancestor = (label, relative) => `Refusing to ${label}: symbolic link ancestor '${at(relative)}' would redirect writes outside '${env.target}'. Remove the symlink and retry.\n`;
  for (const [name, prepare, message] of [
    ["agent ancestor link", () => { fs.mkdirSync(at(".codex"), { recursive: true }); fs.symlinkSync(outside, at(".codex/agents")); },
      ancestor("write file destination", ".codex/agents")],
    ["agent leaf link", () => { fs.mkdirSync(at(".codex/agents"), { recursive: true }); fs.symlinkSync(path.join(outside, "x"), at(".codex/agents/alpha-agent.toml")); },
      `Refusing to write to symbolic link destination: ${at(".codex/agents/alpha-agent.toml")}. Remove the symlink and retry.\n`],
    ["agent ancestor file", () => { fs.mkdirSync(env.target, { recursive: true }); fs.writeFileSync(at(".codex"), "file"); },
      `Refusing to write file destination: path ancestor '${at(".codex")}' is not a directory.\n`],
    ["skill directory link", () => { fs.mkdirSync(at(".codex/skills"), { recursive: true }); fs.symlinkSync(outside, at(".codex/skills/alpha")); },
      ancestor("write skill tree destination", ".codex/skills/alpha")],
    ["skill leaf link", () => { fs.mkdirSync(at(".codex/skills/alpha"), { recursive: true }); fs.symlinkSync(path.join(outside, "x"), at(".codex/skills/alpha/SKILL.md")); },
      `Refusing to write to symbolic link destination in skill tree: ${at(".codex/skills/alpha/SKILL.md")}. Remove the symlink and retry.\n`],
    ["skill subdirectory link", () => { fs.mkdirSync(at(".codex/skills/alpha/references"), { recursive: true }); fs.symlinkSync(outside, at(".codex/skills/alpha/references/nested")); },
      `Refusing to write to symbolic link destination in skill tree: ${at(".codex/skills/alpha/references/nested")}. Remove the symlink and retry.\n`],
    ["skill subdirectory file", () => { fs.mkdirSync(at(".codex/skills/alpha"), { recursive: true }); fs.writeFileSync(at(".codex/skills/alpha/references"), "file"); },
      `Refusing to write skill tree destination: path ancestor '${at(".codex/skills/alpha/references")}' is not a directory.\n`],
  ]) {
    fs.rmSync(path.dirname(env.target), { recursive: true, force: true });
    prepare();
    const before = snapshot(env.root, true);
    for (const mode of [[], ["--dry-run"], ["--plan-json"]]) {
      const result = env.run(["--platform", "codex", "--agents", "alpha-agent", "--force", ...mode]);
      assert.equal(result.status, 1, `${name} ${mode}`);
      assert.equal(result.stdout, "", `${name} ${mode}`);
      assert.equal(result.stderr, message, `${name} ${mode}`);
      assert.deepEqual(snapshot(env.root, true), before, `${name} ${mode}: nothing was written`);
    }
  }
});

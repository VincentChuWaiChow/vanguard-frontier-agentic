import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";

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
function digest(plan) {
  const { digest: _digest, ...body } = plan;
  return hash(canonical(body));
}
function setup(t) {
  const root = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), "vfa-plan-Ω "));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const source = path.join(root, "package 東京");
  fs.cpSync(path.join(fixtures, "package"), source, { recursive: true });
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
    return [relative, { base64: bytes.toString("base64"), mode: value.mode }];
  }));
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
      assert.deepEqual(snapshot(env.target), expectedFiles(contract.overwrite, env.target), `${contract.name} overwrite`);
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
  // master 9d970af0: --dry-run runs the same collision check as a real run.
  const preview = env.run([...contract.args, "--dry-run"]);
  assert.equal(preview.status, 1, "a preview must not report success for a refused install");
  assert.match(preview.stderr, /Refusing to overwrite existing file without --force/);
  assert.equal(preview.stdout, "", "a refused preview lists no would-be exports");
  assert.equal(env.run([...contract.args, "--dry-run", "--force"]).status, 0);
  assert.equal(env.run(contract.args).status, 1);
  assert.deepEqual(snapshot(env.target, true), before);
  const forced = readPlan(env.run([...contract.args, "--plan-json", "--force"]));
  assert.ok(forced.files.every((file) => file.action === "overwrite"));
  assert.deepEqual(snapshot(env.target, true), before);
  const result = env.run([...contract.args, "--force"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, expectedStdout(contract.stdout));
  assert.deepEqual(snapshot(env.target), expectedFiles(contract, env.target));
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
  assert.match(blocked.stderr, /Refusing to overwrite existing file without --force/);
  assert.equal(fs.existsSync(log), false, "marketplace must not be touched after a refused preflight");
  assert.deepEqual(snapshot(env.target, true), before);
});

test("a source swapped for a symlink between its check and its read is refused, not exported", (t) => {
  if (process.platform === "win32") return t.skip("the swap needs POSIX symlink and rename semantics");
  const env = setup(t);
  const source = path.join(env.source, "agents/aws/alpha-agent/claude.md");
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
    assert.match(result.stderr, /Refusing to read source: symbolic link/);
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
  function hook(releaseAfter) {
    const file = path.join(env.root, `lease-hook-${releaseAfter}.mjs`);
    fs.writeFileSync(file, `import fs from "node:fs";
const target = ${JSON.stringify(source)};
const log = ${JSON.stringify(log)};
const open = fs.openSync;
let refused = 0;
fs.openSync = function (file, ...rest) {
  if (file === target && refused < ${releaseAfter}) {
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
  function exportWith(releaseAfter, mode) {
    fs.rmSync(log, { force: true });
    const result = spawnSync(process.execPath, ["--import", hook(releaseAfter), env.script,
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

  // A real install reads every source again before writing; it retries too.
  const installed = exportWith(2, []);
  assert.equal(installed.result.status, 0, installed.result.stderr);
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
    holder.once("error", reject);
    holder.stdout.on("data", (chunk) => {
      output += chunk;
      if (output.includes("\n")) resolve(output.split("\n")[0]);
    });
  });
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
  if (process.platform === "win32") return t.skip("the swap needs POSIX symlink and rename semantics");
  const env = setup(t);
  assert.equal(env.run(["--platform", "claude", "--agents", "alpha-agent"]).status, 0);
  const destination = path.join(env.target, ".claude/agents/alpha-agent.md");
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
    assert.match(result.stderr, /Refusing to inspect destination: symbolic link/);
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
  if (process.platform === "win32") return t.skip("creating the symbolic link needs POSIX symlink semantics");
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

test("symlink ancestors/leaves and non-regular destinations are rejected without target effects", (t) => {
  for (const prepare of [
    (e) => { fs.mkdirSync(path.dirname(e.target), { recursive: true }); fs.symlinkSync(e.source, e.target, "dir"); },
    (e) => { fs.symlinkSync(e.source, path.dirname(e.target), "dir"); },
    (e) => { fs.mkdirSync(path.join(e.target, ".codex"), { recursive: true }); fs.symlinkSync(e.source, path.join(e.target, ".codex/agents"), "dir"); },
    (e) => { fs.mkdirSync(path.join(e.target, ".codex/agents"), { recursive: true }); fs.symlinkSync(path.join(e.root, "missing"), path.join(e.target, ".codex/agents/alpha-agent.toml")); },
    (e) => { fs.mkdirSync(path.join(e.target, ".codex/agents/alpha-agent.toml"), { recursive: true }); },
    (e) => { fs.mkdirSync(e.target, { recursive: true }); fs.writeFileSync(path.join(e.target, ".codex"), "not a directory"); },
    (e) => { const source = path.join(e.source, "agents/aws/alpha-agent/codex.toml"); fs.unlinkSync(source); fs.symlinkSync(path.join(e.source, "agents/aws/gamma-agent/codex.toml"), source); },
    (e) => { const source = path.join(e.source, "skills/aws/alpha/references"); fs.rmSync(source, { recursive: true }); fs.symlinkSync(e.root, source, "dir"); },
    (e) => { const source = path.join(e.source, "agents/aws/alpha-agent"); fs.rmSync(source, { recursive: true }); fs.symlinkSync(path.join(e.source, "agents/aws/gamma-agent"), source, "dir"); },
  ]) {
    const env = setup(t);
    prepare(env);
    const before = snapshot(env.root, true);
    for (const preview of [true, false]) {
      const result = env.run(["--platform", "codex", "--agents", "alpha-agent", "--force", ...(preview ? ["--plan-json"] : [])]);
      assert.notEqual(result.status, 0, result.stdout);
      assert.equal(result.stdout, "");
      assert.match(result.stderr, /symbolic link|non-directory|non-regular/i);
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

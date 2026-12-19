import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test, { after } from "node:test";
import { planFileLocation } from "../scripts/export-marketplace-agents.mjs";

// The exporter creates a new agent file under the umask it inherits (0o666 & ~umask, as
// develop's open() did), and the fixed mode oracles below hold under 022: pin it, so the
// gate does not depend on the runner's umask. A test that needs another umask sets it in
// the exporter it runs with a preload, without a shell (umaskPreload), as the umask test
// below does. A skill file keeps its source's mode, and the checkout gave the fixtures modes
// under the cloner's umask (0664 under 002), so setup() sets the copied fixtures to git's
// 644/755.
process.umask(0o022);

const repository = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixtures = path.join(repository, "tests/fixtures/export-plan");
// Outside the checkout, and resolved, as export-plan's roots are: the exporter plans the
// resolved root, so a linked scratch directory would spell every oracle path differently.
const work = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), "vfa-apply-"));
after(() => fs.rmSync(work, { recursive: true, force: true }));
const contracts = JSON.parse(fs.readFileSync(path.join(fixtures, "legacy-contracts.json"), "utf8"));
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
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
// (Developer Mode or an elevated runner). Without it, a case about a linked directory that a
// junction can stand in for uses a directory junction, which needs no privilege and which the
// exporter refuses as a symbolic link; any other case that needs a link (a file link, a
// relative link, or a link the exporter must follow) is reported as skipped with the reason,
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
const NO_SYMLINK = "UNVERIFIED on this host: a file or directory symbolic link needs SeCreateSymbolicLinkPrivilege (Developer Mode or elevation), which this Windows runner lacks";
function resign(plan) {
  const { digest: _digest, ...body } = plan;
  plan.digest = hash(canonical(body));
  return plan;
}
function setup(t) {
  const root = fs.mkdtempSync(path.join(work, "apply-Ω "));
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
  const consumer = path.join(root, "consumer Ω");
  const target = path.join(consumer, "not yet created");
  fs.mkdirSync(consumer);
  const plans = path.join(root, "plans");
  fs.mkdirSync(plans);
  const planFile = path.join(plans, "approved.json");
  function run(args, options = {}) {
    const result = spawnSync(process.execPath, [script, ...args], {
      cwd: root, encoding: "utf8", timeout: 30000, maxBuffer: 10 * 1024 * 1024, ...options,
    });
    assert.ifError(result.error);
    assert.equal(result.signal, null, result.stderr);
    return result;
  }
  function preview(args = ["--platform", "codex", "--agents", "alpha-agent"]) {
    const result = run([...args, "--repo", target, "--plan-json"]);
    assert.ok(result.status === 0 || result.status === 1, result.stderr);
    const plan = JSON.parse(result.stdout);
    fs.writeFileSync(planFile, result.stdout, { mode: 0o600 });
    return plan;
  }
  return { root, source, script, consumer, target, planFile, run, preview };
}
function readOpenedFile(file) {
  const fd = fs.openSync(file, fs.constants.O_RDONLY | (fs.constants.O_NOFOLLOW ?? 0));
  try {
    return { stat: fs.fstatSync(fd, { bigint: true }), bytes: fs.readFileSync(fd) };
  } finally {
    fs.closeSync(fd);
  }
}
function snapshot(root) {
  if (!fs.existsSync(root)) return null;
  const entries = {};
  function visit(dir) {
    for (const item of fs.readdirSync(dir, { withFileTypes: true })) {
      const file = path.join(dir, item.name);
      const relative = path.relative(root, file).split(path.sep).join("/");
      if (item.isSymbolicLink()) entries[relative] = { link: fs.readlinkSync(file) };
      else if (item.isDirectory()) {
        const stat = fs.lstatSync(file, { bigint: true });
        entries[relative] = { directory: true, mode: Number(stat.mode & 0o7777n), mtime: String(stat.mtimeNs) };
        visit(file);
      } else {
        // Read metadata and bytes from one descriptor so they describe the same file.
        const { bytes, stat } = readOpenedFile(file);
        entries[relative] = { base64: bytes.toString("base64"), mode: Number(stat.mode & 0o7777n), mtime: String(stat.mtimeNs) };
      }
    }
  }
  visit(root);
  return entries;
}
function expectedFiles(contract, target) {
  return Object.fromEntries(Object.entries(contract.files).map(([relative, expected]) => {
    let bytes = Buffer.from(expected.base64, "base64");
    if (relative.endsWith(".toml")) bytes = Buffer.from(bytes.toString("utf8").replace(/"<TARGET>\/([^"\n]+)"/g, (_match, suffix) => JSON.stringify(path.join(target, suffix))));
    return [relative, { bytes, mode: winMode(expected.mode) }];
  }));
}
function assertFiles(env, expected) {
  const actual = snapshot(env.target);
  const files = Object.fromEntries(Object.entries(actual ?? {}).filter(([, value]) => !value.directory));
  assert.deepEqual(Object.keys(files).sort(), Object.keys(expected).sort());
  for (const [relative, value] of Object.entries(expected)) {
    assert.equal(files[relative].base64, value.bytes.toString("base64"), relative);
    assert.equal(files[relative].mode, value.mode, relative);
  }
}
function records(result, plan, success = true) {
  assert.equal(result.status, success ? 0 : 1, result.stderr);
  assert.ok(result.stdout.endsWith("\n"), "protocol must contain complete JSONL records");
  assert.ok(Buffer.byteLength(result.stdout) <= 8 * 1024 * 1024);
  const lines = result.stdout.trimEnd().split("\n");
  for (const line of lines) assert.ok(Buffer.byteLength(line + "\n") <= 64 * 1024);
  const output = lines.map((line) => JSON.parse(line));
  for (const [index, record] of output.entries()) {
    assert.equal(record.protocol, "vfa-export/1");
    assert.equal(record.plan_digest, plan.digest);
    assert.equal(record.seq, index + 1);
  }
  assert.deepEqual(output[0], { protocol: "vfa-export/1", plan_digest: plan.digest, seq: 1, type: "apply-start", file_count: plan.files.length });
  const summary = output.at(-1);
  assert.equal(output.filter((item) => item.type === "apply-summary").length, 1);
  assert.equal(summary.type, "apply-summary");
  if (success) assert.deepEqual(summary, {
    protocol: "vfa-export/1", plan_digest: plan.digest, seq: plan.files.length + 2, type: "apply-summary",
    status: "SUCCEEDED", planned: plan.files.length, written: plan.files.length,
    failed_index: null, unattempted: 0, uncertain: false, code: null,
  });
  return output;
}
function assertSuccess(result, plan, expected) {
  const output = records(result, plan);
  assert.equal(output.length, plan.files.length + 2);
  for (const [index, file] of plan.files.entries()) {
    const oracle = expected[file.destination.relative];
    assert.ok(oracle, "final bytes must exist in independent legacy oracle");
    assert.deepEqual(output[index + 1], {
      protocol: "vfa-export/1", plan_digest: plan.digest, seq: index + 2, type: "file-outcome",
      file_index: index, path: file.destination.relative, status: "WRITTEN",
      final: { sha256: hash(oracle.bytes), size: oracle.bytes.length, mode: oracle.mode },
    });
  }
}
function rejectedWithoutEffects(env, args = ["--apply-plan", env.planFile], options = {}) {
  const before = snapshot(env.target);
  const result = env.run(args, options);
  assert.notEqual(result.status, 0, result.stdout);
  assert.equal(result.stdout, "", result.stderr);
  assert.match(result.stderr, /PLAN_INVALID|PLAN_STALE|PLAN_LIMIT|PROTOCOL_LIMIT/);
  assert.deepEqual(snapshot(env.target), before);
  return result;
}
function instrument(env, mutate, markerName = "instrumentation.json") {
  const marker = path.join(env.root, markerName);
  let script = fs.readFileSync(env.script, "utf8");
  const changed = mutate(script, marker);
  assert.notEqual(changed, script, "inactive instrumentation");
  script = changed.replace("async function applyPlan(file) {", `async function applyPlan(file) {\n  fs.writeFileSync(${JSON.stringify(marker + ".started")}, "instrumented apply entered");`);
  fs.writeFileSync(env.script, script);
  return marker;
}
function assertStarted(marker) { assert.equal(fs.readFileSync(marker + ".started", "utf8"), "instrumented apply entered"); }
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
function launch(env) {
  // A guard against a hung child only: the slow-stdout test writes 1800 files, which takes
  // over 20 s on a loaded runner, and its assertions do not depend on how long it takes.
  const child = spawn(process.execPath, [env.script, "--apply-plan", env.planFile], { cwd: env.root, stdio: ["ignore", "pipe", "pipe"], timeout: 120000 });
  let stderr = "";
  child.stderr.on("data", (chunk) => { stderr += chunk; });
  const completion = new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("close", (status, signal) => resolve({ status, signal, stderr }));
  });
  return { child, completion };
}

test("actual apply protocol and independent final bytes/modes cover all legacy selections", (t) => {
  for (const name of ["codex", "claude", "no-skills", "role-provider", "provider", "cursor", "kiro"]) {
    const env = setup(t);
    const contract = contracts.find((item) => item.name === name);
    const plan = env.preview(contract.args);
    const expected = expectedFiles(contract, env.target);
    const result = env.run(["--apply-plan", env.planFile]);
    assertSuccess(result, plan, expected);
    assertFiles(env, expected);
    assert.equal(result.stderr, "", name);
  }
});

// D6's never-widen rule (A9) is defined on POSIX permission bits, and the exporter skips it on
// win32 on purpose: a Windows file shows only writable or read-only, so no file can widen.
// No Windows counterpart is specified yet, so that half is reported as skipped there, never
// as passed (evals/windows-unverified.md); the forced restore below still runs everywhere.
const NO_WINDOWS_WIDENING_RULE = "UNSPECIFIED on Windows: D6 defines no Windows counterpart to the never-widen rule (A9), which the exporter skips on win32";
test("force apply restores fixed legacy bytes/modes; no-force conflict plans are unconfirmable", async (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const expected = expectedFiles(contract, env.target);
  for (const [relative] of Object.entries(expected)) {
    const file = path.join(env.target, relative);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, "old destination bytes\r\n", { mode: 0o700 });
  }
  const blocked = env.preview(contract.args);
  assert.equal(blocked.confirmable, false);
  rejectedWithoutEffects(env);
  const isAgent = (relative) => /^\.[^/]+\/agents\//.test(relative);
  // An approved plan never widens an existing file (D6, A9): a skill file's source mode
  // 0o644 would give group and others read on a 0o700 file, so the apply stops before the
  // first such file and leaves it and every later file as it was.
  if (process.platform === "win32") await t.test("never-widen refusal (D6, A9)", { skip: NO_WINDOWS_WIDENING_RULE }, () => {});
  else {
    const widening = env.preview([...contract.args, "--force"]);
    assert.ok(widening.files.every((file) => file.action === "overwrite"));
    const index = widening.files.findIndex((file) => (file.final.mode & 0o777 & ~0o700) !== 0);
    assert.ok(index > 0 && !isAgent(widening.files[index].destination.relative), "precondition: an agent file, then a widening skill file");
    const refused = env.run(["--apply-plan=" + env.planFile]);
    const output = records(refused, widening, false);
    assert.deepEqual(output.at(-1), {
      protocol: "vfa-export/1", plan_digest: widening.digest, seq: index + 2, type: "apply-summary", status: "FAILED",
      planned: widening.files.length, written: index, failed_index: index, unattempted: widening.files.length - index - 1, uncertain: true, code: "WRITE_FAILED",
    });
    assert.match(refused.stderr, /^Refusing to widen permissions: .* has mode 0o700; the approved 0o644 would add 0o044\. Nothing was written to it\.$/m);
    for (const file of widening.files.slice(index)) {
      assert.equal(fs.readFileSync(file.destination.path, "utf8"), "old destination bytes\r\n", file.destination.relative);
      assert.equal(fs.statSync(file.destination.path).mode & 0o7777, 0o700, file.destination.relative);
    }
  }
  // Where the source modes only narrow, a forced apply restores the legacy bytes and modes:
  // an overwritten agent file keeps its permission bits, as develop's O_TRUNC write did;
  // skill files take their source mode, as develop's copyFileSync did.
  for (const relative of Object.keys(expected)) fs.chmodSync(path.join(env.target, relative), 0o777);
  const plan = env.preview([...contract.args, "--force"]);
  for (const [relative, value] of Object.entries(expected)) if (isAgent(relative)) value.mode = winMode(0o777);
  assertSuccess(env.run(["--apply-plan=" + env.planFile]), plan, expected);
  assertFiles(env, expected);
});

test("source/catalog/script/destination and native ancestor changes reject before effects", (t) => {
  for (const kind of ["source", "catalog", "script", "destination", "ancestor", "missing ancestor", "ancestor mode"]) {
    const env = setup(t);
    const agentsDir = path.join(env.target, ".codex/agents");
    fs.mkdirSync(agentsDir, { recursive: true });
    if (kind === "destination") fs.writeFileSync(path.join(agentsDir, "alpha-agent.toml"), "before preview");
    env.preview(["--platform", "codex", "--agents", "alpha-agent", "--force"]);
    if (kind === "source") fs.appendFileSync(path.join(env.source, "agents/aws/alpha-agent/codex.toml"), "\n# stale");
    if (kind === "catalog") fs.appendFileSync(path.join(env.source, "catalog/agents.json"), "\n");
    if (kind === "script") fs.appendFileSync(env.script, "\n// changed execution manifest\n");
    if (kind === "destination") fs.writeFileSync(path.join(agentsDir, "alpha-agent.toml"), "after preview");
    if (kind === "ancestor") { fs.renameSync(agentsDir, agentsDir + ".old"); fs.mkdirSync(agentsDir); }
    if (kind === "missing ancestor") fs.rmdirSync(agentsDir);
    // On Windows the only mode change a directory shows is its read-only attribute.
    if (kind === "ancestor mode") fs.chmodSync(agentsDir, process.platform === "win32" ? 0o555 : 0o700);
    rejectedWithoutEffects(env);
    if (kind === "ancestor mode" && process.platform === "win32") fs.chmodSync(agentsDir, 0o755);
  }
});

test("unrelated sibling writes do not stale stable directory identity bindings", (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const plan = env.preview(contract.args);
  fs.writeFileSync(path.join(env.consumer, "unrelated.txt"), "sibling changes directory mtime/size, not identity");
  const expected = expectedFiles(contract, env.target);
  assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
  assertFiles(env, expected);
});

test("digest/shape and recomputed-digest semantic tampering cannot bypass the current authoritative plan", (t) => {
  for (const mutate of [
    (p) => { p.digest = "0".repeat(64); return false; },
    (p) => { p.files[0].final.sha256 = "0".repeat(64); },
    (p) => { p.files[0].destination.relative = "../escape.toml"; },
    (p) => { p.files[0].destination.path = path.join(path.dirname(p.destination.root), "escape.toml"); },
    (p) => { p.files[0].transformation.options.targetRoot += "-different"; },
    (p) => { p.selection.agents = ["gamma-agent"]; p.selection_sha256 = hash(canonical(p.selection)); },
    (p) => { p.files[0].unknown_effect = "delete"; },
    (p) => { delete p.destination.directories; },
    (p) => { p.confirmable = false; },
    (p) => { p.source.root += "-foreign"; },
  ]) {
    const env = setup(t);
    const plan = env.preview();
    if (mutate(plan) !== false) resign(plan);
    fs.writeFileSync(env.planFile, JSON.stringify(plan));
    rejectedWithoutEffects(env);
  }
});

test("apply is a sole mode: help, options, selectors and duplicated modes cannot be mixed", (t) => {
  const env = setup(t);
  env.preview();
  for (const args of [
    ["--apply-plan", env.planFile, "--help"], ["--help", "--apply-plan", env.planFile],
    ["--apply-plan", env.planFile, "--force"], ["--apply-plan", env.planFile, "--no-skills"],
    ["--apply-plan", env.planFile, "--plan-json"], ["--apply-plan", env.planFile, "--dry-run"],
    ["--apply-plan", env.planFile, "--platform", "codex"], ["--apply-plan", env.planFile, "--repo", env.target],
    ["--apply-plan", env.planFile, "--agents", "alpha-agent"], ["--apply-plan", env.planFile, "--operation-id", "anything"],
    ["--apply-plan", env.planFile, "--apply-plan", env.planFile], ["--apply-plan"], ["--apply-plan="],
  ]) rejectedWithoutEffects(env, args);
});

test("bounded plan reader rejects malformed, oversized, non-regular, symlink and hard-linked plans", async (t) => {
  // A junction can only name a directory; on Windows it is the privilege-free reparse point at the plan path.
  for (const kind of ["malformed", "null", "UTF8", "oversize", "directory", "symlink", "hardlink", "missing", ...(process.platform === "win32" ? ["junction"] : [])]) {
    if (kind === "symlink" && !symlinkCapability) { await t.test("symlink plan file", { skip: NO_SYMLINK }, () => {}); continue; }
    const env = setup(t);
    env.preview();
    if (kind === "junction") { fs.renameSync(env.planFile, env.planFile + ".real"); fs.mkdirSync(env.planFile + ".dir"); fs.symlinkSync(env.planFile + ".dir", env.planFile, "junction"); }
    if (kind === "malformed") fs.writeFileSync(env.planFile, "{bad JSON");
    if (kind === "null") fs.writeFileSync(env.planFile, "null");
    if (kind === "UTF8") fs.writeFileSync(env.planFile, Buffer.from([0x7b, 0xff, 0x7d]));
    if (kind === "oversize") fs.truncateSync(env.planFile, 8 * 1024 * 1024 + 1);
    if (kind === "directory") { fs.unlinkSync(env.planFile); fs.mkdirSync(env.planFile); }
    if (kind === "symlink") { fs.renameSync(env.planFile, env.planFile + ".real"); fs.symlinkSync(env.planFile + ".real", env.planFile); }
    if (kind === "hardlink") fs.linkSync(env.planFile, env.planFile + ".alias");
    if (kind === "missing") fs.unlinkSync(env.planFile);
    rejectedWithoutEffects(env);
  }
});

test("a plan reached through a linked directory is read, as under macOS /tmp; a link put in after that is refused", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  // macOS reaches /tmp and /var/folders through links into /private. The plan's directory
  // is resolved once, as the destination root is (R15.4), so a plan kept there applies.
  const contract = contracts.find((item) => item.name === "codex");
  const env = setup(t);
  const plan = env.preview(contract.args);
  const plans = path.dirname(env.planFile);
  const real = `${plans}.real`;
  fs.renameSync(plans, real);
  fs.symlinkSync(real, plans, "dir");
  const expected = expectedFiles(contract, env.target);
  const applied = env.run(["--apply-plan", env.planFile]);
  assertSuccess(applied, plan, expected);
  assert.equal(applied.stderr, "");
  assertFiles(env, expected);
  // The resolved path is vetted again before the read: right after the plan directory's
  // identity lstat (the first bigint lstat of the resolved directory), move it aside and put
  // a link to it in its place. The plan file itself stays where it was.
  const second = setup(t);
  second.preview(contract.args);
  const directory = path.dirname(second.planFile);
  const moved = `${directory} moved`;
  const hook = path.join(second.root, "swap-hook.mjs");
  const swaps = path.join(second.root, "swaps.log");
  fs.writeFileSync(hook, `import fs from "node:fs";
const real = fs.lstatSync;
let swapped = false;
fs.lstatSync = function (file, ...rest) {
  const stat = real.call(this, file, ...rest);
  if (!swapped && file === ${JSON.stringify(directory)} && rest[0]?.bigint) {
    swapped = true;
    fs.renameSync(${JSON.stringify(directory)}, ${JSON.stringify(moved)});
    fs.symlinkSync(${JSON.stringify(moved)}, ${JSON.stringify(directory)});
    fs.appendFileSync(${JSON.stringify(swaps)}, "swapped\\n");
  }
  return stat;
};
`);
  const before = snapshot(second.target);
  const refused = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, second.script, "--apply-plan", second.planFile], {
    cwd: second.root, encoding: "utf8", timeout: 30000,
  });
  assert.ifError(refused.error);
  assert.equal(fs.readFileSync(swaps, "utf8"), "swapped\n", "precondition: the swap happened");
  assert.equal(refused.status, 1, refused.stdout);
  assert.equal(refused.stdout, "");
  assert.equal(refused.stderr, "[vfa] PLAN_INVALID: Cannot validate the approved export plan.\n");
  assert.deepEqual(snapshot(second.target), before, "nothing written");
  // The same swap one level higher: the directory's parent becomes a link to its moved copy.
  const third = setup(t);
  third.preview(contract.args);
  const grand = path.join(third.root, "grand");
  const nested = path.join(grand, "plans");
  fs.mkdirSync(grand);
  fs.renameSync(path.dirname(third.planFile), nested);
  const grandHook = path.join(third.root, "swap-hook.mjs");
  const grandSwaps = path.join(third.root, "swaps.log");
  fs.writeFileSync(grandHook, `import fs from "node:fs";
const real = fs.lstatSync;
let swapped = false;
fs.lstatSync = function (file, ...rest) {
  const stat = real.call(this, file, ...rest);
  if (!swapped && file === ${JSON.stringify(nested)} && rest[0]?.bigint) {
    swapped = true;
    fs.renameSync(${JSON.stringify(grand)}, ${JSON.stringify(`${grand} moved`)});
    fs.symlinkSync(${JSON.stringify(`${grand} moved`)}, ${JSON.stringify(grand)});
    fs.appendFileSync(${JSON.stringify(grandSwaps)}, "swapped\\n");
  }
  return stat;
};
`);
  const grandBefore = snapshot(third.target);
  const grandRefused = spawnSync(process.execPath, ["--import", pathToFileURL(grandHook).href, third.script, "--apply-plan", path.join(nested, "approved.json")], {
    cwd: third.root, encoding: "utf8", timeout: 30000,
  });
  assert.ifError(grandRefused.error);
  assert.equal(fs.readFileSync(grandSwaps, "utf8"), "swapped\n", "precondition: the grandparent swap happened");
  assert.equal(grandRefused.status, 1, grandRefused.stdout);
  assert.equal(grandRefused.stdout, "");
  assert.equal(grandRefused.stderr, "[vfa] PLAN_INVALID: Cannot validate the approved export plan.\n");
  assert.deepEqual(snapshot(third.target), grandBefore, "nothing written");
});

test("a plan reached through a link whose target climbs with \"..\" out of another link is read where the kernel leads", (t) => {
  if (process.platform === "win32") return t.skip("POSIX-only: Windows applies \"..\" in a relative link target to the text, so links/plans -> \"a/../store\" names the empty decoy links/store, never where links/a leads (Microsoft Learn, Creating Symbolic Links: \"Any dots (..) in this new path replace components that appear before the dots\")");
  // A link whose target climbs with ".." out of another link is followed where the kernel
  // leads: links/plans -> "a/../store" with links/a -> "../elsewhere/deep/dir" reaches
  // elsewhere/deep/store. Applying ".." to the text would name links/store, an empty decoy.
  const contract = contracts.find((item) => item.name === "codex");
  const climbing = setup(t);
  const climbingPlan = climbing.preview(contract.args);
  const links = path.join(climbing.root, "links");
  fs.mkdirSync(path.join(climbing.root, "elsewhere", "deep", "dir"), { recursive: true });
  fs.mkdirSync(path.join(links, "store"), { recursive: true });
  fs.renameSync(path.dirname(climbing.planFile), path.join(climbing.root, "elsewhere", "deep", "store"));
  fs.symlinkSync(path.join("..", "elsewhere", "deep", "dir"), path.join(links, "a"), "dir");
  // The target is spelled as text: path.join would fold "a/.." away before the link exists.
  fs.symlinkSync("a/../store", path.join(links, "plans"), "dir");
  const climbingExpected = expectedFiles(contract, climbing.target);
  const climbed = climbing.run(["--apply-plan", path.join(links, "plans", path.basename(climbing.planFile))]);
  assertSuccess(climbed, climbingPlan, climbingExpected);
  assert.equal(climbed.stderr, "");
  assertFiles(climbing, climbingExpected);
  assert.deepEqual(fs.readdirSync(path.join(links, "store")), [], "the textual spelling is never read or written");
});

test("a plan reached through a relative link several levels above its directory is read, as under macOS /var", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  // macOS: /var -> private/var, and the plan sits in /var/folders/<id>/T/<dir>. Every link
  // in the directory's path is followed, not only one at the directory itself.
  const contract = contracts.find((item) => item.name === "codex");
  const env = setup(t);
  const plan = env.preview(contract.args);
  const real = path.join(env.root, "private/var/folders/xy/T/.tmp");
  fs.mkdirSync(real, { recursive: true });
  fs.renameSync(env.planFile, path.join(real, "approved.json"));
  fs.symlinkSync("private/var", path.join(env.root, "var"), "dir");
  const expected = expectedFiles(contract, env.target);
  const applied = env.run(["--apply-plan", path.join(env.root, "var/folders/xy/T/.tmp/approved.json")]);
  assertSuccess(applied, plan, expected);
  assert.equal(applied.stderr, "");
  assertFiles(env, expected);
});

test("a plan directory link whose target is not UTF-8 is refused, even where a sibling has the lossy spelling", (t) => {
  if (process.platform !== "linux") return t.skip("a filename that is not UTF-8 needs Linux (APFS refuses one)");
  // The link names "plans-<0xff>". Read as UTF-8 text its target becomes "plans-�", which
  // here is a real sibling holding an applicable plan. Only the identity check tells them apart.
  const contract = contracts.find((item) => item.name === "codex");
  const env = setup(t);
  env.preview(contract.args);
  const named = Buffer.concat([Buffer.from("plans-"), Buffer.from([0xff])]);
  try { fs.mkdirSync(Buffer.concat([Buffer.from(env.root + path.sep), named])); } catch (error) {
    if (error.code === "EILSEQ" || error.code === "EINVAL") return t.skip("this filesystem refuses a name that is not valid UTF-8");
    throw error;
  }
  fs.copyFileSync(env.planFile, Buffer.concat([Buffer.from(env.root + path.sep), named, Buffer.from(path.sep + "approved.json")]));
  fs.mkdirSync(path.join(env.root, "plans-�"));
  fs.copyFileSync(env.planFile, path.join(env.root, "plans-�", "approved.json"));
  fs.symlinkSync(named, path.join(env.root, "link"), "dir");
  const refused = rejectedWithoutEffects(env, ["--apply-plan", path.join(env.root, "link", "approved.json")]);
  assert.equal(refused.status, 1);
  assert.equal(refused.stderr, "[vfa] PLAN_INVALID: Cannot validate the approved export plan.\n");
  assert.equal(fs.existsSync(env.target), false, "no plan applied");
});

test("a plan path that names no file in a directory has no location, a Windows share or drive root included", () => {
  // Paths as --apply-plan resolves them. A share's basename is its name, and a \\?\ drive
  // root resolves without its separator, so dirname and basename would name a file inside it.
  for (const [api, given] of [[path.win32, "\\\\server\\share"], [path.win32, "\\\\server\\share\\"],
    [path.win32, "C:\\"], [path.win32, "\\\\?\\C:\\"], [path.posix, "/"]]) {
    assert.equal(planFileLocation(api.resolve(given), api), null, given);
  }
  for (const [api, given, directory, name] of [
    [path.win32, "\\\\server\\share\\approved.json", "\\\\server\\share\\", "approved.json"],
    [path.win32, "\\\\server\\share\\plans\\approved.json", "\\\\server\\share\\plans", "approved.json"],
    [path.win32, "C:\\approved.json", "C:\\", "approved.json"],
    [path.win32, "\\\\?\\C:\\plans\\approved.json", "\\\\?\\C:\\plans", "approved.json"],
    [path.posix, "/approved.json", "/", "approved.json"],
    [path.posix, "/plans/approved.json", "/plans", "approved.json"],
  ]) {
    assert.deepEqual(planFileLocation(api.resolve(given), api), { directory, name }, given);
  }
});

test("a plan file replaced by a FIFO after its check is refused at once, not waited on", (t) => {
  if (process.platform === "win32") return t.skip("named pipes at a file path are a POSIX mkfifo(3) behavior");
  const env = setup(t);
  env.preview();
  // Right after checkPath's lstat of the plan file (the first bigint lstat of that path),
  // move the plan aside and make a FIFO in its place. A blocking open of a FIFO with no
  // writer never returns, so the short timeout turns a hang into a killed child.
  const planFile = path.join(fs.realpathSync(path.dirname(env.planFile)), path.basename(env.planFile));
  const hook = path.join(env.root, "fifo-hook.mjs");
  const swaps = path.join(env.root, "swaps.log");
  fs.writeFileSync(hook, `import { execFileSync } from "node:child_process";
import fs from "node:fs";
const real = fs.lstatSync;
let swapped = false;
fs.lstatSync = function (file, ...rest) {
  const stat = real.call(this, file, ...rest);
  if (!swapped && file === ${JSON.stringify(planFile)} && rest[0]?.bigint) {
    swapped = true;
    fs.renameSync(${JSON.stringify(planFile)}, ${JSON.stringify(`${planFile} aside`)});
    execFileSync("mkfifo", [${JSON.stringify(planFile)}]);
    fs.appendFileSync(${JSON.stringify(swaps)}, "swapped\\n");
  }
  return stat;
};
`);
  const before = snapshot(env.target);
  const refused = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, env.script, "--apply-plan", env.planFile], {
    cwd: env.root, encoding: "utf8", timeout: 10000,
  });
  // Unlinking the FIFO does not open it, so nothing here can wait on it.
  fs.rmSync(planFile, { force: true });
  assert.ifError(refused.error);
  assert.equal(fs.readFileSync(swaps, "utf8"), "swapped\n", "precondition: the FIFO was made");
  assert.equal(refused.status, 1, refused.stdout);
  assert.equal(refused.stdout, "");
  assert.equal(refused.stderr, "[vfa] PLAN_INVALID: Plan identity changed while opening.\n");
  assert.deepEqual(snapshot(env.target), before, "nothing written");
});

test("real failure after one successful write reports uncertain current effects without rollback or invented outcomes", (t) => {
  const env = setup(t);
  const marker = instrument(env, (script, marker) => script.replace("    fs.writeFileSync(descriptor, artifact.content);", `    if (file.kind === "skill") {\n      fs.writeFileSync(descriptor, "partial current write");\n      fs.writeFileSync(${JSON.stringify(marker)}, "actual partial write occurred");\n      throw new Error("PRIVATE FAILURE CONTENT MUST NOT LEAK");\n    }\n    fs.writeFileSync(descriptor, artifact.content);`));
  const plan = env.preview();
  const result = env.run(["--apply-plan", env.planFile]);
  const output = records(result, plan, false);
  assertStarted(marker);
  assert.equal(fs.readFileSync(marker, "utf8"), "actual partial write occurred");
  assert.equal(output.length, 3);
  assert.equal(output[1].file_index, 0);
  assert.equal(output[1].status, "WRITTEN");
  assert.deepEqual(output[2], {
    protocol: "vfa-export/1", plan_digest: plan.digest, seq: 3, type: "apply-summary", status: "FAILED",
    planned: plan.files.length, written: 1, failed_index: 1, unattempted: plan.files.length - 2, uncertain: true, code: "WRITE_FAILED",
  });
  const expected = expectedFiles(contracts.find((item) => item.name === "codex"), env.target);
  assert.deepEqual(fs.readFileSync(plan.files[0].destination.path), expected[plan.files[0].destination.relative].bytes);
  assert.equal(fs.readFileSync(plan.files[1].destination.path, "utf8"), "partial current write");
  for (const file of plan.files.slice(2)) assert.equal(fs.existsSync(file.destination.path), false);
  assert.ok(!result.stdout.includes("PRIVATE FAILURE") && !result.stdout.includes("partial current"));
  // The cause is an unstructured diagnostic: stderr, never the protocol stream (D6).
  assert.equal(result.stderr, "PRIVATE FAILURE CONTENT MUST NOT LEAK\n" +
    "[vfa] WRITE_FAILED: Export apply did not finish with a flushed success summary; effects may be partial.\n");
});

test("a source or destination changed after one write stops further writes with partial effects recorded (R8.9)", (t) => {
  for (const kind of ["source", "destination"]) {
    const env = setup(t);
    const change = kind === "source"
      ? "fs.appendFileSync(path.join(repoRoot, artifacts[index].file.source.path), \"\\n# changed during apply\");"
      : "fs.mkdirSync(path.dirname(artifacts[index].file.destination.path), { recursive: true }); fs.writeFileSync(artifacts[index].file.destination.path, \"written by another process\");";
    const marker = instrument(env, (script, marker) => script.replace("      writeArtifact(artifacts[index], prepareParents);", `      if (index === 1) {\n        ${change}\n        fs.writeFileSync(${JSON.stringify(marker)}, "change executed");\n      }\n      writeArtifact(artifacts[index], prepareParents);`));
    const plan = env.preview();
    assert.ok(plan.files.length > 2, "the fault needs files after the changed one");
    const result = env.run(["--apply-plan", env.planFile]);
    const output = records(result, plan, false);
    assertStarted(marker);
    assert.equal(fs.readFileSync(marker, "utf8"), "change executed");
    assert.equal(output.length, 3);
    assert.equal(output[1].file_index, 0);
    assert.equal(output[1].status, "WRITTEN");
    assert.deepEqual(output[2], {
      protocol: "vfa-export/1", plan_digest: plan.digest, seq: 3, type: "apply-summary", status: "FAILED",
      planned: plan.files.length, written: 1, failed_index: 1, unattempted: plan.files.length - 2, uncertain: true, code: "WRITE_FAILED",
    });
    const expected = expectedFiles(contracts.find((item) => item.name === "codex"), env.target);
    assert.deepEqual(fs.readFileSync(plan.files[0].destination.path), expected[plan.files[0].destination.relative].bytes);
    if (kind === "destination") assert.equal(fs.readFileSync(plan.files[1].destination.path, "utf8"), "written by another process");
    else assert.equal(fs.existsSync(plan.files[1].destination.path), false);
    for (const file of plan.files.slice(2)) assert.equal(fs.existsSync(file.destination.path), false);
    const changed = kind === "source" ? path.join(env.source, plan.files[1].source.path) : plan.files[1].destination.path;
    assert.equal(result.stderr, `${kind === "source" ? "Source" : "Destination"} changed before write: ${changed}\n` +
      "[vfa] WRITE_FAILED: Export apply did not finish with a flushed success summary; effects may be partial.\n");
  }
});

test("per-write original and apply-created parent replacements are rejected, never adopted or recreated", (t) => {
  for (const kind of ["bound replacement", "bound missing", "owned replacement", "external new"]) {
    const env = setup(t);
    const skillParent = path.join(env.target, ".codex/skills");
    if (kind.startsWith("bound")) fs.mkdirSync(skillParent, { recursive: true });
    const marker = instrument(env, (script, marker) => script.replace("      writeArtifact(artifacts[index], prepareParents);", `      if (index === 1) {\n        ${kind === "bound missing" ? `fs.rmdirSync(${JSON.stringify(skillParent)});` : kind === "bound replacement" ? `fs.renameSync(${JSON.stringify(skillParent)}, ${JSON.stringify(skillParent + ".old")}); fs.mkdirSync(${JSON.stringify(skillParent)});` : kind === "owned replacement" ? `const dir = path.dirname(artifacts[0].file.destination.path); fs.renameSync(dir, dir + ".old"); fs.mkdirSync(dir);` : `fs.mkdirSync(${JSON.stringify(skillParent)});`}\n        fs.writeFileSync(${JSON.stringify(marker)}, "parent fault executed");\n      }\n      writeArtifact(artifacts[index], prepareParents);`));
    const plan = env.preview();
    const result = env.run(["--apply-plan", env.planFile]);
    const output = records(result, plan, false);
    assertStarted(marker);
    assert.equal(fs.readFileSync(marker, "utf8"), "parent fault executed");
    assert.equal(output.at(-1).written, 1);
    assert.equal(output.at(-1).failed_index, 1);
    assert.equal(output.at(-1).uncertain, true);
    assert.equal(output.at(-1).code, "WRITE_FAILED");
    assert.equal(fs.existsSync(plan.files[1].destination.path), false);
    if (kind === "bound missing") assert.equal(fs.existsSync(skillParent), false, "a missing bound directory must not be recreated");
  }
});

test("record/cumulative limits and reserved terminal capacity fail preflight before any target effects", (t) => {
  for (const kind of ["record", "cumulative"]) {
    const env = setup(t);
    const marker = instrument(env, (script) => kind === "record" ? script.replace("const MAX_RECORD_BYTES = 64 * 1024;", "const MAX_RECORD_BYTES = 250;") : script.replace("const MAX_PROTOCOL_BYTES = 8 * 1024 * 1024;", "const MAX_PROTOCOL_BYTES = 64 * 1024 + 1;"));
    env.preview();
    const result = rejectedWithoutEffects(env);
    assert.match(result.stderr, /PROTOCOL_LIMIT/);
    assertStarted(marker);
    assert.equal(fs.existsSync(env.target), false);
  }
});

test("closed stdout fails before any target write and handles callback-error-before-error-event safely", async (t) => {
  const env = setup(t);
  const marker = instrument(env, (script) => script.replace("  const output = protocolOutput();", "  const output = protocolOutput(); // copied closed-output fixture"));
  env.preview();
  const { child, completion } = launch(env);
  child.stdout.destroy();
  const result = await completion;
  assertStarted(marker);
  assert.equal(result.status, 1, result.stderr);
  assert.equal(result.signal, null);
  assert.match(result.stderr, /OUTPUT_FAILED/);
  assert.ok(!result.stderr.includes("Unhandled 'error' event"));
  assert.equal(fs.existsSync(env.target), false);
});

test("slow stdout applies backpressure before further effects and resumes to one complete success summary", async (t) => {
  const env = setup(t);
  const extra = path.join(env.source, "skills/aws/alpha/extra");
  fs.mkdirSync(extra);
  for (let index = 0; index < 1800; index += 1) fs.writeFileSync(path.join(extra, `${index}.txt`), "fixed extra fixture bytes\n");
  const marker = instrument(env, (script, marker) => script.replace("function writeArtifact(artifact, prepareParents = null) {", `function writeArtifact(artifact, prepareParents = null) {\n  fs.appendFileSync(${JSON.stringify(marker)}, "write attempted\\n");`));
  const writes = () => (fs.existsSync(marker) ? fs.readFileSync(marker, "utf8").split("\n").length - 1 : 0);
  const plan = env.preview();
  const { child, completion } = launch(env);
  child.stdout.pause();
  t.after(() => { if (child.exitCode === null) child.kill(); });
  // A paused reader lets the pipe fill, and the child cannot finish until it resumes. Resume
  // once the write count has held still a while; resuming early only weakens the test. A
  // child that exits or is killed (launch's guard) ends the wait, and the assertions fail.
  for (let seen = -1, still = 0; still < 8 && child.exitCode === null && child.signalCode === null; await delay(50)) {
    const count = writes();
    still = count > 0 && count === seen ? still + 1 : 0;
    seen = count;
  }
  assertStarted(marker);
  const stalled = writes();
  assert.ok(stalled > 0 && stalled < plan.files.length, `${stalled}/${plan.files.length} writes before drain`);
  let stdout = "";
  child.stdout.on("data", (chunk) => { stdout += chunk; });
  child.stdout.resume();
  const result = { ...await completion, stdout };
  const output = records(result, plan);
  assert.equal(output.length, plan.files.length + 2);
  assert.equal(writes(), plan.files.length);
});

// On Windows, fs.closeSync(process.stdout.fd) does not disconnect Node's stdout (the next
// write still succeeds) and process.stdout.destroy() is a no-op for stdio, so the run injects
// the failure as a write-callback error instead. That reaches the exporter's write-callback
// error path, not a real OS handle failure; the POSIX run still closes the descriptor.
const STDOUT_FAILURE_WIN32 = 'process.stdout.write = (_chunk, _encoding, callback) => { process.nextTick(callback, Object.assign(new Error("injected stdout failure"), { code: "EPIPE" })); return true; };';
test("a terminal stdout failure retains successful file effects but cannot exit zero or imply complete acceptance", (t) => {
  const env = setup(t);
  const marker = instrument(env, (script, marker) => script.replace("    async emit(record) {", `    async emit(record) {\n      if (record.type === "apply-summary") {\n        fs.writeFileSync(${JSON.stringify(marker)}, "terminal output failure executed");\n        ${process.platform === "win32" ? STDOUT_FAILURE_WIN32 : "fs.closeSync(process.stdout.fd);"}\n      }`));
  const plan = env.preview();
  const result = env.run(["--apply-plan", env.planFile]);
  assertStarted(marker);
  assert.equal(fs.readFileSync(marker, "utf8"), "terminal output failure executed");
  assert.equal(result.status, 1);
  assert.match(result.stderr, /OUTPUT_FAILED/);
  const output = result.stdout.trimEnd().split("\n").map((line) => JSON.parse(line));
  assert.equal(output.length, plan.files.length + 1);
  assert.equal(output.filter((item) => item.type === "file-outcome").length, plan.files.length);
  assert.equal(output.some((item) => item.type === "apply-summary"), false);
  assertFiles(env, expectedFiles(contracts.find((item) => item.name === "codex"), env.target));
});


test("fully resigned array platform values cannot bypass strict platform schema or Codex rendering", (t) => {
  for (const platform of ["codex", "claude-code"]) {
    const env = setup(t);
    const plan = env.preview(["--platform", platform, "--agents", "alpha-agent", "--no-skills"]);
    plan.options.platform = [platform];
    plan.options_sha256 = hash(canonical(plan.options));
    for (const file of plan.files) {
      const bytes = fs.readFileSync(path.join(env.source, file.source.path));
      file.transformation = { id: "identity/v1", options: {} };
      file.final.sha256 = hash(bytes);
      file.final.size = bytes.length;
    }
    resign(plan);
    fs.writeFileSync(env.planFile, JSON.stringify(plan));
    rejectedWithoutEffects(env);
  }
});

test("approved plans naming an unknown, repeated or reordered rewrite step fail shape validation", (t) => {
  for (const mutate of [
    (file) => { file.transformation.id = "vfa-export-marker+codex-skill-paths/v1"; },
    (file) => { file.transformation.id = "codex-skill-paths+codex-skill-paths+vfa-export-marker/v1"; },
    (file) => { file.transformation.id = "codex-skill-paths+skill-rewrite+vfa-export-marker/v1"; },
    (file) => { file.transformation.id = "codex-skill-paths+vfa-export-marker/v2"; },
    (file) => { file.transformation.id = "codex-skill-paths+skill-references+vfa-export-marker/v1"; },
    (file) => { delete file.transformation.options.targetRoot; },
    (file) => { file.transformation.options.targetRoot = "relative/root"; },
  ]) {
    const env = setup(t);
    const plan = env.preview(["--platform", "codex", "--agents", "alpha-agent", "--no-skills"]);
    mutate(plan.files[0]);
    fs.writeFileSync(env.planFile, JSON.stringify(resign(plan)));
    // PLAN_INVALID, not PLAN_STALE: the step list is refused before the plan is rebuilt.
    assert.match(rejectedWithoutEffects(env).stderr, /PLAN_INVALID/);
  }
});

test("a harness profile changed after preview makes the approved plan stale", (t) => {
  const env = setup(t);
  const plan = env.preview(["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"]);
  assert.ok(plan.source.inputs.some((input) => input.path === "catalog/harness-profiles.json"));
  const profiles = path.join(env.source, "catalog/harness-profiles.json");
  // Same profiles, different bytes: only the recorded input identity can notice.
  fs.writeFileSync(profiles, fs.readFileSync(profiles, "utf8") + "\n");
  assert.match(rejectedWithoutEffects(env).stderr, /PLAN_STALE/);
});

test("a FIFO harness profile is refused in every mode instead of blocking the export", (t) => {
  if (process.platform === "win32") return t.skip("named pipes at a file path are a POSIX mkfifo(3) behavior");
  const env = setup(t);
  const profiles = path.join(env.source, "catalog/harness-profiles.json");
  env.preview(["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"]);
  fs.rmSync(profiles);
  const made = spawnSync("mkfifo", [profiles]);
  assert.ifError(made.error);
  assert.equal(made.status, 0, String(made.stderr));
  // A blocking read of a FIFO with no writer never returns: the short timeout turns a hang
  // into a killed child, which env.run fails on (ETIMEDOUT, non-null signal).
  const quick = { timeout: 10000 };
  for (const mode of [["--plan-json"], ["--dry-run"], []]) {
    const result = env.run(["--platform", "claude-code", "--agents", "alpha-agent", ...mode, "--repo", env.target], quick);
    assert.equal(result.status, 1, `${mode}: ${result.stdout}`);
    assert.equal(result.stdout, "", String(mode));
    assert.match(result.stderr, /^Refusing to read source: non-regular file .*harness-profiles\.json$/m, String(mode));
    assert.equal(fs.existsSync(env.target), false, String(mode));
  }
  const applied = rejectedWithoutEffects(env, ["--apply-plan", env.planFile], quick);
  assert.match(applied.stderr, /PLAN_INVALID/);
  assert.equal(fs.existsSync(env.target), false);
});

test("an unusable harness profile written after preview is PLAN_INVALID, not a crash at import", (t) => {
  for (const content of ["{ not JSON", '{"harnesses": null}']) {
    const env = setup(t);
    env.preview(["--platform", "claude-code", "--agents", "alpha-agent", "--no-skills"]);
    fs.writeFileSync(path.join(env.source, "catalog/harness-profiles.json"), content);
    const result = rejectedWithoutEffects(env);
    assert.match(result.stderr, /PLAN_INVALID/, content);
    assert.doesNotMatch(result.stderr, /^\s+at /m, `${content}: no stack trace`);
    assert.equal(fs.existsSync(env.target), false, content);
  }
});

test("a legitimate rendered artifact may exceed its source read limit within the renderer budget", (t) => {
  const env = setup(t);
  const limit = 128 * 1024;
  const original = fs.readFileSync(env.script, "utf8");
  assert.ok(Buffer.byteLength(original) < limit, "reduced bound must accommodate exporter input");
  const changed = original.replace("const MAX_FILE_BYTES = 64 * 1024 * 1024;", "const MAX_FILE_BYTES = 128 * 1024;");
  assert.notEqual(changed, original, "copied-script boundary instrumentation must run");
  fs.writeFileSync(env.script, changed);
  const args = ["--platform", "codex", "--agents", "alpha-agent", "--no-skills"];
  const small = env.preview(args);
  const source = path.join(env.source, small.files[0].source.path);
  const line = 'path = "skills/example/alpha/SKILL.md"\n';
  const padding = Buffer.alloc(limit - Buffer.byteLength(line), 32);
  fs.writeFileSync(source, Buffer.concat([Buffer.from(line), padding]));
  fs.chmodSync(source, 0o644);
  const plan = env.preview(args);
  assert.ok(plan.files[0].final.size > limit, "destination rewrite must genuinely cross the source limit");
  // The marker line is the growth here. Under --no-skills no skill is installed, so the
  // [[skills.config]] path keeps its catalog spelling instead of naming an empty directory.
  const expected = {
    ".codex/agents/alpha-agent.toml": {
      bytes: Buffer.concat([
        Buffer.from('# VFA-EXPORT: {"id":"alpha-agent"}\n'),
        Buffer.from(line),
        padding,
      ]),
      mode: winMode(0o644),
    },
  };
  assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
  assertFiles(env, expected);
});

test("an artifact rendered past the source limit can be inspected and re-exported, up to the renderer limit", (t) => {
  const env = setup(t);
  const limit = 128 * 1024;
  const renderLimit = 512 * 1024;
  const original = fs.readFileSync(env.script, "utf8");
  const changed = original
    .replace("const MAX_FILE_BYTES = 64 * 1024 * 1024;", `const MAX_FILE_BYTES = ${limit};`)
    .replace("const MAX_RENDER_BYTES = 256 * 1024 * 1024;", `const MAX_RENDER_BYTES = ${renderLimit};`);
  assert.equal((changed.match(/^const MAX_(FILE|RENDER)_BYTES = \d+;$/gm) ?? []).length, 2, "both bounds instrumented");
  fs.writeFileSync(env.script, changed);
  const args = ["--platform", "codex", "--agents", "alpha-agent", "--no-skills"];
  const source = path.join(env.source, env.preview(args).files[0].source.path);
  const line = 'path = "skills/example/alpha/SKILL.md"\n';
  const body = Buffer.concat([Buffer.from(line), Buffer.alloc(limit - Buffer.byteLength(line), 32)]);
  fs.writeFileSync(source, body);
  fs.chmodSync(source, 0o644);
  const expected = {
    ".codex/agents/alpha-agent.toml": {
      bytes: Buffer.concat([Buffer.from('# VFA-EXPORT: {"id":"alpha-agent"}\n'), body]),
      mode: winMode(0o644),
    },
  };
  const first = env.preview(args);
  assertSuccess(env.run(["--apply-plan", env.planFile]), first, expected);
  const destination = path.join(env.target, ".codex/agents/alpha-agent.toml");
  // Read the output rather than stat it: the test rewrites this path below, and a stat-then-write
  // pair on one path is what CodeQL's js/file-system-race query flags.
  assert.ok(fs.readFileSync(destination).length > limit, "the exporter's own output exceeds the source limit");
  // Without --force the existing output is a conflict, not a size refusal.
  const blocked = env.run([...args, "--repo", env.target, "--plan-json"]);
  assert.equal(blocked.status, 1, blocked.stderr);
  assert.equal(JSON.parse(blocked.stdout).confirmable, false);
  assert.doesNotMatch(blocked.stderr, /PLAN_LIMIT/);
  // With --force the exporter overwrites its own output.
  const again = env.preview([...args, "--force"]);
  assert.equal(again.files[0].destination.exists, true);
  assertSuccess(env.run(["--apply-plan", env.planFile]), again, expected);
  assertFiles(env, expected);
  // A destination beyond what the renderer may produce is still refused unread.
  fs.writeFileSync(destination, Buffer.alloc(renderLimit + 1, 32));
  const oversized = env.run([...args, "--force", "--repo", env.target, "--plan-json"]);
  assert.equal(oversized.status, 1, oversized.stdout);
  assert.equal(oversized.stdout, "");
  assert.match(oversized.stderr, /PLAN_LIMIT: destination file exceeds 256 MiB: .*alpha-agent\.toml/);
});

// Node 18.7 and later fill bigint stats from a BigInt64Array, so a filesystem that hands
// out ids at or above 2^63 has lstat/fstat report them negative. highIds() replays that for
// every stat the exporter makes: its hook sets the top bit of each bigint device and inode,
// as such a filesystem would, and the returned runner starts the exporter under it.
function highIds(env) {
  const hook = path.join(env.root, "high-id-hook.mjs");
  fs.writeFileSync(hook, `import fs from "node:fs";
const high = (value) => BigInt.asIntN(64, value | (1n << 63n));
for (const name of ["lstatSync", "fstatSync", "statSync"]) {
  const real = fs[name];
  fs[name] = function (target, options, ...rest) {
    const stat = real.call(this, target, options, ...rest);
    if (!options?.bigint || !stat) return stat;
    const copy = Object.create(Object.getPrototypeOf(stat), Object.getOwnPropertyDescriptors(stat));
    copy.dev = high(stat.dev);
    copy.ino = high(stat.ino);
    return copy;
  };
}
`);
  return (args) => {
    const result = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, env.script, ...args], {
      cwd: env.root, encoding: "utf8", timeout: 30000, maxBuffer: 10 * 1024 * 1024,
    });
    assert.ifError(result.error);
    assert.equal(result.signal, null, result.stderr);
    return result;
  };
}
function identitiesIn(plan) {
  const found = [];
  (function collect(value) {
    if (Array.isArray(value)) value.forEach(collect);
    else if (value && typeof value === "object") {
      if ("inode" in value) found.push(value);
      Object.values(value).forEach(collect);
    }
  })(plan);
  return found;
}
function assertHighIds(plan) {
  for (const { device, inode } of identitiesIn(plan)) {
    for (const id of [device, inode]) {
      assert.match(id, /^\d+$/);
      assert.ok(BigInt(id) >= 1n << 63n && BigInt(id) < 1n << 64n, id);
    }
  }
}

test("device and inode numbers at or above 2^63 are planned as unsigned ids and the plan applies", (t) => {
  const env = setup(t);
  const hooked = highIds(env);
  const contract = contracts.find((item) => item.name === "codex");
  const expected = expectedFiles(contract, env.target);
  function plan(args) {
    const result = hooked([...args, "--repo", env.target, "--plan-json"]);
    assert.equal(result.status, 0, result.stderr);
    fs.writeFileSync(env.planFile, result.stdout, { mode: 0o600 });
    const approved = JSON.parse(result.stdout);
    assert.equal(approved.confirmable, true);
    return approved;
  }
  // Create: the hook reached the exporter, and the plan holds the unsigned value of what it reported.
  const created = plan(contract.args);
  const anchor = fs.lstatSync(created.destination.anchor.path, { bigint: true });
  assert.equal(created.destination.anchor.identity.device, String(BigInt.asUintN(64, anchor.dev | (1n << 63n))));
  assert.equal(created.destination.anchor.identity.inode, String(BigInt.asUintN(64, anchor.ino | (1n << 63n))));
  assert.ok(identitiesIn(created).length >= 3, "the plan binds source, anchor and parent identities");
  assertHighIds(created);
  assertSuccess(hooked(["--apply-plan", env.planFile]), created, expected);
  assertFiles(env, expected);
  // Overwrite: the existing root and destinations are bound and rechecked with high ids too.
  const overwritten = plan([...contract.args, "--force"]);
  assert.ok(overwritten.files.every((file) => file.action === "overwrite"));
  assert.notEqual(overwritten.destination.identity, null);
  assert.ok(overwritten.files.every((file) => file.destination.identity !== null));
  assertHighIds(overwritten);
  assertSuccess(hooked(["--apply-plan", env.planFile]), overwritten, expected);
  assertFiles(env, expected);
  // The validators stay strict: the signed spelling Node reports is not a plan identity, in a
  // directory identity or a file identity. The re-signed digest is the exporter's own, so each
  // probe reaches the shape check rather than stopping at a digest mismatch.
  assert.equal(resign(structuredClone(overwritten)).digest, overwritten.digest);
  for (const pick of [
    (p) => p.destination.anchor.identity, (p) => p.destination.identity,
    (p) => p.files[0].source.identity, (p) => p.files[0].destination.identity,
  ]) {
    for (const field of ["device", "inode"]) {
      const signed = structuredClone(overwritten);
      pick(signed)[field] = String(BigInt.asIntN(64, BigInt(pick(signed)[field])));
      assert.match(pick(signed)[field], /^-\d+$/);
      fs.writeFileSync(env.planFile, JSON.stringify(resign(signed)));
      assert.match(rejectedWithoutEffects(env).stderr, /PLAN_INVALID: Invalid export plan shape/, field);
    }
  }
});

test("an approved plan whose requested root is not absolute is PLAN_INVALID, even where it would resolve to the root", (t) => {
  // --apply-plan resolves destination.requested again, and a relative spelling resolves
  // against the applying process's working directory, not the one the plan was made in.
  // From the exporter's working directory here it names the planned root, so the plan
  // would otherwise rebuild identically and apply: only the shape check refuses it.
  const env = setup(t);
  const approved = env.preview();
  const relative = path.relative(env.root, env.target);
  assert.equal(path.isAbsolute(relative), false);
  assert.equal(path.resolve(env.root, relative), approved.destination.requested);
  approved.destination.requested = relative;
  fs.writeFileSync(env.planFile, JSON.stringify(resign(approved)));
  assert.equal(rejectedWithoutEffects(env).stderr, "[vfa] PLAN_INVALID: Invalid export plan shape.\n");
});

test("the source/destination alias check still fires for device and inode numbers at or above 2^63", (t) => {
  // Exporting a package into itself, where an adapter path is its own destination, makes the
  // destination the source file: the plan must refuse it, keyed on the serialized ids.
  const env = setup(t);
  // The exporter reads an agent's variants from its metadata.json; the catalog says the same.
  const metadata = path.join(env.source, "agents/aws/alpha-agent/metadata.json");
  const agent = JSON.parse(fs.readFileSync(metadata, "utf8"));
  agent.harness_variants.codex = ".codex/agents/alpha-agent.toml";
  fs.writeFileSync(metadata, JSON.stringify(agent));
  const catalog = path.join(env.source, "catalog/agents.json");
  const agents = JSON.parse(fs.readFileSync(catalog, "utf8"));
  agents.find((item) => item.id === "alpha-agent").harness_variants.codex = ".codex/agents/alpha-agent.toml";
  fs.writeFileSync(catalog, JSON.stringify(agents));
  const aliased = path.join(env.source, ".codex/agents/alpha-agent.toml");
  fs.mkdirSync(path.dirname(aliased), { recursive: true });
  fs.copyFileSync(path.join(env.source, "agents/aws/alpha-agent/codex.toml"), aliased);
  const before = fs.readFileSync(aliased);
  const args = ["--platform", "codex", "--agents", "alpha-agent", "--no-skills", "--force", "--repo", env.source, "--plan-json"];
  for (const run of [env.run, highIds(env)]) {
    const result = run(args);
    assert.equal(result.status, 1, result.stdout);
    assert.equal(result.stdout, "");
    assert.match(result.stderr, /Destination collision through an aliased file: .*alpha-agent\.toml/);
    assert.deepEqual(fs.readFileSync(aliased), before);
  }
});

// ── Legacy-mode parity with develop: resolved root and recorded modes ────────

// Node arguments that run a child exporter under another umask without a shell: a module
// given as a data: URL and preloaded with --import sets it before the exporter's first line
// runs, and nothing is written to disk.
function umaskPreload(mask) {
  assert.match(mask, /^[0-7]{3}$/, "an octal umask");
  return ["--import", `data:text/javascript,process.umask(0o${mask})`];
}
function previewWithUmask(env, args, mask) {
  const result = spawnSync(process.execPath, [...umaskPreload(mask), env.script, ...args, "--plan-json"], {
    cwd: env.root, encoding: "utf8", timeout: 30000, maxBuffer: 10 * 1024 * 1024,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  fs.writeFileSync(env.planFile, result.stdout, { mode: 0o600 });
  return JSON.parse(result.stdout);
}

test("apply re-resolves --repo: a link re-pointed after preview is PLAN_STALE and writes in neither directory", (t) => {
  if (!symlinkCapability) return t.skip(NO_SYMLINK);
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const first = path.join(env.consumer, "first real");
  const second = path.join(env.consumer, "second real");
  fs.mkdirSync(first);
  fs.mkdirSync(second);
  const link = path.join(env.consumer, "link");
  fs.symlinkSync(first, link, "dir");
  const previewed = env.run([...contract.args, "--repo", link, "--plan-json"]);
  assert.equal(previewed.status, 0, previewed.stderr);
  fs.writeFileSync(env.planFile, previewed.stdout, { mode: 0o600 });
  const plan = JSON.parse(previewed.stdout);
  assert.equal(plan.destination.root, first);
  assert.equal(plan.destination.requested, link);
  fs.unlinkSync(link);
  fs.symlinkSync(second, link, "dir");
  const result = env.run(["--apply-plan", env.planFile]);
  assert.equal(result.status, 1, result.stdout);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /PLAN_STALE/);
  assert.deepEqual(fs.readdirSync(first), []);
  assert.deepEqual(fs.readdirSync(second), []);
  // Control: the same approved plan applies once the link leads where it did.
  fs.unlinkSync(link);
  fs.symlinkSync(first, link, "dir");
  const expected = expectedFiles(contract, first);
  assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
  const files = Object.fromEntries(Object.entries(snapshot(first)).filter(([, value]) => !value.directory));
  assert.deepEqual(Object.keys(files).sort(), Object.keys(expected).sort());
  for (const [relative, value] of Object.entries(expected)) assert.equal(files[relative].base64, value.bytes.toString("base64"), relative);
  assert.deepEqual(fs.readdirSync(second), []);
});

test("apply writes the agent mode the plan recorded, whatever its own umask", (t) => {
  if (process.platform === "win32") return t.skip("umask and POSIX permission bits");
  const contract = contracts.find((item) => item.name === "codex");
  for (const [previewMask, applyMask, mode] of [["022", "077", 0o644], ["077", "022", 0o600]]) {
    const env = setup(t);
    const plan = previewWithUmask(env, [...contract.args, "--repo", env.target], previewMask);
    assert.equal(plan.files.find((file) => file.kind === "agent").final.mode, mode, `preview under ${previewMask}`);
    const expected = expectedFiles(contract, env.target);
    expected[".codex/agents/alpha-agent.toml"].mode = mode;
    const result = spawnSync(process.execPath, [...umaskPreload(applyMask), env.script, "--apply-plan", env.planFile], {
      cwd: env.root, encoding: "utf8", timeout: 30000,
    });
    assertSuccess(result, plan, expected);
    assertFiles(env, expected);
  }
  // A recorded create mode must be one a umask can produce, shared by every new agent
  // file. A bad mode is set on both of Kiro's new agent files, so the shared-mode check
  // passes and only the bound can refuse it; the control re-signs a mode a umask produces.
  const kiro = contracts.find((item) => item.name === "kiro");
  for (const [modes, refusal] of [
    [[0o755, 0o755], "A new agent file's create mode must be within 0o666."],
    [[0o1666, 0o1666], "A new agent file's create mode must be within 0o666."],
    [[0o644, 0o600], "New agent files must share one create mode."],
    [[0o600, 0o600], null],
  ]) {
    const env = setup(t);
    const plan = env.preview(kiro.args);
    const creates = plan.files.filter((file) => file.kind === "agent" && file.action === "create");
    assert.equal(creates.length, 2, "Kiro writes two agent files");
    for (const [index, file] of creates.entries()) file.final.mode = modes[index];
    fs.writeFileSync(env.planFile, JSON.stringify(resign(plan)));
    if (refusal) {
      assert.equal(rejectedWithoutEffects(env).stderr, `[vfa] PLAN_INVALID: ${refusal}\n`, modes.map((mode) => mode.toString(8)).join(" "));
      continue;
    }
    const expected = expectedFiles(kiro, env.target);
    for (const file of creates) expected[file.destination.relative].mode = 0o600;
    assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
    assertFiles(env, expected);
  }
});

test("an overwritten agent file keeps its permission and sticky bits but never setuid or setgid", (t) => {
  if (process.platform === "win32") return t.skip("POSIX permission bits");
  const contract = contracts.find((item) => item.name === "no-skills");
  const relative = ".claude/agents/alpha-agent.md";
  // develop's unprivileged O_TRUNC write dropped setuid, and setgid with group-execute, and
  // kept the sticky bit; the plan records that as the existing mode & 0o1777, the bound
  // the plan validator and the Rust engine accept, and the written file must end with
  // exactly that mode. A write leaves setgid without group-execute (2644) in place, and a
  // privileged runner's write leaves setuid and setgid too, so those files need the chmod
  // that compares every 0o7777 bit with the recorded mode.
  let kept = 0;
  for (const [start, recorded] of [[0o7755, 0o1755], [0o2644, 0o644], [0o4755, 0o755]]) {
    const env = setup(t);
    const agent = path.join(env.target, relative);
    const legacy = (extra = []) => env.run([...contract.args, ...extra, "--repo", env.target]);
    assert.equal(legacy().status, 0);
    const label = start.toString(8);
    const setSpecialBits = () => {
      try { fs.chmodSync(agent, start); } catch (error) { if (error.code === "EFTYPE") return false; throw error; }
      // Read back through a descriptor: a stat of a path rewritten later is what CodeQL's
      // js/file-system-race query flags.
      return Number(readOpenedFile(agent).stat.mode & 0o7777n) === start;
    };
    if (!setSpecialBits()) continue;
    kept += 1;
    const plan = env.preview([...contract.args, "--force"]);
    assert.deepEqual(plan.files.map((file) => [file.kind, file.action, file.final.mode]), [["agent", "overwrite", recorded]], label);
    const expected = expectedFiles(contract, env.target);
    expected[relative].mode = recorded;
    assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
    assertFiles(env, expected);
    assert.ok(setSpecialBits(), label);
    const result = legacy(["--force"]);
    assert.equal(result.status, 0, result.stderr);
    assertFiles(env, expected);
  }
  if (kept === 0) return t.skip("this platform keeps no setuid, setgid or sticky bit on a regular file");
});

test("an overwrite of a file the runner may write but does not own needs no chmod, as develop's write needed none", (t) => {
  if (process.platform === "win32") return t.skip("POSIX ownership and permission bits");
  // fchmod needs the file's owner. A preloaded hook makes every chmod call fail as it fails
  // for a non-owner, and logs the attempt; as root on Linux, setpriv (util-linux) also drops,
  // from the bounding and inheritable sets, the capabilities that let root chmod or write
  // any file, and the file really belongs to another user. Either way the exporter runs as
  // an ordinary member of the file's group.
  const runners = [["fchmod refused", (env) => {
    const hook = path.join(env.root, "fchmod-hook.mjs");
    fs.writeFileSync(hook, `import fs from "node:fs";
fs.fchmodSync = fs.chmodSync = fs.lchmodSync = () => {
  fs.appendFileSync(${JSON.stringify(path.join(env.root, "fchmod.log"))}, "fchmod\\n");
  throw Object.assign(new Error("EPERM: operation not permitted, fchmod"), { code: "EPERM", syscall: "fchmod" });
};
`);
    return [process.execPath, "--import", pathToFileURL(hook).href];
  }]];
  const drop = "-dac_override,-dac_read_search,-fowner";
  const restricted = ["setpriv", `--bounding-set=${drop}`, `--inh-caps=${drop}`, "--"];
  // Bits 1-3 of CapEff: the runner holds none of the three, whatever this host passes on.
  const effective = process.platform === "linux" && process.getuid() === 0
    ? spawnSync(restricted[0], [...restricted.slice(1), "grep", "^CapEff:", "/proc/self/status"], { encoding: "utf8" }) : null;
  if (effective?.status === 0 && (BigInt(`0x${effective.stdout.split(/\s+/)[1]}`) & 0xen) === 0n) {
    runners.push(["another owner", () => [...restricted, process.execPath]]);
  }
  const contract = contracts.find((item) => item.name === "claude");
  const relative = ".claude/agents/alpha-agent.md";
  for (const [name, prefix] of runners) {
    const env = setup(t);
    const command = prefix(env);
    const run = (args) => {
      const result = spawnSync(command[0], [...command.slice(1), env.script, ...args], { cwd: env.root, encoding: "utf8", timeout: 30000 });
      assert.ifError(result.error);
      return result;
    };
    const agent = path.join(env.target, relative);
    assert.equal(env.run([...contract.args, "--repo", env.target]).status, 0);
    // A teammate's group-writable export: the runner may write the file but not chmod it.
    const handOver = () => {
      fs.writeFileSync(agent, "stale bytes\n");
      if (name === "another owner") fs.chownSync(agent, 65534, process.getgid());
      fs.chmodSync(agent, 0o664);
    };
    const expected = expectedFiles(contract, env.target);
    expected[relative].mode = 0o664;
    const assertOverwritten = () => {
      assertFiles(env, expected);
      if (name === "another owner") assert.equal(Number(readOpenedFile(agent).stat.uid), 65534);
      else assert.equal(fs.existsSync(path.join(env.root, "fchmod.log")), false, "no fchmod was attempted");
    };
    handOver();
    const result = run([...contract.args, "--force", "--repo", env.target]);
    assert.equal(result.status, 0, `${name}: ${result.stderr}`);
    assert.equal(result.stdout, contract.stdout, name);
    assert.equal(result.stderr, contract.stderr, name);
    assertOverwritten();
    // --apply-plan writes through the same code.
    handOver();
    const plan = env.preview([...contract.args, "--force"]);
    assert.equal(plan.files.find((file) => file.destination.relative === relative).final.mode, 0o664);
    assertSuccess(run(["--apply-plan", env.planFile]), plan, expected);
    assertOverwritten();
    // D6: where the write leaves setgid without group-execute, removing it is an fchmod, which
    // a runner that does not own the file cannot make: it writes the new bytes, keeps the bit
    // and stops with a raw EPERM, where develop wrote everything and exited 0.
    handOver();
    fs.chmodSync(agent, 0o2664);
    if (Number(readOpenedFile(agent).stat.mode & 0o7777n) !== 0o2664) {
      t.diagnostic(`${name}: chmod 2664 did not keep setgid here, so the D6 EPERM case did not run`);
      continue;
    }
    const refused = run([...contract.args, "--force", "--repo", env.target]);
    assert.equal(refused.status, 1, `${name}: ${refused.stdout}`);
    assert.match(refused.stderr, /EPERM: operation not permitted, fchmod/, name);
    const kept = readOpenedFile(agent);
    assert.equal(kept.bytes.toString("base64"), expected[relative].bytes.toString("base64"), name);
    assert.equal(Number(kept.stat.mode & 0o7777n), 0o2664, name);
  }
});

// Every existing ancestor of a planned destination, each once: the filesystem root down to
// the first missing component, worked out here from the filesystem, not from the plan.
function existingAncestors(destinations) {
  const found = new Set();
  for (const destination of destinations) {
    const chain = [];
    for (let directory = path.dirname(destination); ; directory = path.dirname(directory)) {
      chain.unshift(directory);
      if (path.dirname(directory) === directory) break;
    }
    for (const directory of chain) {
      if (!fs.existsSync(directory)) break;
      found.add(directory);
    }
  }
  return found;
}
function assertDirectoryTable(plan) {
  const table = plan.destination.directories;
  const paths = table.map((entry) => entry.path);
  for (const [index, entry] of table.entries()) {
    assert.deepEqual(Object.keys(entry).sort(), ["identity", "path"]);
    if (index > 0) assert.ok(paths[index - 1] < entry.path, `strictly ascending: ${paths[index - 1]} < ${entry.path}`);
    const parent = path.dirname(entry.path);
    assert.ok(parent === entry.path || paths.includes(parent), `ancestor-closed: ${entry.path}`);
    const stat = fs.lstatSync(entry.path, { bigint: true });
    assert.deepEqual(entry.identity, {
      device: String(BigInt.asUintN(64, stat.dev)), inode: String(BigInt.asUintN(64, stat.ino)),
      type: "directory", mode: Number(stat.mode & 0o7777n),
    });
  }
  assert.deepEqual(new Set(paths), existingAncestors(plan.files.map((file) => file.destination.path)));
  assert.equal(new Set(paths).size, paths.length);
  for (const file of plan.files) assert.deepEqual(Object.keys(file.destination).sort(), ["exists", "identity", "path", "relative", "sha256"]);
}

test("a refresh plan binds each existing destination directory once, sorted and ancestor-closed, and applies", (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const expected = expectedFiles(contract, env.target);
  // Two skill directories whose traversal order differs from the required code-unit order:
  // "references-x" sorts between "references" and "references/nested" ("-" < "/"), and an
  // uppercase "Zeta" sorts before every lowercase sibling (locale order puts it last).
  for (const directory of ["references-x", "Zeta"]) {
    const file = path.join(env.source, "skills/aws/alpha", directory, "extra.md");
    fs.mkdirSync(path.dirname(file));
    fs.writeFileSync(file, `${directory}\n`);
    fs.chmodSync(file, 0o644);
    expected[`.codex/skills/alpha/${directory}/extra.md`] = { bytes: Buffer.from(`${directory}\n`), mode: winMode(0o644) };
  }
  // Fresh: only the ancestors that exist are bound, down to the consumer directory.
  const fresh = env.preview(contract.args);
  assertDirectoryTable(fresh);
  assert.equal(fresh.destination.directories.at(-1).path, env.consumer);
  assertSuccess(env.run(["--apply-plan", env.planFile]), fresh, expected);
  // Refresh: every destination parent exists, and files share them.
  const refresh = env.preview([...contract.args, "--force"]);
  assert.equal(refresh.confirmable, true);
  assert.ok(refresh.files.every((file) => file.action === "overwrite"));
  assertDirectoryTable(refresh);
  const chains = refresh.files.reduce((sum, file) => sum + existingAncestors([file.destination.path]).size, 0);
  assert.ok(refresh.destination.directories.length < chains, `${refresh.destination.directories.length} bindings, not files x depth (${chains})`);
  for (const shared of [env.target, path.join(env.target, ".codex/skills"), path.join(env.target, ".codex/skills/alpha")]) {
    assert.equal(refresh.destination.directories.filter((entry) => entry.path === shared).length, 1, shared);
  }
  const alpha = path.join(env.target, ".codex/skills/alpha");
  assert.deepEqual(refresh.destination.directories.map((entry) => entry.path).filter((directory) => path.dirname(directory) === alpha || path.dirname(path.dirname(directory)) === alpha),
    ["Zeta", "references", "references-x", "references/nested", "scripts"].map((name) => path.join(alpha, name)));
  assertSuccess(env.run(["--apply-plan", env.planFile]), refresh, expected);
  assertFiles(env, expected);
});

test("re-signed plans with a malformed directory table fail shape validation before effects", (t) => {
  const contract = contracts.find((item) => item.name === "codex");
  const middle = (p) => p.destination.directories.findIndex((entry) => entry.path === path.join(p.destination.root, ".codex"));
  // Add an entry beside a bound directory, with that directory's identity, in table order.
  const addBeside = (p, bound, name) => {
    const entry = p.destination.directories.find((item) => item.path === bound);
    p.destination.directories.push({ path: path.join(bound, name), identity: structuredClone(entry.identity) });
    p.destination.directories.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  };
  for (const [name, mutate] of [
    ["absent", (p) => { delete p.destination.directories; }],
    ["not an array", (p) => { p.destination.directories = null; }],
    ["empty", (p) => { p.destination.directories = []; }],
    ["duplicate", (p) => { const at = middle(p); p.destination.directories.splice(at, 0, structuredClone(p.destination.directories[at])); }],
    ["swapped", (p) => { const d = p.destination.directories; const at = middle(p); [d[at], d[at + 1]] = [d[at + 1], d[at]]; }],
    ["relative", (p) => { const d = p.destination.directories; d.at(-1).path = path.relative(path.parse(d.at(-1).path).root, d.at(-1).path); }],
    ["trailing separator", (p) => { const d = p.destination.directories; d.at(-1).path += path.sep; }],
    ["dot-dot segment", (p) => { const entry = p.destination.directories[middle(p)]; entry.path = [entry.path, "agents", ".."].join(path.sep); }],
    ["middle ancestor removed", (p) => { p.destination.directories.splice(middle(p), 1); }],
    ["filesystem root removed", (p) => { p.destination.directories.shift(); }],
    ["unrelated directory", (p, env) => {
      const stat = fs.lstatSync(env.source, { bigint: true });
      p.destination.directories.push({ path: env.source, identity: { device: String(BigInt.asUintN(64, stat.dev)), inode: String(BigInt.asUintN(64, stat.ino)), type: "directory", mode: Number(stat.mode & 0o7777n) } });
      p.destination.directories.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
    }],
    // An entry is a destination's parent or a whole-component ancestor of one. "<target>/.cod"
    // spells the start of "<target>/.codex" but is no ancestor of it, and "<root>/aside" sorts
    // before every destination parent below "<root>/consumer Ω" but is an ancestor of none.
    ["string prefix of a parent", (p) => { addBeside(p, p.destination.root, ".cod"); }],
    // A bound parent spelled again with a trailing separator: only the normalization check
    // refuses it as a shape error (path.join keeps the separator).
    ["trailing separator on a parent", (p) => { addBeside(p, p.destination.root, ".codex" + path.sep); }],
    ["unrelated directory before every parent", (p, env) => { addBeside(p, env.root, "aside"); }],
    ["file identity", (p) => { p.destination.directories[middle(p)].identity.type = "file"; }],
    ["parent_chain re-added", (p) => { p.files[0].destination.parent_chain = p.destination.directories.filter((entry) => p.files[0].destination.path.startsWith(entry.path)); }],
    ["extra entry field", (p) => { p.destination.directories[middle(p)].note = "extra"; }],
    ["entry path not a string", (p) => { p.destination.directories[middle(p)].path = 5; }],
    // Every other check passes for a relative destination that shares its parent with an
    // absolute one; only the filesystem-root binding refuses it.
    ["relative destination", (p) => {
      const parents = p.files.map((file) => path.dirname(file.destination.path));
      const file = p.files[parents.findIndex((parent, index) => parents.indexOf(parent) !== index)];
      file.destination.path = path.relative(path.parse(file.destination.path).root, file.destination.path);
    }],
  ]) {
    const env = setup(t);
    // A refresh plan, so the table holds directories below the target root.
    env.preview(contract.args);
    assert.equal(env.run(["--apply-plan", env.planFile]).status, 0);
    const plan = env.preview([...contract.args, "--force"]);
    assert.equal(plan.confirmable, true);
    mutate(plan, env);
    fs.writeFileSync(env.planFile, JSON.stringify(resign(plan)));
    assert.match(rejectedWithoutEffects(env).stderr, /PLAN_INVALID: Invalid export plan shape/, name);
  }
});

test("a re-signed destination path 20,000 levels deep is refused before effects without exhausting the heap", (t) => {
  const contract = contracts.find((item) => item.name === "codex");
  const env = setup(t);
  const plan = env.preview(contract.args);
  assert.equal(plan.confirmable, true);
  // About 40 KB of path. Building each of its ancestors as a string, as a relevance check
  // could, needs gigabytes; the 256 MB heap makes such a check fail fast instead of slowly.
  plan.files[0].destination.path = path.join(path.parse(env.target).root, "a/".repeat(20000) + "x.md");
  fs.writeFileSync(env.planFile, JSON.stringify(resign(plan)));
  const result = rejectedWithoutEffects(env, undefined, { env: { ...process.env, NODE_OPTIONS: "--max-old-space-size=256" } });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /^\[vfa\] PLAN_STALE: /);
});

test("a re-signed root 20,000 levels deep is refused before effects without exhausting the heap", (t) => {
  const contract = contracts.find((item) => item.name === "codex");
  const env = setup(t);
  const plan = env.preview(contract.args);
  assert.equal(plan.confirmable, true);
  // The re-plan builds every destination below the requested root and binds its existing
  // ancestors, stopping at the first missing one. Building each ancestor's string before
  // that stop, as a full list of a destination's ancestors does, needs gigabytes here.
  plan.destination.requested = path.join(env.consumer, "a/".repeat(20000) + "x");
  fs.writeFileSync(env.planFile, JSON.stringify(resign(plan)));
  const result = rejectedWithoutEffects(env, undefined, { env: { ...process.env, NODE_OPTIONS: "--max-old-space-size=256" } });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /^\[vfa\] PLAN_STALE: /);
  assert.deepEqual(fs.readdirSync(env.consumer), [], "nothing created below the requested root's existing prefix");
});

test("the directory table inspects each destination ancestor once however many files share it", (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  env.preview(contract.args);
  assert.equal(env.run(["--apply-plan", env.planFile]).status, 0);
  const marker = instrument(env, (script, marker) => script.replace("      try { binding = directoryIdentity(fs.lstatSync(directory, { bigint: true })); }",
    `      fs.appendFileSync(${JSON.stringify(marker)}, directory + "\\n");\n      try { binding = directoryIdentity(fs.lstatSync(directory, { bigint: true })); }`));
  const plan = env.preview([...contract.args, "--force"]);
  assert.equal(plan.confirmable, true);
  const inspected = fs.readFileSync(marker, "utf8").trimEnd().split("\n");
  assert.equal(new Set(inspected).size, inspected.length, "each directory inspected once");
  assert.deepEqual(inspected.sort(), plan.destination.directories.map((entry) => entry.path));
});

test("the directory table stops at a destination's first missing component", (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const marker = instrument(env, (script, marker) => script.replace("      try { binding = directoryIdentity(fs.lstatSync(directory, { bigint: true })); }",
    `      fs.appendFileSync(${JSON.stringify(marker)}, directory + "\\n");\n      try { binding = directoryIdentity(fs.lstatSync(directory, { bigint: true })); }`));
  // A fresh plan: every destination is below the target root, which does not exist yet.
  const plan = env.preview(contract.args);
  assert.equal(plan.confirmable, true);
  assert.equal(plan.destination.directories.at(-1).path, env.consumer);
  const inspected = fs.readFileSync(marker, "utf8").trimEnd().split("\n");
  assert.deepEqual(inspected.sort(), [...plan.destination.directories.map((entry) => entry.path), env.target].sort());
});

test("a destination ancestor replaced by a file before its binding is refused, with no plan", (t) => {
  const env = setup(t);
  const args = ["--platform", "codex", "--agents", "alpha-agent", "--no-skills"];
  // One destination, so nothing planned after the replacement walks the replaced directory.
  assert.equal(env.preview(args).files.length, 1);
  const marker = instrument(env, (script, marker) => script.replace("    bindDirectories(dest, directoryMemo);",
    `    fs.rmdirSync(${JSON.stringify(env.consumer)});\n    fs.writeFileSync(${JSON.stringify(env.consumer)}, "a file now");\n    fs.writeFileSync(${JSON.stringify(marker)}, "ancestor replaced");\n    bindDirectories(dest, directoryMemo);`));
  const result = env.run([...args, "--repo", env.target, "--plan-json"]);
  assert.equal(fs.readFileSync(marker, "utf8"), "ancestor replaced");
  assert.equal(result.status, 1, result.stderr);
  assert.equal(result.stdout, "");
  assert.equal(result.stderr, "[vfa] PLAN_STALE: A destination parent is not a regular directory.\n");
});

test("a directory several destinations share, replaced after preview, stales the plan before any write", (t) => {
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  env.preview(contract.args);
  assert.equal(env.run(["--apply-plan", env.planFile]).status, 0);
  const shared = path.join(env.target, ".codex/skills/alpha");
  const plan = env.preview([...contract.args, "--force"]);
  assert.ok(plan.files.filter((file) => path.dirname(file.destination.path) === shared).length > 1, "several files share the directory");
  assert.equal(plan.destination.directories.filter((entry) => entry.path === shared).length, 1, "bound once");
  const moved = path.join(env.consumer, "moved-alpha");
  fs.renameSync(shared, moved);
  fs.mkdirSync(shared);
  for (const name of fs.readdirSync(moved)) fs.renameSync(path.join(moved, name), path.join(shared, name));
  fs.chmodSync(shared, fs.lstatSync(moved).mode & 0o7777);
  fs.rmdirSync(moved);
  assert.match(rejectedWithoutEffects(env).stderr, /PLAN_STALE/);
});

// On POSIX a backslash is an ordinary filename character, so the planner and the validator
// must both read a component holding one as one name.
test("a missing destination component with a backslash plans confirmable and applies under its literal name", (t) => {
  if (process.platform === "win32") return t.skip("a backslash separates path components on Windows");
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const target = path.join(env.consumer, "missing\\suffix");
  const result = env.run([...contract.args, "--repo", target, "--plan-json"]);
  assert.equal(result.status, 0, result.stderr);
  const plan = JSON.parse(result.stdout);
  assert.equal(plan.confirmable, true);
  assert.deepEqual(plan.destination.missing, ["missing\\suffix"]);
  fs.writeFileSync(env.planFile, result.stdout, { mode: 0o600 });
  const expected = expectedFiles(contract, target);
  assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
  assert.deepEqual(fs.readdirSync(env.consumer), ["missing\\suffix"]);
  assertFiles({ target }, expected);
});

test("companion-skill files whose names hold a backslash plan confirmable and land inside the skill", (t) => {
  if (process.platform === "win32") return t.skip("a backslash separates path components on Windows");
  const env = setup(t);
  const contract = contracts.find((item) => item.name === "codex");
  const skill = path.join(env.source, "skills/aws/alpha");
  const extra = { "..\\note.md": "dot-dot backslash name\n", "a\\b.md": "inner backslash name\n" };
  for (const [name, text] of Object.entries(extra)) {
    fs.writeFileSync(path.join(skill, name), text);
    fs.chmodSync(path.join(skill, name), 0o644);
  }
  const plan = env.preview(contract.args);
  assert.equal(plan.confirmable, true);
  for (const name of Object.keys(extra)) {
    assert.ok(plan.files.some((file) => file.source.path === `skills/aws/alpha/${name}`), name);
  }
  const before = fs.readdirSync(env.root).sort();
  const expected = expectedFiles(contract, env.target);
  for (const [name, text] of Object.entries(extra)) expected[`.codex/skills/alpha/${name}`] = { bytes: Buffer.from(text), mode: 0o644 };
  assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
  assertFiles(env, expected);
  assert.deepEqual(fs.readdirSync(env.consumer), ["not yet created"]);
  assert.deepEqual(fs.readdirSync(env.root).sort(), before);
  assert.deepEqual(fs.readdirSync(path.join(env.target, ".codex/skills")).sort(), ["alpha", "rival", "shared-ref"]);
});

test("an adapter path whose repository-relative form looks absolute on Windows plans confirmable and applies on POSIX", (t) => {
  if (process.platform === "win32") return t.skip("a drive letter or leading backslash is absolute on Windows");
  const contract = contracts.find((item) => item.name === "codex");
  // The planner checks the adapter path as written; the plan records its normalized
  // repository-relative form ("C:/codex.toml", "\\codex.toml"), an ordinary relative name here.
  for (const [adapter, recorded] of [["./C:/codex.toml", "C:/codex.toml"], ["./\\codex.toml", "\\codex.toml"], ["./C:\\codex.toml", "C:\\codex.toml"]]) {
    const env = setup(t);
    const copy = path.join(env.source, recorded);
    fs.mkdirSync(path.dirname(copy), { recursive: true });
    fs.copyFileSync(path.join(env.source, "agents/aws/alpha-agent/codex.toml"), copy);
    const metadata = path.join(env.source, "agents/aws/alpha-agent/metadata.json");
    const agent = JSON.parse(fs.readFileSync(metadata, "utf8"));
    fs.writeFileSync(metadata, JSON.stringify({ ...agent, harness_variants: { ...agent.harness_variants, codex: adapter } }));
    const plan = env.preview(contract.args);
    assert.equal(plan.confirmable, true, adapter);
    assert.ok(plan.files.some((file) => file.source.path === recorded), adapter);
    const expected = expectedFiles(contract, env.target);
    assertSuccess(env.run(["--apply-plan", env.planFile]), plan, expected);
    assertFiles(env, expected);
  }
});

test("missing components and source paths that name a traversal or separator stay invalid on every platform", (t) => {
  for (const [name, mutate] of [
    ["slash in a missing component", (p) => { p.destination.missing = ["a/b"]; }],
    ["empty missing component", (p) => { p.destination.missing = [""]; }],
    ["dot missing component", (p) => { p.destination.missing = ["."]; }],
    ["dot-dot missing component", (p) => { p.destination.missing = [".."]; }],
    ["NUL in a missing component", (p) => { p.destination.missing = ["a\0b"]; }],
    ["dot-dot source segment", (p) => { p.files[0].source.path = `agents/../${p.files[0].source.path}`; }],
    ["dot source segment", (p) => { p.files[0].source.path = p.files[0].source.path.replace("/", "/./"); }],
    ["empty source segment", (p) => { p.files[0].source.path = p.files[0].source.path.replace("/", "//"); }],
    ["NUL in a source segment", (p) => { p.files[0].source.path = p.files[0].source.path.replace("/", "/a\0b/"); }],
  ]) {
    const env = setup(t);
    const plan = env.preview();
    assert.deepEqual(plan.destination.missing, ["not yet created"]);
    mutate(plan);
    fs.writeFileSync(env.planFile, JSON.stringify(resign(plan)));
    assert.match(rejectedWithoutEffects(env).stderr, /PLAN_INVALID: Invalid export plan shape/, name);
  }
});

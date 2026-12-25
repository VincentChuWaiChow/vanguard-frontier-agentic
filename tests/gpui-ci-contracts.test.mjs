import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const tuiFile = ".github/workflows/vfa-tui-ci.yml";
const desktopFile = ".github/workflows/gpui-desktop-ci.yml";
const crossFile = ".github/workflows/cross-platform-ci.yml";
const workflowTitle = "Desktop CI—not native acceptance";
const title = "Desktop static contracts—not native acceptance";
const compileTitle = "Desktop Linux x64 compile, lint, headless tests and cargo-deny—not native acceptance";
const checkoutPin = /^actions\/checkout@[0-9a-f]{40}$/;
const manifest = "tools/vfa-desktop/Cargo.toml";
// The compile job's commands, byte for byte: the numeric toolchain pin read from
// rust-toolchain.toml (never stable/nightly), --locked builds and -D warnings.
// native_smoke and performance are test = false, which --all-targets skips, so each
// is linted by name.
const toolchainCommand = `compiler=$(python3 -c 'import pathlib,sys,tomllib; print(tomllib.loads(pathlib.Path(sys.argv[1]).with_name("rust-toolchain.toml").read_text())["toolchain"]["channel"])' ${manifest}) && rustup toolchain install "$compiler" --profile minimal --component rustfmt,clippy && echo "compiler=$compiler" >> "$GITHUB_ENV"`;
const compileCommands = [
  "sudo apt-get update && sudo apt-get install -y --no-install-recommends libxkbcommon-dev libxkbcommon-x11-dev libfontconfig-dev libfreetype-dev",
  toolchainCommand,
  `cargo "+$compiler" fmt --manifest-path ${manifest} --check`,
  `cargo "+$compiler" clippy --manifest-path ${manifest} --locked --all-targets -- -D warnings`,
  `cargo "+$compiler" clippy --manifest-path ${manifest} --locked --test native_smoke -- -D warnings`,
  `cargo "+$compiler" clippy --manifest-path ${manifest} --locked --test performance -- -D warnings`,
  `cargo "+$compiler" test --manifest-path ${manifest} --locked`,
];
// The Desktop clippy steps of cross-platform-ci.yml, in that workflow's flag order.
// performance.rs measures only on Windows, so its Windows half is linted there.
const crossClippy = { name: "Clippy (all targets, committed lockfile)", run: `cargo "+$compiler" clippy --manifest-path ${manifest} --all-targets --locked -- -D warnings` };
const crossPerformance = { name: "Clippy (performance by name, Windows only, not run)", if: "runner.os == 'Windows'",
  run: `cargo "+$compiler" clippy --manifest-path ${manifest} --test performance --locked -- -D warnings` };
// The pin of `action` in the TUI gate; the Desktop job must use the same SHA, so a
// uniform Dependabot bump passes and a one-sided pin change does not.
function tuiPin(tui, action) {
  const pins = [...tui.matchAll(new RegExp(`uses: ${action.replace("/", "\\/")}@([0-9a-f]{40})`, "g"))].map((match) => match[1]);
  assert.equal(pins.length, 1, `TUI gate must pin ${action} exactly once`);
  return `${action}@${pins[0]}`;
}
// Protects ALL existing TUI permissions, concurrency, environment, job/step settings,
// action names and command bytes. Full-SHA pin values (and their version comments)
// are masked so a Dependabot bump still passes; an unpinned `uses:` changes the hash.
// Re-pinned deliberately once: the Gate publish dry-run now clears the stale registry
// build of vfa-engine first (see the comment on that step in vfa-tui-ci.yml).
// Re-pinned again when the workspace root moved from tools/vfa-tui to tools: the
// working directory, cache path and feature-boundary paths follow it.
const preservedTuiHash = "4676698300500b817be565b2fd139b18fe26999f8695e14d04432a00fc4d9efc";
const maskPins = (text) => text.replace(/@[0-9a-f]{40}(?: +# \S+)?/g, "@<sha>");
const sharedInputs = [
  "tools/Cargo.toml",
  "tools/Cargo.lock",
  "tools/vfa-engine/src/engine/mod.rs",
  "scripts/export-marketplace-agents.mjs",
  "scripts/install-codex-home.mjs",
  "schemas/agent.schema.json",
  "catalog/agents.json",
  "package.json",
  "tests/export-plan.test.mjs",
  "tests/fixtures/export-plan/legacy-contracts.json",
  "tests/gpui-ci-contracts.test.mjs",
];
const commands = [
  "python3 tools/vfa-desktop/tests/check_bootstrap.py --manifest-path tools/vfa-desktop/Cargo.toml --documents-only --self-test",
  "python3 tools/vfa-tui/tests/check_feature_boundary.py --self-test",
  "node --test tests/gpui-ci-contracts.test.mjs",
];

// A deliberately constrained reader for these small workflows, not a general
// YAML parser. Unsupported structures fail closed rather than guessing their
// GitHub semantics. It reads active event filters and actual scalar run steps;
// comments and detached lists cannot satisfy the contract.
function linesOf(text) {
  assert.ok(!text.includes("\t"), "workflow indentation must use spaces");
  return text.split(/\r?\n/).map((line) => line.replace(/\s+#.*$/, "")).filter((line) => line.trim() && !line.trimStart().startsWith("#"));
}
function fields(lines, indent) {
  const result = new Map();
  const pattern = new RegExp(`^ {${indent}}([a-zA-Z][a-zA-Z0-9_-]*):(?: +(.*))?$`);
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    if (line.search(/\S/) !== indent) continue;
    const match = line.match(pattern);
    assert.ok(match, `unsupported workflow mapping: ${line}`);
    const [, key, value = ""] = match;
    assert.ok(!result.has(key), `duplicate workflow mapping: ${key}`);
    let end = index + 1;
    while (end < lines.length && lines[end].search(/\S/) > indent) end += 1;
    result.set(key, { value, body: lines.slice(index + 1, end) });
  }
  return result;
}
function keys(mapping, expected) {
  assert.deepEqual([...mapping.keys()].sort(), [...expected].sort(), "unexpected or missing workflow keys");
}
function scalar(value) {
  if ((value.startsWith("'") && value.endsWith("'")) || (value.startsWith('"') && value.endsWith('"'))) return value.slice(1, -1);
  return value;
}
function filters(text) {
  const document = fields(linesOf(text), 0);
  assert.ok(document.has("on"), "missing active event mapping");
  for (const key of ["on", "permissions", "concurrency", "env", "jobs"]) {
    if (document.has(key)) assert.equal(document.get(key).value, "", `${key} must be a block mapping`);
  }
  const events = fields(document.get("on").body, 2);
  keys(events, ["pull_request", "push"]);
  return Object.fromEntries([...events].map(([event, block]) => {
    const settings = fields(block.body, 4);
    keys(settings, event === "push" ? ["branches", "paths"] : ["paths"]);
    if (event === "push") assert.equal(settings.get("branches").value, "[master, develop]");
    assert.equal(settings.get("paths").value, "", "path filters must be explicit YAML lists");
    const paths = settings.get("paths").body.map((line) => {
      const match = line.match(/^ {6}- (.+)$/);
      assert.ok(match, `unsupported path filter: ${line}`);
      const pattern = scalar(match[1]);
      assert.ok(pattern && !/[!\[\]{}?&*]/.test(pattern.replaceAll("*", "")), `unsupported filter pattern: ${pattern}`);
      return pattern;
    });
    assert.ok(paths.length > 0);
    return [event, paths];
  }));
}
function matches(pattern, file) {
  const escaped = pattern.split("**").map((part) => part.split("*").map((piece) => piece.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("[^/]*")).join(".*");
  return new RegExp(`^${escaped}$`).test(file);
}
function requireCoverage(text, inputs) {
  for (const [event, paths] of Object.entries(filters(text))) {
    for (const input of inputs) {
      assert.ok(fs.statSync(path.join(root, input)).isFile(), `missing consumer input: ${input}`);
      assert.ok(paths.some((pattern) => matches(pattern, input)), `${event} does not trigger for ${input}`);
    }
  }
}
function stepsOf(lines) {
  const steps = [];
  let active;
  let nested;
  for (const line of lines) {
    const item = line.match(/^ {6}- ([a-z-]+): (.+)$/);
    if (item) {
      active = { [item[1]]: scalar(item[2]) };
      steps.push(active);
      nested = null;
      continue;
    }
    const property = line.match(/^ {8}([a-z-]+):(?: (.*))?$/);
    if (property) {
      assert.ok(active, "step property without a step");
      assert.ok(!Object.hasOwn(active, property[1]), "duplicate step property");
      nested = property[2] === undefined ? property[1] : null;
      active[property[1]] = nested ? {} : scalar(property[2]);
      continue;
    }
    const child = line.match(/^ {10}([a-z-]+): (.+)$/);
    assert.ok(child && active && nested === "with", `unsupported step syntax: ${line}`);
    assert.ok(!Object.hasOwn(active.with, child[1]), "duplicate action input");
    active.with[child[1]] = scalar(child[2]);
  }
  return steps;
}
function grade(tui, desktop) {
  tui = tui.replace(/\r\n/g, "\n"); // A CRLF (autocrlf) checkout grades like LF.
  desktop = desktop.replace(/\r\n/g, "\n");
  const tuiDocument = fields(linesOf(tui), 0);
  keys(tuiDocument, ["name", "on", "permissions", "concurrency", "env", "jobs"]);
  assert.equal(scalar(tuiDocument.get("name").value), "vfa-tui CI");
  const marker = tui.indexOf("permissions:\n");
  assert.ok(marker >= 0, "TUI permission baseline missing");
  assert.equal(createHash("sha256").update(maskPins(tui.slice(marker))).digest("hex"), preservedTuiHash, "existing TUI policy/jobs/steps changed");
  requireCoverage(tui, [...sharedInputs, tuiFile, "tools/vfa-tui/Cargo.toml"]);
  requireCoverage(desktop, [...sharedInputs, tuiFile, desktopFile,
    "tools/vfa-desktop/Cargo.toml", "tools/vfa-desktop/tests/check_bootstrap.py",
    "tools/vfa-tui/tests/check_feature_boundary.py", "tools/vfa-desktop/Cargo.lock",
    "tools/vfa-desktop/rust-toolchain.toml", "tools/vfa-desktop/deny.toml"]);
  assert.ok(!linesOf(desktop).some((line) => /^\s*(?:- )?continue-on-error:/.test(line)), "static contracts cannot continue on error");
  assert.ok(!linesOf(desktop).some((line) => /\|\|\s*true|secrets\./.test(line)), "Desktop jobs cannot mask failures or read secrets");
  const document = fields(linesOf(desktop), 0);
  keys(document, ["name", "on", "permissions", "concurrency", "jobs"]);
  assert.equal(scalar(document.get("name").value), workflowTitle, "Desktop workflow must not imply native acceptance");
  const permissions = fields(document.get("permissions").body, 2);
  keys(permissions, ["contents"]);
  assert.equal(permissions.get("contents").value, "read");
  const concurrency = fields(document.get("concurrency").body, 2);
  keys(concurrency, ["group", "cancel-in-progress"]);
  assert.equal(concurrency.get("group").value, "gpui-desktop-static-${{ github.ref }}");
  assert.equal(concurrency.get("cancel-in-progress").value, "true");
  const jobs = fields(document.get("jobs").body, 2);
  keys(jobs, ["static-contracts", "linux-x64-compile"]);
  const job = fields(jobs.get("static-contracts").body, 4);
  keys(job, ["name", "runs-on", "steps"]);
  assert.equal(scalar(job.get("name").value), title, "static-only job must not imply native acceptance");
  assert.equal(job.get("runs-on").value, "ubuntu-latest");
  const steps = stepsOf(job.get("steps").body);
  assert.match(steps[0]?.uses ?? "", checkoutPin, "checkout must be pinned to a full commit SHA");
  assert.deepEqual(steps, [
    { uses: steps[0].uses, with: { "persist-credentials": "false" } },
    { name: "Declared bootstrap contracts (documents only)", run: commands[0] },
    { name: "Feature-boundary negative fixtures (offline self-test)", run: commands[1] },
    { name: "Workflow trigger and static-command contracts", run: commands[2] },
  ], "only checkout plus the three blocking installation-free static commands are allowed");

  // Linux x64 compile/lint/headless-test/cargo-deny job: compile-only and
  // headless-only evidence, never native acceptance (R12.5).
  const compile = fields(jobs.get("linux-x64-compile").body, 4);
  keys(compile, ["name", "runs-on", "timeout-minutes", "steps"]);
  const compileName = scalar(compile.get("name").value);
  assert.ok(compileName.endsWith("not native acceptance"), "compile job must not imply native acceptance");
  assert.equal(compileName, compileTitle);
  assert.ok(!/macos|windows|self-hosted/i.test(compile.get("runs-on").value), "compile job cannot claim a native runner");
  assert.equal(compile.get("runs-on").value, "ubuntu-latest");
  assert.equal(compile.get("timeout-minutes").value, "90");
  const compileSteps = stepsOf(compile.get("steps").body);
  assert.equal(compileSteps[0]?.uses, steps[0].uses, "compile job must use the static job's checkout pin");
  const cache = tuiPin(tui, "Swatinem/rust-cache");
  const deny = tuiPin(tui, "EmbarkStudios/cargo-deny-action");
  assert.deepEqual(compileSteps, [
    { uses: steps[0].uses, with: { "persist-credentials": "false" } },
    { name: "Linux build prerequisites (headers only)", run: compileCommands[0] },
    { name: "Pinned Rust toolchain", run: compileCommands[1] },
    { uses: cache, with: { workspaces: "tools/vfa-desktop" } },
    { name: "Format check", run: compileCommands[2] },
    { name: "Clippy (all targets, committed lockfile)", run: compileCommands[3] },
    { name: "Clippy (native_smoke by name, not run)", run: compileCommands[4] },
    { name: "Clippy (performance by name, not run)", run: compileCommands[5] },
    { name: "Headless tests (committed lockfile)", run: compileCommands[6] },
    { name: "License, advisory, ban, and source check (cargo deny)", uses: deny,
      with: { "manifest-path": manifest, "log-level": "warn", command: "check", arguments: "--all-features" } },
  ], "only the pinned checkout, prerequisites, toolchain, cache, fmt, clippy, test and cargo-deny steps are allowed");
}
// Only the performance lint of cross-platform-ci.yml's Desktop job is graded here,
// not the rest of that workflow.
const crossDesktopIf = "${{ !cancelled() && (needs.changes.result != 'success' || needs.changes.outputs.desktop == 'true') }}";
function gradeCross(text) {
  const document = fields(linesOf(text.replace(/\r\n/g, "\n")), 0);
  const job = fields(fields(document.get("jobs").body, 2).get("desktop").body, 4);
  assert.ok(!job.has("continue-on-error"), "the Desktop job cannot continue on error");
  // A step that is Windows only is skipped everywhere without a Windows leg.
  assert.equal(job.get("if").value, crossDesktopIf, "the Desktop job must keep its condition");
  assert.equal(job.get("runs-on").value, "${{ matrix.os }}", "the Desktop job must run on its matrix");
  assert.equal(fields(fields(job.get("strategy").body, 6).get("matrix").body, 8).get("os").value, "[macos-latest, windows-latest]", "the Desktop matrix must keep its Windows leg");
  assert.equal(fields(fields(job.get("defaults").body, 6).get("run").body, 8).get("shell").value, "bash", "the lint command is written for bash");
  const steps = stepsOf(job.get("steps").body);
  const clippy = steps.findIndex((step) => step.name === crossClippy.name);
  assert.deepEqual(steps.slice(clippy, clippy + 2), [crossClippy, crossPerformance], "performance must be linted by name, on Windows only, right after the all-targets clippy");
  assert.equal(steps.filter((step) => /performance/.test(step.run ?? "")).length, 1, "no other step may build or run performance");
}

// An autocrlf checkout reads as CRLF; every test below indexes LF text.
const tui = fs.readFileSync(path.join(root, tuiFile), "utf8").replace(/\r\n/g, "\n");
const desktop = fs.readFileSync(path.join(root, desktopFile), "utf8").replace(/\r\n/g, "\n");
const cross = fs.readFileSync(path.join(root, crossFile), "utf8").replace(/\r\n/g, "\n");
test("actual workflow filters cover shared consumers and preserve the static-only execution boundary", () => grade(tui, desktop));
test("a Dependabot SHA bump keeps the contracts", () => {
  const bump = (text) => text.replace(/@[0-9a-f]{40}/g, `@${"1".repeat(40)}`);
  assert.notEqual(bump(desktop), desktop);
  grade(bump(tui), bump(desktop));
});
test("a CRLF checkout keeps the contracts", () => grade(tui.replace(/\n/g, "\r\n"), desktop.replace(/\n/g, "\r\n")));
test("the cross-platform Desktop job lints performance by name on Windows only", () => {
  gradeCross(cross);
  gradeCross(cross.replace(/\n/g, "\r\n"));
});

function reject(name, change) {
  test(`negative mutation rejected: ${name}`, () => {
    const candidate = change({ tui, desktop });
    assert.ok(candidate.tui !== tui || candidate.desktop !== desktop, "inactive mutation");
    assert.throws(() => grade(candidate.tui, candidate.desktop));
  });
}
for (const workflow of ["tui", "desktop"]) {
  for (const pattern of ["tools/vfa-tui/**", "tools/vfa-engine/**", "tools/Cargo.toml", "tools/Cargo.lock", "scripts/**", "schemas/**"]) {
    for (const event of ["pull_request", "push"]) {
      reject(`${workflow} ${event} missing ${pattern}`, (pair) => {
        const heading = `  ${event}:`;
        const start = pair[workflow].indexOf(heading);
        const line = `      - '${pattern}'\n`;
        const index = pair[workflow].indexOf(line, start);
        assert.ok(index >= start);
        pair[workflow] = pair[workflow].slice(0, index) + pair[workflow].slice(index + line.length);
        return pair;
      });
    }
  }
}
for (const command of commands) reject(`dropped command ${command}`, (pair) => ({ ...pair, desktop: pair.desktop.replace(`        run: ${command}`, "        run: true") }));
reject("job continue-on-error", (pair) => ({ ...pair, desktop: pair.desktop.replace("    steps:", "    continue-on-error: true\n    steps:") }));
reject("step continue-on-error", (pair) => ({ ...pair, desktop: pair.desktop.replace(`        run: ${commands[0]}`, `        continue-on-error: true\n        run: ${commands[0]}`) }));
reject("false native workflow label", (pair) => ({ ...pair, desktop: pair.desktop.replace(`name: ${workflowTitle}`, "name: Desktop native acceptance") }));
reject("false native job label", (pair) => ({ ...pair, desktop: pair.desktop.replace(`    name: ${title}`, "    name: Desktop native acceptance") }));
reject("invented runner capability", (pair) => ({ ...pair, desktop: pair.desktop.replace("runs-on: ubuntu-latest", "runs-on: desktop-native-runner") }));
reject("install/setup action", (pair) => ({ ...pair, desktop: pair.desktop.replace(/uses: actions\/checkout@[0-9a-f]{40}/, "uses: actions/setup-node@unapproved") }));
reject("upload action", (pair) => ({ ...pair, desktop: pair.desktop.replace(/uses: actions\/checkout@[0-9a-f]{40}/, "uses: actions/upload-artifact@unapproved") }));
reject("unpinned checkout", (pair) => ({ ...pair, desktop: pair.desktop.replace(/uses: actions\/checkout@[0-9a-f]{40}/, "uses: actions/checkout@v7") }));
reject("unpinned TUI action", (pair) => ({ ...pair, tui: pair.tui.replace(/uses: Swatinem\/rust-cache@[0-9a-f]{40}/, "uses: Swatinem/rust-cache@v2") }));
reject("remote dispatch trigger", (pair) => ({ ...pair, desktop: pair.desktop.replace("on:\n", "on:\n  workflow_dispatch:\n") }));
reject("dropped bootstrap documents-only boundary", (pair) => ({ ...pair, desktop: pair.desktop.replace(" --documents-only", "") }));

reject("TUI top-level alternate shell bypass", (pair) => ({ ...pair, tui: pair.tui.replace("permissions:\n", "defaults:\n  run:\n    shell: bash --noprofile --norc -c true {0}\npermissions:\n") }));
reject("inline event mapping ambiguity", (pair) => ({ ...pair, tui: pair.tui.replace("on:\n", "on: [workflow_dispatch]\n") }));

// Linux x64 compile job mutants: each must be rejected.
function compileJob(desktop, from, to) {
  const start = desktop.indexOf("  linux-x64-compile:\n");
  const job = desktop.slice(start);
  assert.ok(start >= 0 && (typeof from === "string" ? job.includes(from) : from.test(job)), `compile job lacks ${from}`);
  return desktop.slice(0, start) + job.replace(from, to);
}
const compileReject = (name, from, to) => reject(`compile job ${name}`, (pair) => ({ ...pair, desktop: compileJob(pair.desktop, from, to) }));
compileReject("clippy without --locked", `clippy --manifest-path ${manifest} --locked`, `clippy --manifest-path ${manifest}`);
compileReject("test without --locked", `test --manifest-path ${manifest} --locked`, `test --manifest-path ${manifest}`);
compileReject("clippy without -D warnings", " -- -D warnings", "");
compileReject("native_smoke lint without --locked", "--locked --test native_smoke", "--test native_smoke");
compileReject("native_smoke folded into --all-targets", "--locked --test native_smoke", "--locked --all-targets --test native_smoke");
compileReject("native_smoke run instead of linted", "clippy --manifest-path tools/vfa-desktop/Cargo.toml --locked --test native_smoke -- -D warnings", "test --manifest-path tools/vfa-desktop/Cargo.toml --locked --test native_smoke");
compileReject("dropped native_smoke lint", /      - name: Clippy \(native_smoke by name, not run\)\n.*\n/, "");
compileReject("performance lint without --locked", "--locked --test performance", "--test performance");
compileReject("performance lint without -D warnings", "--test performance -- -D warnings", "--test performance");
compileReject("performance folded into --all-targets", "--locked --test performance", "--locked --all-targets --test performance");
compileReject("performance run instead of linted", "clippy --manifest-path tools/vfa-desktop/Cargo.toml --locked --test performance -- -D warnings", "test --manifest-path tools/vfa-desktop/Cargo.toml --locked --test performance");
compileReject("dropped performance lint", /      - name: Clippy \(performance by name, not run\)\n.*\n/, "");
compileReject("fmt without --check", `fmt --manifest-path ${manifest} --check`, `fmt --manifest-path ${manifest}`);
compileReject("floating stable toolchain", 'rustup toolchain install "$compiler"', "rustup toolchain install stable");
compileReject("hardcoded toolchain", 'cargo "+$compiler" test', 'cargo "+1.99.1" test');
compileReject("job continue-on-error", "    timeout-minutes: 90\n", "    timeout-minutes: 90\n    continue-on-error: true\n");
compileReject("step continue-on-error", "      - name: Headless tests (committed lockfile)\n", "      - name: Headless tests (committed lockfile)\n        continue-on-error: true\n");
compileReject("masked test failure", `test --manifest-path ${manifest} --locked`, `test --manifest-path ${manifest} --locked || true`);
compileReject("changed cargo-deny pin", /cargo-deny-action@[0-9a-f]{40}/, `cargo-deny-action@${"2".repeat(40)}`);
compileReject("changed rust-cache pin", /rust-cache@[0-9a-f]{40}/, `rust-cache@${"2".repeat(40)}`);
compileReject("changed checkout pin", /checkout@[0-9a-f]{40}/, `checkout@${"2".repeat(40)}`);
compileReject("unpinned cargo-deny action", /cargo-deny-action@[0-9a-f]{40}/, "cargo-deny-action@v2");
compileReject("cargo-deny over the TUI manifest", `manifest-path: ${manifest}`, "manifest-path: tools/vfa-tui/Cargo.toml");
compileReject("secret passed to cargo-deny", "          arguments: --all-features\n", "          arguments: --all-features\n          credentials: ${{ secrets.GITHUB_TOKEN }}\n");
compileReject("macOS runner", "    runs-on: ubuntu-latest\n    timeout-minutes", "    runs-on: macos-latest\n    timeout-minutes");
compileReject("self-hosted runner", "    runs-on: ubuntu-latest\n    timeout-minutes", "    runs-on: [self-hosted, linux]\n    timeout-minutes");
compileReject("native acceptance label", `    name: ${compileTitle}`, "    name: Desktop Linux native acceptance");
reject("compile job upload step", (pair) => ({ ...pair, desktop: `${pair.desktop}\n      - uses: actions/upload-artifact@${"3".repeat(40)}\n        with:\n          path: tools/vfa-desktop/target\n` }));
reject("compile job dropped cargo-deny", (pair) => ({ ...pair, desktop: pair.desktop.slice(0, pair.desktop.indexOf("      - name: License, advisory, ban, and source check (cargo deny)")) }));
reject("third Desktop job", (pair) => ({ ...pair, desktop: `${pair.desktop}\n  native-acceptance:\n    name: Desktop native acceptance\n    runs-on: ubuntu-latest\n    steps:\n      - run: true\n` }));

// Mutants of the Windows-only performance lint in cross-platform-ci.yml.
function crossReject(name, from, to) {
  test(`negative mutation rejected: cross-platform Desktop job ${name}`, () => {
    const candidate = cross.replace(from, to);
    assert.notEqual(candidate, cross, "inactive mutation");
    assert.throws(() => gradeCross(candidate), assert.AssertionError);
  });
}
// The engine-tui job has the same lines first, so these change the Desktop job only.
function crossJobReject(name, from, to) {
  test(`negative mutation rejected: cross-platform Desktop job ${name}`, () => {
    const at = cross.indexOf("  desktop:\n");
    assert.ok(at > 0, "the Desktop job must exist");
    const candidate = cross.slice(0, at) + cross.slice(at).replace(from, to);
    assert.notEqual(candidate, cross, "inactive mutation");
    assert.throws(() => gradeCross(candidate), assert.AssertionError);
  });
}
crossJobReject("without its Windows leg", "os: [macos-latest, windows-latest]", "os: [macos-latest]");
crossJobReject("pinned to macOS", "    runs-on: ${{ matrix.os }}\n", "    runs-on: macos-latest\n");
crossJobReject("never run", `    if: ${crossDesktopIf}\n`, "    if: false\n");
crossJobReject("with a PowerShell default shell", "        shell: bash\n", "        shell: pwsh\n");
crossJobReject("continue-on-error", "    timeout-minutes: 90\n", "    timeout-minutes: 90\n    continue-on-error: true\n");
const windowsOnly = "        if: runner.os == 'Windows'\n";
crossReject("performance lint without the Windows condition", windowsOnly, "");
crossReject("performance lint on macOS", windowsOnly, "        if: runner.os == 'macOS'\n");
crossReject("performance lint without --locked", "--test performance --locked", "--test performance");
crossReject("performance lint without -D warnings", "--test performance --locked -- -D warnings", "--test performance --locked");
crossReject("performance folded into --all-targets", "--test performance --locked", "--all-targets --test performance --locked");
crossReject("performance run instead of linted", `clippy --manifest-path ${manifest} --test performance --locked -- -D warnings`, `test --manifest-path ${manifest} --test performance --locked`);
crossReject("dropped performance lint", /      - name: Clippy \(performance by name, Windows only, not run\)\n.*\n.*\n/, "");
crossReject("performance lint continue-on-error", windowsOnly, `${windowsOnly}        continue-on-error: true\n`);
crossReject("extra step running performance", /$/, `\n      - name: Timing\n        run: cargo "+$compiler" test --release --manifest-path ${manifest} --locked --test performance\n`);

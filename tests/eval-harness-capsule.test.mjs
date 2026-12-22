// Focused RED/GREEN tests for the eval-harness capsule and gate (internal skill).
// Capsule.create must never reset or follow existing evidence, and candidate
// execution must stay disabled. Every case runs in a temporary directory.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(import.meta.url);
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const lib = path.join(root, '.claude/skills/eval-harness/scripts/lib/eval-harness');
const { Capsule, verify, JOURNAL_FILE, META_FILE } = require(path.join(lib, 'capsule.js'));
const gate = require(path.join(lib, 'gate.js'));

const opts = { harness_version: 'test/1', task_family: 'unit' };
// The same probe as tests/export-apply.test.mjs: on Windows a symbolic link needs
// SeCreateSymbolicLinkPrivilege (Developer Mode or elevation); without it the link case is
// skipped, never passed. Off Windows links are always created.
const symlinkCapability = process.platform !== 'win32' || (() => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'vfa-symlink-probe-'));
  try {
    fs.writeFileSync(path.join(dir, 'f'), '');
    fs.symlinkSync(path.join(dir, 'f'), path.join(dir, 'l'), 'file');
    return true;
  } catch (error) {
    if (error.code === 'EPERM') return false;
    throw error;
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
})();
const NO_SYMLINK = 'UNVERIFIED on this host: a file or directory symbolic link needs SeCreateSymbolicLinkPrivilege (Developer Mode or elevation), which this Windows runner lacks';

function scratch(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'vfa-capsule-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}

function refusesExists(fn) {
  assert.throws(fn, (error) => error.code === 'capsule.exists');
}

test('fresh path: creates an owner-only capsule that verifies', (t) => {
  const dir = path.join(scratch(t), 'nested', 'capsule');
  Capsule.create(dir, opts);
  assert.equal(verify(dir).ok, true);
  assert.equal(fs.readFileSync(path.join(dir, JOURNAL_FILE), 'utf8'), '');
  if (process.platform !== 'win32') {
    assert.equal(fs.statSync(dir).mode & 0o777, 0o700);
    assert.equal(fs.statSync(path.join(dir, META_FILE)).mode & 0o777, 0o600);
    assert.equal(fs.statSync(path.join(dir, JOURNAL_FILE)).mode & 0o777, 0o600);
  }
});

test('partial capsule (journal, no metadata) is refused and preserved', (t) => {
  const dir = path.join(scratch(t), 'partial');
  fs.mkdirSync(dir);
  fs.writeFileSync(path.join(dir, JOURNAL_FILE), 'evidence\n');
  refusesExists(() => Capsule.create(dir, opts));
  assert.equal(fs.readFileSync(path.join(dir, JOURNAL_FILE), 'utf8'), 'evidence\n');
  assert.equal(fs.existsSync(path.join(dir, META_FILE)), false);
});

test('an existing empty directory is refused', (t) => {
  const dir = path.join(scratch(t), 'empty');
  fs.mkdirSync(dir);
  refusesExists(() => Capsule.create(dir, opts));
  assert.deepEqual(fs.readdirSync(dir), []);
});

test('a symlink alias is refused and its target preserved', { skip: symlinkCapability ? false : NO_SYMLINK }, (t) => {
  const base = scratch(t);
  const target = path.join(base, 'target');
  fs.mkdirSync(target);
  fs.writeFileSync(path.join(target, JOURNAL_FILE), 'sentinel\n');
  const link = path.join(base, 'link');
  fs.symlinkSync(target, link, 'dir');
  refusesExists(() => Capsule.create(link, opts));
  const dangling = path.join(base, 'dangling');
  fs.symlinkSync(path.join(base, 'missing'), dangling);
  refusesExists(() => Capsule.create(dangling, opts));
  assert.equal(fs.readFileSync(path.join(target, JOURNAL_FILE), 'utf8'), 'sentinel\n');
  assert.equal(fs.existsSync(path.join(base, 'missing')), false);
});

test('a competing create loses and the first capsule keeps its journal', (t) => {
  const dir = path.join(scratch(t), 'race');
  const first = Capsule.create(dir, opts);
  first.append('plan', 'step', {});
  const journal = fs.readFileSync(path.join(dir, JOURNAL_FILE), 'utf8');
  assert.notEqual(journal, '');
  refusesExists(() => Capsule.create(dir, opts));
  assert.equal(fs.readFileSync(path.join(dir, JOURNAL_FILE), 'utf8'), journal);
  assert.equal(verify(dir).ok, true);
});

test('candidate execution stays disabled', (t) => {
  const work = scratch(t);
  assert.throws(() => gate.requireSupportedIsolation(), (error) => error.code === 'gate.isolation_required');
  assert.throws(
    () => gate.runGate({ taskset: 'x', baseline: 'y', candidate: 'z', work_dir: path.join(work, 'gate') }),
    (error) => error.code === 'gate.isolation_required',
  );
  assert.equal(fs.existsSync(path.join(work, 'gate')), false);
});

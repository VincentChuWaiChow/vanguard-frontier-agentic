---
name: verify
description: "Runtime-verification recipe for this repo: drive the vfa-tui headless CLI, the exporter CLI and the vfa_tui public library API against the change and against a pre-change build, then report. Use when asked to verify a change works at its surface (not to rerun tests)."
allowed-tools: ["Bash", "Read", "Write"]
metadata:
  author: "github: VincentChuWaiChow"
  version: "1.0.0"
---

# Verify (project recipe)

Evidence is what the running CLI or the public `vfa_tui` export (domain modules re-exported from
`vfa_engine`) does, not test output. Work in the session scratchpad (`$S` below); never in the checkout.

## Before/after build

The strongest evidence is the same probe against the pre-change commit. Build it in a detached
worktree (it holds both workspace members, `tools/vfa-tui` and `tools/vfa-engine`) with its own target dir. The first build takes about 1 minute; probe crates take seconds.

```bash
git worktree add --detach "$S/old" <pre-change-sha>
git worktree add --detach "$S/new" HEAD        # exporter probes mutate files; never the checkout
CARGO_TARGET_DIR="$S/ptarget" cargo build --manifest-path "$S/old/tools/vfa-tui/Cargo.toml" --bin vfa-tui
cp "$S/ptarget/debug/vfa-tui" "$S/vfa-tui-old"
CARGO_TARGET_DIR="$S/ptarget" cargo build --manifest-path "$S/new/tools/vfa-tui/Cargo.toml" --bin vfa-tui
cp "$S/ptarget/debug/vfa-tui" "$S/vfa-tui-new"
```

Remove the worktrees (`git worktree remove`) when finished.

## vfa-tui headless CLI (catalog loader, reports, exit codes)

```bash
mkdir -p "$S/ws" && cp -r "$S/new/catalog" "$S/new/package.json" "$S/ws/" && : > "$S/registry.toml"
HOME="$S/home" timeout -s KILL 10 "$S/vfa-tui-new" --workspace "$S/ws" \
  --registry "$S/registry.toml" --index-path "$S/i.db" --allow-empty-policy --report summary --format json
```

- With no policy file under `$HOME/.config/vfa`, the run exits 2 (zero evaluated rules) unless
  `--allow-empty-policy` is passed (fail-closed headless semantics).
- Exit 3 means a partial catalog. `--quiet` hides the `[vfa-tui] catalog error:` line that names the cause.
- Useful perturbations at `catalog/<optional>.json`: `mkfifo`, a dangling symlink, a symlink to an
  outside file, malformed JSON, absent. Always use `timeout -s KILL`, because a hang is a result.

## Exporter CLI (`scripts/export-marketplace-agents.mjs`)

- Happy path: `--platform claude-code --agents aws-iam-least-privilege-review-agent --repo "$S/t"`.
- Check-to-read races: run with `node --import <hook.mjs>`, where the hook wraps `fs.lstatSync` to swap
  the vetted path (for a symlink or a FIFO) right after its first lstat. Template: the race test in
  `tests/export-plan.test.mjs`. Restore the swapped file before the driver reads anything, because
  reading a planted FIFO hangs the driver.
- Old/new parity: compare `--plan-json` content fields (`files[].source.sha256`, `final.{sha256,size,mode}`,
  `destination.path`, `action`). Inode and mtime identities differ between worktrees.

## Library surface (OperationJournal, clock)

No CLI or Desktop code calls `OperationJournal::open` yet. Drive it from a scratch crate that depends on
`vfa-engine` (or `vfa-tui`) by path, with `Cargo.lock` copied from `tools/vfa-tui` and the shared `CARGO_TARGET_DIR`.

- Let `ProfilePaths::resolve` create the profile directory. A pre-created 0755 directory is refused,
  and that refusal is correct.
- Real crash: a child process opens `operations.sqlite` with rusqlite and runs `PRAGMA foreign_keys=OFF;
  PRAGMA cache_size=10; BEGIN IMMEDIATE`, then writes enough to spill pages. Then send SIGKILL and reopen
  through `OperationJournal::open`.

## Gotchas

- This container runs as root. `governance_contracts::review_regression_unlistable_*` (root and gates.toml) fail as root.
  Run that binary with `setpriv --bounding-set -dac_override,-dac_read_search --inh-caps
  -dac_override,-dac_read_search`. `nobody` cannot traverse the 0700 scratchpad.

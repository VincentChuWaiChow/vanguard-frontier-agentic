# Verification transcript

Actual parent results; initial misses are retained, not relabeled as passes. Commands are reproduction forms with RTK wrappers. The existing Node path is prepended only for child commands, preserving the original PATH without dumping it.

| Check | Exit | Expected | Status |
| --- | --- | --- | --- |
| Original TUI process baseline | 0 | 0 | PASS |
| Desktop support absence RED | 101 | 101 | PASS_negative |
| Desktop shared contracts | 0 | 0 | PASS |
| Initial full default environment miss | 101 | 0 | MISS_environment_preserved |
| Full default with existing Node PATH | 0 | 0 | PASS_after_environment_correction |
| Full no-default with existing Node PATH | 0 | 0 | PASS |
| Full Desktop regression | 0 | 0 | PASS |
| Desktop strict explicit-native lint | 0 | 0 | PASS |
| Initial repository secret-shaped false positive | 1 | 0 | MISS_approved_repair_followed |
| Final repository validation | 0 | 0 | PASS |
| TUI normal graph | 0 | 0 | PASS |
| Desktop normal graph | 0 | 0 | PASS |
| Structural spec and DAG | 0 | 0 | PASS |
| TUI process default | 0 | 0 | PASS |
| TUI strict lint default | 0 | 0 | PASS |
| TUI process no-default | 0 | 0 | PASS |
| TUI strict lint no-default | 0 | 0 | PASS |

## Exact command forms

```bash
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --test process_contracts -j 4
```

```bash
rtk proxy cargo +stable test --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline --test process_contracts -j 4
```

```bash
rtk proxy cargo +stable test --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline --test process_contracts -j 4
```

```bash
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-fail-fast -j 4
```

```bash
rtk proxy env PATH="/home/raishin/.nvm/versions/node/v24.22.1/bin:$PATH" cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-fail-fast -j 4
```

```bash
rtk proxy env PATH="/home/raishin/.nvm/versions/node/v24.22.1/bin:$PATH" cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-default-features --no-fail-fast -j 4
```

```bash
rtk proxy cargo +stable test --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline -j 4
```

```bash
rtk proxy cargo +stable clippy --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline --all-targets --test native_smoke -j 4 -- -D warnings
```

```bash
rtk proxy env PATH="/home/raishin/.nvm/versions/node/v24.22.1/bin:$PATH" /home/raishin/.nvm/versions/node/v24.22.1/bin/node /home/raishin/.nvm/versions/node/v24.22.1/lib/node_modules/npm/bin/npm-cli.js run validate
```

```bash
rtk proxy env PATH="/home/raishin/.nvm/versions/node/v24.22.1/bin:$PATH" /home/raishin/.nvm/versions/node/v24.22.1/bin/node /home/raishin/.nvm/versions/node/v24.22.1/lib/node_modules/npm/bin/npm-cli.js run validate
```

```bash
rtk proxy python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path tools/vfa-tui/Cargo.toml --self-test
```

```bash
rtk proxy python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path tools/vfa-tui/Cargo.toml --consumer-manifest tools/vfa-desktop/Cargo.toml --self-test
```

```bash
rtk proxy python3 .kiro/specs/gpui-desktop/verify.py --tasks --self-test
```

```bash
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --test process_contracts -j 4
```

```bash
rtk proxy cargo +stable clippy --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --all-targets -j 4 -- -D warnings
```

```bash
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-default-features --test process_contracts -j 4
```

```bash
rtk proxy cargo +stable clippy --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-default-features --all-targets -j 4 -- -D warnings
```

## Result identities

- Baseline process target: 8 passed. Final shared target: Desktop 4, TUI 9 in each mode; zero ignored in these targets.
- Full default: 1205 passed, 0 failed, 1 pre-existing ignored MockRunner doctest.
- Full no-default: 983 passed, 0 failed, the same pre-existing ignored doctest.
- Full Desktop: 14 passed, 0 failed, 0 ignored.
- Initial full default exit 101: two installed-Node-not-found diagnostics; the full corrected rerun exits 0 without reducing cases or changing production.
- Isolated Unicode/space-root positive exits 0; wrong-helper-argv, missing-helper and finite oversized capture each exit 101 at their semantic assertion. Actual temporary argv/log hashes are in isolated-oracles.json.
- Root validation first flags the prior Compose blank assignment; explicit approved tuple-check repair preserves scanner bytes. Full final npm validation exits 0.

## Frozen scope

extraction-identity.json binds the original four synchronous oracle tokens. protected-before.json and final-source-settlement.json bind unchanged production/helper/manifests/locks and final test sources. This is not async executor, native ownership, native-byte execution or full-task completion.

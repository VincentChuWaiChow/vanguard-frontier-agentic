# Verification transcript

Commands below are actual parent executions. Paths marked temporary are redacted descriptions of isolated generated copies, not literal reproduction paths. Negative expected exits are not successful skipped tests.

| Check | Exit | Expected | Evidence |
| --- | --- | --- | --- |
| Desktop suite | 0 | 0 | `desktop-suite-final.log` |
| Strict all-target and explicit-native clippy | 0 | 0 | `desktop-clippy-final.log` |
| Production normal binary | 0 | 0 | `desktop-production-check.log` |
| Explicit native target compilation | 0 | 0 | `native-compile-final.log` |
| Initial RED API absence | 101 | 101 | `bridge-red.log` |
| Relocated positive | 0 | 0 | `relocated-bridge-positive.log` |
| Unwired foreground mutation | 101 | 101 | `foreground-delivery-mutant.log` |
| Bootstrap provenance | 0 | 0 | `bootstrap-check.log` |
| Desktop engine graph | 0 | 0 | `engine-boundary.log` |
| TUI engine graph | 0 | 0 | `tui-boundary.log` |
| Spec and DAG | 0 | 0 | `spec-check.log` |
| Engine runtime unit default | 0 | 0 | `engine-unit-default.log` |
| Engine runtime integration default | 0 | 0 | `engine-bridge-default.log` |
| Engine runtime unit no-default | 0 | 0 | `engine-unit-no-default.log` |
| Engine runtime integration no-default | 0 | 0 | `engine-bridge-no-default.log` |

## Key assertions (formatting normalized)

Initial RED: `could not find engine_bridge in vfa_desktop` (compiler import absence).

Unwired delivery mutant: `called Option::unwrap() on a None value`; the final real-state assignment is required for the positive oracle.

Final Desktop: `3 passed; 0 failed; 0 ignored` (bridge), `6 passed; 0 failed; 0 ignored` (engine), `1 passed; 0 failed; 0 ignored` (UI).

Both engine modes: `10 passed; 0 failed; 0 ignored` (runtime unit), `2 passed; 0 failed; 0 ignored` (runtime integration).

Final real native: four parent/child exits 0; final-source-settlement.json binds them to settled sources and executable. Negative-native-results.json records each expected exit 1.

## Exact commands

```text
rtk proxy cargo +stable test --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline -j 4
```

```text
rtk proxy cargo +stable clippy --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline --all-targets --test native_smoke -j 4 -- -D warnings
```

```text
rtk proxy cargo +stable check --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline --bin vfa-desktop -j 4
```

```text
rtk proxy cargo +stable test --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline --test native_smoke --no-run -j 4
```

```text
rtk proxy cargo +stable test --manifest-path tools/vfa-desktop/Cargo.toml --locked --offline --test bridge -j 4
```

```text
rtk proxy cargo +stable test --manifest-path <temporary space/Unicode desktop copy>/Cargo.toml --locked --offline --test bridge owned_reports_reach_foreground_and_release_explicitly -j 4
```

```text
rtk proxy same relocated positive command after removing assignment in isolated copy
```

```text
rtk proxy python3 tools/vfa-desktop/tests/check_bootstrap.py --manifest-path tools/vfa-desktop/Cargo.toml --toolchain stable --self-test
```

```text
rtk proxy python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path tools/vfa-tui/Cargo.toml --consumer-manifest tools/vfa-desktop/Cargo.toml --self-test
```

```text
rtk proxy python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path tools/vfa-tui/Cargo.toml --self-test
```

```text
rtk proxy python3 .kiro/specs/gpui-desktop/verify.py --tasks --self-test
```

```text
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --lib engine::runtime::tests -j 4
```

```text
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --test runtime_bridge -j 4
```

```text
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-default-features --lib engine::runtime::tests -j 4
```

```text
rtk proxy cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-default-features --test runtime_bridge -j 4
```

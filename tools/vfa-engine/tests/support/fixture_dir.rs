//! Deterministic compiled test fixtures under the Cargo target directory.
//!
//! A helper binary is compiled once per distinct source and published at a path
//! derived from that source's SHA-256, under `CARGO_TARGET_DIR` when it is an
//! absolute path and `<manifest>/target` otherwise (the same resolution as
//! tests/process_contracts.rs). Nothing lives in a per-process tempdir held by a
//! static, which Rust never drops: repeated runs reuse one file instead of
//! leaking a directory each, and the source tree is never written.

use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn artifact_root() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("target"))
}

/// Compile `source` as a standalone edition-2021 binary and return its path,
/// `<root>/vfa-test-fixtures/<group>/<digest>/<name><EXE_SUFFIX>`. The digest
/// covers the compiler's own `rustc -vV` report (version, host target), so a
/// toolchain change compiles afresh. Concurrent test processes only race to
/// publish identical bytes: each compiles inside its own scratch directory
/// (removed on return or unwind) and renames the result into place; a binary
/// that is already published is kept as is. A compile killed outright leaves
/// its `.tmp*` scratch directory behind in the digest directory.
pub fn compiled_helper(group: &str, name: &str, crate_name: &str, source: &str) -> PathBuf {
    let edition = "--edition=2021";
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| OsString::from("rustc"));
    let version = Command::new(&rustc)
        .arg("-vV")
        .output()
        .expect("an installed compiler is required; never skip or install a helper compiler");
    assert!(version.status.success(), "`rustc -vV` failed");
    let version = String::from_utf8_lossy(&version.stdout);
    let mut hasher = Sha256::new();
    for part in [edition, crate_name, version.as_ref(), source] {
        hasher.update(part.len().to_le_bytes());
        hasher.update(part.as_bytes());
    }
    let digest: String = hasher.finalize()[..12]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let directory = artifact_root()
        .join("vfa-test-fixtures")
        .join(group)
        .join(digest);
    let executable = directory.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if executable.is_file() {
        return executable;
    }
    std::fs::create_dir_all(&directory).unwrap();
    let scratch = tempfile::tempdir_in(&directory).unwrap();
    let source_path = scratch.path().join("helper.rs");
    std::fs::write(&source_path, source).unwrap();
    let built = scratch
        .path()
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let output = Command::new(&rustc)
        .arg(edition)
        .arg(format!("--crate-name={crate_name}"))
        .arg(&source_path)
        .arg("-o")
        .arg(&built)
        .output()
        .expect("an installed compiler is required; never skip or install a helper compiler");
    assert!(
        output.status.success(),
        "helper compilation failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    match std::fs::rename(&built, &executable) {
        Ok(()) => {}
        // Another process published the same digest first (on Windows a running
        // executable cannot be replaced); its bytes come from the same source.
        Err(_) if executable.is_file() => {}
        Err(error) => panic!("helper publication failed: {error}"),
    }
    executable
}

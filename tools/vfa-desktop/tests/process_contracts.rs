//! Shared ProgramSpec contracts, not async executor or OS ownership acceptance.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

// TUI owns this source's edition-2021 formatting; Desktop uses edition 2024.
#[rustfmt::skip]
#[path = "../../vfa-engine/tests/support/process_cases.rs"]
mod process_cases;

#[test]
fn invalid_paths_arguments_and_environment_fail_without_execution() {
    process_cases::invalid_paths_arguments_and_environment_fail_without_execution();
}

#[test]
fn debug_hides_selected_environment_values_and_arguments() {
    process_cases::debug_hides_selected_environment_values_and_arguments();
}

#[cfg(any(unix, windows))]
#[test]
fn native_non_unicode_paths_and_arguments_are_preserved_but_json_fails() {
    process_cases::native_non_unicode_paths_and_arguments_are_preserved_but_json_fails();
}

#[cfg(windows)]
#[test]
fn windows_batch_files_are_not_admitted_as_shell_free_executables() {
    process_cases::windows_batch_files_are_not_admitted_as_shell_free_executables();
}

fn helper() -> process_cases::Helper {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let engine = manifest.join("../vfa-engine").canonicalize().unwrap();
    let artifacts = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| manifest.join("target"))
        .join("process-contract-fixtures");
    let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| OsString::from("rustc"));
    process_cases::Helper::compile(&engine, &artifacts, &compiler)
}

#[cfg(windows)]
#[test]
fn windows_unpaired_surrogate_executable_launches_but_json_fails() {
    process_cases::windows_unpaired_surrogate_executable_launches_but_json_fails(&helper());
}

#[cfg(windows)]
#[test]
fn windows_drive_relative_paths_are_refused() {
    process_cases::windows_drive_relative_paths_are_refused(&helper());
}

#[cfg(windows)]
#[test]
fn windows_unc_paths_keep_their_identity_and_launch() {
    process_cases::windows_unc_paths_keep_their_identity_and_launch(&helper());
}

#[test]
fn finite_program_launch_preserves_literal_inputs_and_reaps_child() {
    process_cases::finite_launch_contracts(&helper());
}

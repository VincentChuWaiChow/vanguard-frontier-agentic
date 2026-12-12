mod audit_logging;
mod catalog_loading;
mod policy_evaluation;
mod search;
mod sqlite_persistence;
// Every test here spawns POSIX utilities (sh, echo, true, false, sleep).
#[cfg(unix)]
mod subprocess;
mod workspace_scanning;

//! Presentation-free application services shared by frontend adapters.

pub mod catalog;
pub mod contracts;
pub mod evidence;
#[cfg(any(unix, windows))]
pub mod execution_manifest;
pub mod export_protocol;
pub mod findings;
pub mod governance;
pub mod helper_runtime;
pub mod operations;
pub mod profile;
pub mod runtime;
pub mod session;
pub mod snapshot;
#[cfg(any(unix, windows))]
pub mod trust;
#[cfg(any(unix, windows))]
pub mod validation;

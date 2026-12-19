#![deny(warnings)]

//! Presentation-free engine shared by the Vanguard Frontier Agentic clients:
//! catalog loading and search, federation, policy, security, workspaces, gates,
//! subprocess ownership, persistence and report services.
//!
//! It carries no terminal or windowing dependency. Optional feature
//! `report-cache` builds the legacy CLI report cache writer.

pub mod catalog;
pub mod clock;
pub mod engine;
pub mod error;
pub mod federation;
/// Public only so native integration tests can observe the same identity;
/// not part of the engine's supported API.
#[cfg(windows)]
#[doc(hidden)]
pub mod fs_identity;
pub mod gates;
pub mod headless;
pub mod models;
pub mod paths;
pub mod persistence;
pub mod policy;
pub mod search;
pub mod security;
pub mod subprocess;
pub mod workspace;

#[cfg(test)]
pub mod test_fixtures;

#![deny(warnings)]

// The library API is internal and not covered by semver guarantees (see README).
// Domain modules live in the `vfa-engine` crate and are re-exported here under
// their previous paths, so `crate::models::...` and `vfa_tui::headless::...`
// keep resolving. The default `terminal` feature preserves the existing CLI/TUI
// surface without leaking its dependencies into consumers that disable it.
pub use vfa_engine::{
    catalog, clock, engine, error, federation, gates, headless, models, paths, persistence,
    policy, search, security, subprocess, workspace,
};

#[cfg(feature = "terminal")]
pub mod app;
#[cfg(feature = "terminal")]
pub mod cli;
#[cfg(feature = "terminal")]
pub mod logging;
#[cfg(feature = "terminal")]
pub mod report;
#[cfg(feature = "terminal")]
pub mod ui;

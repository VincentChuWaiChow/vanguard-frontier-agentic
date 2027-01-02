//! How the Desktop starts its engine host (design D8, record task-6.6 D-1 to
//! D-3): with the journal of its private profile when that can be opened, and
//! without one otherwise. Without a journal the catalog works and nothing can
//! be run, and the reason is kept to show. Nothing here falls back to another
//! directory.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use vfa_engine::engine::evidence::EvidenceController;
use vfa_engine::engine::profile::{ProfileOwner, ProfilePaths};
use vfa_engine::engine::runtime::{EngineClient, EngineHost};
use vfa_engine::persistence::operations::OperationJournal;

/// The command-line option that names the profile directory in place of the
/// per-user one: `--profile <full path>`. A path the engine refuses leaves
/// the Desktop without a journal, never with the per-user profile.
pub const PROFILE_OPTION: &str = "--profile";

/// A started host, its client, and why it records nothing, if it does not.
pub struct EngineStart {
    pub host: EngineHost,
    pub client: EngineClient,
    pub unrecorded: Option<String>,
}

/// The choice the command line makes, from the arguments after the program's
/// name. `Err` is a command line the Desktop does not start with: an option
/// it does not know must not be read as "the per-user profile".
pub fn profile_from_arguments(
    arguments: impl IntoIterator<Item = OsString>,
) -> Result<Option<PathBuf>, String> {
    let usage = format!("Usage: vfa-desktop [{PROFILE_OPTION} <full path of a profile directory>]");
    let mut arguments = arguments.into_iter();
    let mut profile = None;
    while let Some(argument) = arguments.next() {
        if argument != PROFILE_OPTION {
            return Err(format!(
                "Unknown argument {:?}. {usage}",
                argument.to_string_lossy()
            ));
        }
        match arguments.next() {
            Some(path) if !path.is_empty() && profile.is_none() => {
                profile = Some(PathBuf::from(path));
            }
            Some(_) => return Err(format!("{PROFILE_OPTION} needs one directory. {usage}")),
            None => return Err(format!("{PROFILE_OPTION} names no directory. {usage}")),
        }
    }
    Ok(profile)
}

/// Take the profile's owner lock and open its journal for a new session.
fn open_records(profile: Option<&Path>) -> Result<EvidenceController, String> {
    let paths = ProfilePaths::resolve(profile).map_err(|error| error.to_string())?;
    let owner = ProfileOwner::acquire(paths).map_err(|error| error.to_string())?;
    let journal = OperationJournal::open(Arc::new(owner)).map_err(|error| error.to_string())?;
    EvidenceController::new_session(journal).map_err(|error| error.to_string())
}

/// Start the host with the journal of `profile`, or of the per-user profile
/// for `None`. Blocks on the profile's files: call it off the UI thread,
/// before the event loop. `Err` only when no host could be started at all.
pub fn start_engine(profile: Option<&Path>) -> Result<EngineStart, String> {
    let (started, unrecorded) = match open_records(profile) {
        Ok(controller) => (EngineHost::start_with_evidence(controller), None),
        Err(reason) => (EngineHost::start(), Some(reason)),
    };
    let (host, client) = started.map_err(|error| error.to_string())?;
    // The host checks the records of earlier sessions on its own thread, and
    // admits nothing before that has ended. Without a journal this asks
    // nothing.
    client.retry_evidence();
    Ok(EngineStart {
        host,
        client,
        unrecorded,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen(arguments: &[&str]) -> Result<Option<PathBuf>, String> {
        profile_from_arguments(arguments.iter().map(OsString::from))
    }

    #[test]
    fn only_an_empty_command_line_is_the_per_user_profile() {
        assert_eq!(chosen(&[]), Ok(None));
        assert_eq!(
            chosen(&["--profile", "/somewhere/else"]),
            Ok(Some(PathBuf::from("/somewhere/else")))
        );
        // Relative stays as written: the engine refuses it, with its reason.
        assert_eq!(
            chosen(&["--profile", "here"]),
            Ok(Some(PathBuf::from("here")))
        );
        for refused in [
            &["--profile"][..],
            &["--profile", ""],
            &["--profle", "/somewhere/else"],
            &["/somewhere/else"],
            &["--profile", "/one", "--profile", "/two"],
            &["--profile", "/one", "extra"],
        ] {
            let error = chosen(refused).expect_err("not a command line to start with");
            assert!(error.contains("Usage: vfa-desktop"), "{error}");
        }
    }
}

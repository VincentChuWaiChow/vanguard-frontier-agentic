//! Session-only trust in one revision of the code a run would execute
//! (design D2, D5 and D10, task 4.5).
//!
//! The order is fixed: [`TrustLedger::review`] returns a [`TrustPrompt`] to
//! show, [`TrustLedger::approve`] records the user's decision and launches
//! nothing, and [`TrustLedger::authorize`] lists everything again from disk
//! before it returns one launch. Trust is held in memory only. None of these
//! types can be serialized, and a prompt or launch cannot be copied.

use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use super::execution_manifest::{
    DeclaredEffect, ExecutionManifest, HelperOperation, InventoryChange, ManifestError, EXPORTER,
};
use super::helper_runtime::{
    helper_environment, node_script_path, node_spec, npm_script_spec, Helper, HelperError,
    HelperSearch, HelperSettings, COMMAND_EXTENSIONS,
};
use super::session::SourceSession;
use crate::subprocess::program::ProgramSpec;

/// What trusting a helper means. Show it with every [`TrustPrompt`].
pub const HELPER_PRIVILEGES: &str = "Trusted scripts run with your ordinary local permissions. \
    They can read and write files outside what this application shows, and they can use the \
    network. This is not a sandbox.";

/// Why the user is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustReason {
    /// No trust is held for this operation in this checkout.
    NotTrusted,
    /// Trust was held and these changes ended it.
    Changed(Vec<InventoryChange>),
}

/// How far an approval reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustScope {
    /// Every launch of this operation in this session, while nothing changes.
    Revision,
    /// The next launch only, because the inventory is incomplete.
    OneLaunch,
}

/// One trust question. Approving takes it by value, so each one is answered at
/// most once; dropping it is a refusal.
#[derive(Debug)]
#[must_use]
pub struct TrustPrompt {
    manifest: ExecutionManifest,
    reason: TrustReason,
}

impl TrustPrompt {
    /// The files, programs and uncertainties to show.
    pub fn manifest(&self) -> &ExecutionManifest {
        &self.manifest
    }
    pub fn reason(&self) -> &TrustReason {
        &self.reason
    }
    pub fn scope(&self) -> TrustScope {
        if self.manifest.is_complete() {
            TrustScope::Revision
        } else {
            TrustScope::OneLaunch
        }
    }
    pub fn effects(&self) -> &'static [DeclaredEffect] {
        self.manifest.operation().effects()
    }
    pub fn privileges(&self) -> &'static str {
        HELPER_PRIVILEGES
    }
}

/// Why nothing may be launched. Trust held for the operation is gone in every
/// case except [`Self::Arguments`], which is checked first.
#[derive(Debug, thiserror::Error)]
pub enum TrustRefusal {
    #[error("select a checkout first")]
    NoSource,
    #[error("this decision was for a checkout that is no longer selected")]
    StaleDecision,
    #[error("this run needs your trust first")]
    TrustRequired(Box<TrustPrompt>),
    #[error("what this run would execute cannot be established: {0}")]
    Unestablished(#[from] ManifestError),
    #[error("the launch was refused: {0}")]
    Arguments(&'static str),
    #[error(transparent)]
    Launch(#[from] HelperError),
}

/// One launch of a trusted operation, built from the runtime paths that were
/// just checked. Start it at once: the check is only as fresh as this value.
#[derive(Debug)]
#[must_use]
pub struct AuthorizedLaunch {
    spec: ProgramSpec,
    manifest: Arc<ExecutionManifest>,
}

impl AuthorizedLaunch {
    /// What was trusted, for the run's record.
    pub fn manifest(&self) -> &ExecutionManifest {
        &self.manifest
    }
    /// What will be started, for the run's record.
    pub fn spec(&self) -> &ProgramSpec {
        &self.spec
    }
    pub fn into_spec(self) -> ProgramSpec {
        self.spec
    }
}

/// The trust one [`SourceSession`] holds: at most one approved manifest per
/// operation. Every method drops trust for a checkout that is not selected.
///
/// `review` and `authorize` read every listed file. Call them for a requested
/// run and off a UI thread, never while the user only browses.
#[derive(Debug, Default)]
pub struct TrustLedger {
    approved: Vec<Arc<ExecutionManifest>>,
}

impl TrustLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Ok` when `operation` could be authorized now. Otherwise the refusal
    /// carries the question to put to the user, or why there is none to ask.
    pub fn review(
        &mut self,
        session: &SourceSession,
        operation: &HelperOperation,
        search: &HelperSearch,
        settings: &HelperSettings,
    ) -> Result<(), TrustRefusal> {
        let manifest = self.take(session, operation, search, settings)?;
        self.approved.push(manifest);
        Ok(())
    }

    /// Record the user's approval of exactly what `prompt` showed. Starts
    /// nothing: the run stays a separate, explicit request (R7.6).
    pub fn approve(
        &mut self,
        session: &SourceSession,
        prompt: TrustPrompt,
    ) -> Result<(), TrustRefusal> {
        let manifest = prompt.manifest;
        if !session.is_current(manifest.context()) {
            return Err(TrustRefusal::StaleDecision);
        }
        self.approved.retain(|held| {
            held.context() == manifest.context() && held.operation() != manifest.operation()
        });
        self.approved.push(Arc::new(manifest));
        Ok(())
    }

    /// Check the trust for `operation` against the disk as it is now and build
    /// its launch. An incomplete manifest's approval is used up by it.
    ///
    /// `arguments` are the export selection for a preview, the absolute plan
    /// file for an apply, and empty for a package script. `environment` is
    /// filtered by [`helper_environment`]. Its PATH is replaced by the one that
    /// was searched for the runtimes, and on Windows its PATHEXT by the default.
    pub fn authorize(
        &mut self,
        session: &SourceSession,
        operation: &HelperOperation,
        arguments: Vec<OsString>,
        search: &HelperSearch,
        settings: &HelperSettings,
        environment: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Result<AuthorizedLaunch, TrustRefusal> {
        let arguments = checked_arguments(operation, arguments)?;
        let manifest = self.take(session, operation, search, settings)?;
        let spec = launch_spec(&manifest, arguments, child_environment(environment, search))?;
        if manifest.is_complete() {
            self.approved.push(Arc::clone(&manifest));
        }
        Ok(AuthorizedLaunch { spec, manifest })
    }

    /// Take the approval for `operation` out and return it only if it still
    /// matches the disk. The caller puts it back, so every failure ends it.
    fn take(
        &mut self,
        session: &SourceSession,
        operation: &HelperOperation,
        search: &HelperSearch,
        settings: &HelperSettings,
    ) -> Result<Arc<ExecutionManifest>, TrustRefusal> {
        self.approved
            .retain(|held| session.is_current(held.context()));
        let snapshot = session.snapshot().ok_or(TrustRefusal::NoSource)?;
        let approved = self
            .approved
            .iter()
            .position(|held| held.operation() == operation)
            .map(|index| self.approved.swap_remove(index));
        let manifest = ExecutionManifest::observe(snapshot.context(), operation, search, settings)?;
        let reason = match approved {
            Some(held) if held.revision() == manifest.revision() => return Ok(held),
            Some(held) => TrustReason::Changed(manifest.changes_since(&held)),
            None => TrustReason::NotTrusted,
        };
        Err(TrustRefusal::TrustRequired(Box::new(TrustPrompt {
            manifest,
            reason,
        })))
    }
}

/// The exporter's or script's own arguments, refused where they would run a
/// different operation than the one that was trusted.
fn checked_arguments(
    operation: &HelperOperation,
    arguments: Vec<OsString>,
) -> Result<Vec<OsString>, TrustRefusal> {
    match operation {
        HelperOperation::PackageScript(_) if arguments.is_empty() => Ok(arguments),
        HelperOperation::PackageScript(_) => Err(TrustRefusal::Arguments(
            "a package script takes no arguments",
        )),
        HelperOperation::ExportPreview => {
            if arguments
                .iter()
                .any(|argument| argument.as_encoded_bytes().starts_with(b"--apply-plan"))
            {
                return Err(TrustRefusal::Arguments("a preview cannot apply a plan"));
            }
            let mut plan = vec!["--plan-json".into()];
            plan.extend(arguments);
            Ok(plan)
        }
        HelperOperation::ExportApply => match arguments.as_slice() {
            [plan] if Path::new(plan).is_absolute() => {
                Ok(vec!["--apply-plan".into(), plan.clone()])
            }
            _ => Err(TrustRefusal::Arguments(
                "applying an export takes one absolute plan file",
            )),
        },
    }
}

fn launch_spec(
    manifest: &ExecutionManifest,
    arguments: Vec<OsString>,
    environment: Vec<(OsString, OsString)>,
) -> Result<ProgramSpec, TrustRefusal> {
    let root = manifest.context().source().root();
    let listed = |helper| {
        manifest
            .runtime(helper)
            .ok_or_else(|| ManifestError::Source(format!("{helper} is not listed")))
    };
    let node = listed(Helper::Node)?;
    let spec = match manifest.operation() {
        HelperOperation::PackageScript(name) => npm_script_spec(
            &node.found,
            &listed(Helper::NpmCli)?.path,
            name,
            arguments,
            root,
            environment,
        )?,
        HelperOperation::ExportPreview | HelperOperation::ExportApply => {
            let mut argv = vec![node_script_path(&root.join(EXPORTER))?.into_os_string()];
            argv.extend(arguments);
            node_spec(&node.found, argv, root, environment)?
        }
    };
    // It is started under the name it was found by, which a version manager
    // needs, so check that the name still leads to the program that was listed.
    if spec.executable() != node.path {
        return Err(ManifestError::File {
            path: node.found.display().to_string(),
            reason: "it leads to another program now".into(),
        }
        .into());
    }
    Ok(spec)
}

/// The caller's variables without the ones that decide which program a name
/// means. Those are set to what the listing used.
fn child_environment(
    source: impl IntoIterator<Item = (OsString, OsString)>,
    search: &HelperSearch,
) -> Vec<(OsString, OsString)> {
    let mut environment = helper_environment(source.into_iter().filter(|(name, _)| {
        !["PATH", "PATHEXT"]
            .iter()
            .any(|decides| name.eq_ignore_ascii_case(decides))
    }));
    environment.extend(search.path.clone().map(|path| ("PATH".into(), path)));
    if cfg!(windows) {
        environment.push(("PATHEXT".into(), COMMAND_EXTENSIONS.join(";").into()));
    }
    environment
}

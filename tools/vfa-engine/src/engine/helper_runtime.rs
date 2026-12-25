//! Resolve the installed helper runtimes (Node, the npm CLI script, python3)
//! and build validated, shell-free launch specifications for them (design D5).
//!
//! Resolution is deterministic: it reads only the inputs it is given. Callers
//! pass the PATH value to scan ([`HelperSearch`]) and the operator's explicit
//! paths ([`HelperSettings`]); only [`HelperSearch::from_process_path`] reads
//! the ambient PATH. Resolution never runs a helper, probes a version,
//! downloads or installs anything, or rewrites a script command. A missing or
//! refused helper is an actionable [`HelperError`], never a fallback.
//!
//! `npm run` executes a trusted package script through npm's own configured
//! script shell (`cmd.exe` on Windows, `sh` on Unix). That execution is
//! disclosed here, not sandboxed; what this module guarantees is only that no
//! shell string is built from UI or catalog text on the way to Node.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::security::redact::is_secret_env_var;
use crate::subprocess::program::{ProgramError, ProgramSpec};

/// The executable file name scanned for on PATH.
#[cfg(windows)]
const NODE_NAME: &str = "node.exe";
#[cfg(not(windows))]
const NODE_NAME: &str = "node";
#[cfg(windows)]
const PYTHON3_NAME: &str = "python3.exe";
#[cfg(not(windows))]
const PYTHON3_NAME: &str = "python3";
/// Looked for only to explain a miss: it is never accepted as python3 (D5).
#[cfg(windows)]
const PYTHON_ALIAS_NAME: &str = "python.exe";
#[cfg(not(windows))]
const PYTHON_ALIAS_NAME: &str = "python";
/// The npm launcher looked for on PATH by the last npm CLI candidate, on every
/// OS: exactly this name, never `npm.cmd`.
const NPM_LAUNCHER_NAME: &str = "npm";
/// The file name the PATH npm launcher must canonicalize to.
const NPM_CLI_NAME: &str = "npm-cli.js";

/// The PATH value to scan. Resolution never reads the environment itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelperSearch {
    pub path: Option<OsString>,
}

impl HelperSearch {
    pub fn new(path: Option<OsString>) -> Self {
        Self { path }
    }

    /// The one production constructor that reads ambient state: this process's PATH.
    pub fn from_process_path() -> Self {
        Self::new(std::env::var_os("PATH"))
    }
}

/// Explicit operator overrides. A setting that is present always wins over the
/// PATH scan and is never silently replaced by it when it fails.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelperSettings {
    pub node: Option<PathBuf>,
    pub npm_cli: Option<PathBuf>,
    pub python3: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Helper {
    Node,
    NpmCli,
    Python3,
}

impl Helper {
    fn label(self) -> &'static str {
        match self {
            Self::Node => "Node.js (node)",
            Self::NpmCli => "the npm CLI script (npm-cli.js)",
            Self::Python3 => "Python 3 (python3)",
        }
    }

    /// The correction. It names no operator setting: none exists yet, only the
    /// [`HelperSettings`] API, so an explicit path is offered only "where the
    /// caller supports one".
    fn remedy(self) -> &'static str {
        match self {
            Self::Node => {
                "Install Node.js yourself and put its directory on PATH, or configure an explicit \
                 path to the node executable where the caller supports one"
            }
            Self::NpmCli => {
                "Install Node.js with its bundled npm yourself, or configure an explicit path to \
                 npm's bin/npm-cli.js where the caller supports one"
            }
            Self::Python3 => {
                "Install Python 3 yourself so that python3 is on PATH, or configure an explicit \
                 path to a real Python 3 executable where the caller supports one"
            }
        }
    }
}

impl fmt::Display for Helper {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// Why one candidate location was not used.
#[derive(Debug)]
pub enum CandidateRejection {
    /// Nothing exists at the location.
    Missing,
    /// The PATH entry is not absolute, so it was skipped without being probed.
    RelativeEntry,
    /// A Windows App Execution Alias under `Microsoft\WindowsApps`, such as the
    /// "Python was not found" stub; refused before it is resolved or run.
    AppExecutionAlias,
    /// Present, but not an accepted name for this helper (`python.exe` for python3).
    NotAccepted,
    /// Present, but not a regular file.
    NotAFile,
    /// A PATH `npm` launcher whose canonical target is not named `npm-cli.js`,
    /// such as the `sh` launcher script beside `node.exe` on Windows; never run.
    NotNpmCli,
    /// Present, but refused by native launch admission.
    Program(ProgramError),
    /// The explicit setting, refused by native launch admission; the error's
    /// kind carries the admission error.
    ExplicitSetting,
}

/// One location checked during resolution, in search order.
#[derive(Debug)]
pub struct SearchedCandidate {
    pub path: PathBuf,
    pub rejection: CandidateRejection,
}

#[derive(Debug, thiserror::Error)]
pub enum HelperErrorKind {
    #[error("it was not found")]
    NotFound,
    #[error("it was refused: {reason}")]
    Refused { reason: &'static str },
    #[error("it was rejected by native launch admission: {0}")]
    Program(ProgramError),
    /// The launch's working directory, not the helper, was refused by native
    /// launch admission (relative, NUL, unresolvable or not a directory). Its
    /// message names no install remedy, since the helper itself is fine.
    #[error("the working directory was rejected by native launch admission: {0}")]
    WorkingDirectory(ProgramError),
}

impl HelperErrorKind {
    /// Classify an admission error from a launch whose executable is the
    /// helper: one about the working directory is [`Self::WorkingDirectory`].
    fn from_launch(error: ProgramError) -> Self {
        let about_directory = matches!(
            &error,
            ProgramError::NotDirectory
                | ProgramError::RelativePath {
                    field: WORKING_DIRECTORY_FIELD
                }
                | ProgramError::Nul {
                    field: WORKING_DIRECTORY_FIELD
                }
                | ProgramError::Path {
                    field: WORKING_DIRECTORY_FIELD,
                    ..
                }
        );
        if about_directory {
            Self::WorkingDirectory(error)
        } else {
            Self::Program(error)
        }
    }
}

/// The `field` [`ProgramSpec`] names in its working-directory errors.
const WORKING_DIRECTORY_FIELD: &str = "working directory";

/// An actionable prerequisite error (R7.3). Display names the helper, the
/// reason and the correction; it never includes environment values or the
/// searched paths (those come from PATH and stay in [`Self::searched`]).
/// The kind is part of this message, so it is not repeated as a source.
#[derive(Debug, thiserror::Error)]
#[error("{}", describe(*.helper, .kind, .searched))]
pub struct HelperError {
    helper: Helper,
    kind: HelperErrorKind,
    searched: Vec<SearchedCandidate>,
}

impl HelperError {
    fn new(helper: Helper, kind: HelperErrorKind, searched: Vec<SearchedCandidate>) -> Self {
        Self {
            helper,
            kind,
            searched,
        }
    }

    pub fn helper(&self) -> Helper {
        self.helper
    }
    pub fn kind(&self) -> &HelperErrorKind {
        &self.kind
    }
    /// Every candidate location checked, in order, with why it was not used.
    pub fn searched(&self) -> &[SearchedCandidate] {
        &self.searched
    }
}

fn describe(helper: Helper, kind: &HelperErrorKind, searched: &[SearchedCandidate]) -> String {
    if let HelperErrorKind::WorkingDirectory(_) = kind {
        // The helper is not at fault: no install remedy.
        return format!(
            "The {helper} launch was not started: {kind}. Select an existing workspace \
             directory and try again."
        );
    }
    let mut text = format!("{helper} is required but {kind}");
    if !searched.is_empty() {
        text.push_str(&format!(
            " ({} candidate location(s) checked)",
            searched.len()
        ));
    }
    text.push('.');
    if searched
        .iter()
        .any(|candidate| matches!(candidate.rejection, CandidateRejection::NotAccepted))
    {
        text.push_str(&format!(
            " {PYTHON_ALIAS_NAME} was found but is not accepted as {PYTHON3_NAME}; no alias is \
             created and no script command is rewritten."
        ));
    }
    text.push_str(&format!(
        " {}. Nothing is downloaded or installed automatically.",
        helper.remedy()
    ));
    text
}

/// A helper path that passed resolution: canonical, absolute, a regular file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedHelper {
    helper: Helper,
    path: PathBuf,
    found: PathBuf,
}

impl ResolvedHelper {
    pub fn helper(&self) -> Helper {
        self.helper
    }
    /// The canonical path (on Windows, a `\\?\` verbatim path).
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Where it was found, before any link was followed. A version manager's
    /// launcher works only when it is started under this name.
    pub fn found(&self) -> &Path {
        &self.found
    }
}

/// Resolve Node: the explicit setting, else the first admissible `node` on PATH.
pub fn resolve_node(
    search: &HelperSearch,
    settings: &HelperSettings,
) -> Result<ResolvedHelper, HelperError> {
    resolve_executable(
        Helper::Node,
        NODE_NAME,
        search,
        settings.node.as_deref(),
        false,
    )
}

/// Resolve python3: the explicit setting, else the first admissible `python3`
/// on PATH. `python.exe`/`python` is never accepted in its place, and on
/// Windows an App Execution Alias under `Microsoft\WindowsApps` is refused.
pub fn resolve_python3(
    search: &HelperSearch,
    settings: &HelperSettings,
) -> Result<ResolvedHelper, HelperError> {
    resolve_executable(
        Helper::Python3,
        PYTHON3_NAME,
        search,
        settings.python3.as_deref(),
        true,
    )
}

/// Resolve the npm CLI script: the explicit setting, else beside the canonical
/// Node, first in the Windows layout `<node dir>\node_modules\npm\bin\npm-cli.js`,
/// then in the Unix prefix layout `<node dir>/../lib/node_modules/npm/bin/npm-cli.js`,
/// and last the first absolute PATH entry holding a file named exactly `npm`
/// whose canonical target is a regular file named `npm-cli.js`. nvm, Homebrew,
/// the CI tool cache and Debian's apt package (`/usr/bin/npm` ->
/// `/usr/share/nodejs/npm/bin/npm-cli.js`, which neither layout finds) all link
/// `npm` that way. On Windows the PATH `npm` beside `node.exe` is a `sh`
/// script, so it is listed as searched and refused. Every candidate is checked
/// on every OS, and nothing is run.
pub fn resolve_npm_cli(
    node: &ResolvedHelper,
    search: &HelperSearch,
    settings: &HelperSettings,
) -> Result<ResolvedHelper, HelperError> {
    if let Some(explicit) = settings.npm_cli.as_deref() {
        return admit_script(explicit).map_err(|rejection| script_error(explicit, rejection));
    }
    let mut searched = Vec::new();
    // Parents, not `..` joins: a verbatim path does not normalize `..`.
    let node_dir = node.path.parent();
    let layouts = [
        node_dir.map(|dir| {
            dir.join("node_modules")
                .join("npm")
                .join("bin")
                .join("npm-cli.js")
        }),
        node_dir.and_then(Path::parent).map(|prefix| {
            prefix
                .join("lib")
                .join("node_modules")
                .join("npm")
                .join("bin")
                .join("npm-cli.js")
        }),
    ];
    for candidate in layouts.into_iter().flatten() {
        if std::fs::symlink_metadata(&candidate).is_err() {
            searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::Missing,
            });
            continue;
        }
        match admit_script(&candidate) {
            Ok(resolved) => return Ok(resolved),
            Err(rejection) => searched.push(SearchedCandidate {
                path: candidate,
                rejection,
            }),
        }
    }
    for entry in path_entries(search) {
        let candidate = entry.join(NPM_LAUNCHER_NAME);
        if !entry.is_absolute() {
            searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::RelativeEntry,
            });
            continue;
        }
        if std::fs::symlink_metadata(&candidate).is_err() {
            searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::Missing,
            });
            continue;
        }
        match admit_script(&candidate) {
            Ok(resolved) if resolved.path.file_name() == Some(OsStr::new(NPM_CLI_NAME)) => {
                return Ok(resolved)
            }
            Ok(_) => searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::NotNpmCli,
            }),
            Err(rejection) => searched.push(SearchedCandidate {
                path: candidate,
                rejection,
            }),
        }
    }
    Err(HelperError::new(
        Helper::NpmCli,
        HelperErrorKind::NotFound,
        searched,
    ))
}

/// The extensions `cmd.exe` tries for a command typed without one: the default
/// `PATHEXT`, in its order. A launch passes exactly these to its child.
#[cfg(windows)]
pub(crate) const COMMAND_EXTENSIONS: &[&str] = &[
    ".com", ".exe", ".bat", ".cmd", ".vbs", ".vbe", ".js", ".jse", ".wsf", ".wsh", ".msc",
];
#[cfg(not(windows))]
pub(crate) const COMMAND_EXTENSIONS: &[&str] = &[""];

/// What starts when a package script of `checkout` calls `helper` by name.
///
/// npm puts the `node_modules/.bin` of the checkout and of every directory
/// above it before PATH (`set-path.js` in its `run-script` package), `cmd.exe`
/// looks in the current directory before all of them, and a relative PATH entry
/// counts from that directory. So this can be another program than
/// [`resolve_node`], [`resolve_npm_cli`] or [`resolve_python3`] returns.
/// Nothing is refused or run here. `None` when nothing has that name.
pub(crate) fn find_from_package_script(
    helper: Helper,
    checkout: &Path,
    search: &HelperSearch,
) -> Option<ResolvedHelper> {
    let name = match helper {
        Helper::Node => "node",
        Helper::NpmCli => NPM_LAUNCHER_NAME,
        Helper::Python3 => "python3",
    };
    let current = cfg!(windows).then(|| checkout.to_path_buf());
    let installed = checkout
        .ancestors()
        .map(|directory| directory.join("node_modules").join(".bin"));
    let on_path = path_entries(search)
        .into_iter()
        .map(|entry| checkout.join(entry));
    let found = current
        .into_iter()
        .chain(installed)
        .chain(on_path)
        .flat_map(|directory| {
            COMMAND_EXTENSIONS
                .iter()
                .map(move |extension| directory.join(format!("{name}{extension}")))
        })
        .find(|candidate| shell_would_start(candidate))?;
    Some(ResolvedHelper {
        helper,
        path: std::fs::canonicalize(&found).unwrap_or_else(|_| found.clone()),
        found,
    })
}

#[cfg(unix)]
fn shell_would_start(candidate: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(candidate)
        .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
}

/// Links are not followed: an App Execution Alias cannot be, and still starts.
#[cfg(not(unix))]
fn shell_would_start(candidate: &Path) -> bool {
    std::fs::symlink_metadata(candidate).is_ok_and(|found| !found.is_dir())
}

/// The PATH entries to scan, in order, relative ones included.
fn path_entries(search: &HelperSearch) -> Vec<PathBuf> {
    search
        .path
        .as_deref()
        .map(|path| std::env::split_paths(path).collect())
        .unwrap_or_default()
}

/// An absolute npm CLI path that canonicalizes to a regular file.
fn admit_script(path: &Path) -> Result<ResolvedHelper, CandidateRejection> {
    if !path.is_absolute() {
        return Err(CandidateRejection::Program(ProgramError::RelativePath {
            field: "npm CLI",
        }));
    }
    let canonical = std::fs::canonicalize(path).map_err(|source| {
        CandidateRejection::Program(ProgramError::Path {
            field: "npm CLI",
            source,
        })
    })?;
    if !std::fs::metadata(&canonical).is_ok_and(|metadata| metadata.is_file()) {
        return Err(CandidateRejection::NotAFile);
    }
    Ok(ResolvedHelper {
        helper: Helper::NpmCli,
        path: canonical,
        found: path.to_path_buf(),
    })
}

fn script_error(path: &Path, rejection: CandidateRejection) -> HelperError {
    match rejection {
        CandidateRejection::Program(error) => {
            HelperError::new(Helper::NpmCli, HelperErrorKind::Program(error), vec![])
        }
        rejection => HelperError::new(
            Helper::NpmCli,
            HelperErrorKind::Refused {
                reason: "the npm CLI path must name a regular file",
            },
            vec![SearchedCandidate {
                path: path.to_path_buf(),
                rejection,
            }],
        ),
    }
}

fn resolve_executable(
    helper: Helper,
    name: &str,
    search: &HelperSearch,
    explicit: Option<&Path>,
    refuse_app_alias: bool,
) -> Result<ResolvedHelper, HelperError> {
    if let Some(explicit) = explicit {
        if refuse_app_alias && is_app_execution_alias(explicit) {
            return Err(HelperError::new(
                helper,
                HelperErrorKind::Refused {
                    reason: APP_ALIAS_REASON,
                },
                vec![SearchedCandidate {
                    path: explicit.to_path_buf(),
                    rejection: CandidateRejection::AppExecutionAlias,
                }],
            ));
        }
        return admit_executable(helper, explicit).map_err(|error| {
            HelperError::new(
                helper,
                HelperErrorKind::Program(error),
                vec![SearchedCandidate {
                    path: explicit.to_path_buf(),
                    rejection: CandidateRejection::ExplicitSetting,
                }],
            )
        });
    }

    let mut searched = Vec::new();
    let mut refused_alias = false;
    let entries = path_entries(search);
    for entry in &entries {
        let candidate = entry.join(name);
        if !entry.is_absolute() {
            searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::RelativeEntry,
            });
            continue;
        }
        // Presence without following links or resolving App Execution Aliases.
        if std::fs::symlink_metadata(&candidate).is_err() {
            searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::Missing,
            });
            continue;
        }
        // Checked on the unresolved path, before any canonicalization.
        if refuse_app_alias && is_app_execution_alias(&candidate) {
            refused_alias = true;
            searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::AppExecutionAlias,
            });
            continue;
        }
        match admit_executable(helper, &candidate) {
            Ok(resolved) => return Ok(resolved),
            Err(error) => searched.push(SearchedCandidate {
                path: candidate,
                rejection: CandidateRejection::Program(error),
            }),
        }
    }
    if helper == Helper::Python3 {
        // Only to explain the miss: python.exe/python is never admitted.
        for entry in entries.iter().filter(|entry| entry.is_absolute()) {
            let alias = entry.join(PYTHON_ALIAS_NAME);
            if std::fs::symlink_metadata(&alias).is_ok() {
                searched.push(SearchedCandidate {
                    path: alias,
                    rejection: CandidateRejection::NotAccepted,
                });
            }
        }
    }
    let kind = if refused_alias {
        HelperErrorKind::Refused {
            reason: APP_ALIAS_REASON,
        }
    } else {
        HelperErrorKind::NotFound
    };
    Err(HelperError::new(helper, kind, searched))
}

const APP_ALIAS_REASON: &str = "only a Windows App Execution Alias stub under \
    Microsoft\\WindowsApps was found, which is not a real Python 3 installation";

/// ProgramSpec admission: absolute, canonicalized, a regular file, and on
/// Windows a native `.exe` (a `.cmd`/`.bat` is refused, never run).
fn admit_executable(helper: Helper, candidate: &Path) -> Result<ResolvedHelper, ProgramError> {
    let directory = candidate.parent().unwrap_or(candidate);
    let spec = ProgramSpec::resolve(candidate, Vec::new(), directory, Vec::new())?;
    Ok(ResolvedHelper {
        helper,
        path: spec.executable().to_path_buf(),
        found: candidate.to_path_buf(),
    })
}

/// True when the unresolved path contains the component sequence
/// `Microsoft\WindowsApps` (ASCII case-insensitive), home of the App Execution
/// Alias stubs. Always false off Windows.
pub(crate) fn is_app_execution_alias(path: &Path) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let names: Vec<&OsStr> = path
        .components()
        .filter_map(|component| match component {
            std::path::Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect();
    names.windows(2).any(|pair| {
        pair[0].eq_ignore_ascii_case("Microsoft") && pair[1].eq_ignore_ascii_case("WindowsApps")
    })
}

/// Variables a helper child keeps (R15.5). Host evidence (Windows 11, Node
/// 24.15.0, npm 11.17.0): `node --version` runs with an empty environment, but
/// any JavaScript aborts in Node's CSPRNG initialization without `SystemRoot`;
/// `npm run` needs `PATH` to spawn `cmd.exe` and the script's own commands;
/// without `TEMP`/`TMP`, `os.tmpdir()` falls back to `%SystemRoot%\temp`;
/// without `LOCALAPPDATA`, npm moves its cache to `%USERPROFILE%\npm-cache`.
/// `ComSpec` is honoured by npm as the script shell; the rest are inert system
/// descriptors kept for scripts. The Unix list is not host-verified here.
#[cfg(windows)]
const ENVIRONMENT_ALLOWLIST: &[&str] = &[
    "PATH",
    "SystemRoot",
    "SystemDrive",
    "windir",
    "ComSpec",
    "PATHEXT",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "HOMEDRIVE",
    "HOMEPATH",
    "ProgramData",
    "NUMBER_OF_PROCESSORS",
    "PROCESSOR_ARCHITECTURE",
    "OS",
];
#[cfg(not(windows))]
const ENVIRONMENT_ALLOWLIST: &[&str] = &[
    "PATH", "HOME", "TMPDIR", "LANG", "LC_ALL", "LC_CTYPE", "USER", "LOGNAME", "SHELL", "TERM",
];

/// Keep only allowlisted, non-secret variables from `source`, in source order.
/// On Windows names match case-insensitively, keep the source's spelling and
/// are deduplicated case-insensitively (the first wins). Non-Unicode names
/// are dropped. The result is meant for [`ProgramSpec`], which still rejects
/// any non-identifier or secret name itself.
pub fn helper_environment(
    source: impl IntoIterator<Item = (OsString, OsString)>,
) -> Vec<(OsString, OsString)> {
    let mut seen = BTreeSet::new();
    let mut kept = Vec::new();
    for (name, value) in source {
        let Some(text) = name.to_str() else { continue };
        let Some(allowed) = ENVIRONMENT_ALLOWLIST
            .iter()
            .find(|allowed| names_match(allowed, text))
        else {
            continue;
        };
        if is_secret_env_var(text) || !seen.insert(*allowed) {
            continue;
        }
        kept.push((name, value));
    }
    kept
}

fn names_match(allowed: &str, name: &str) -> bool {
    if cfg!(windows) {
        allowed.eq_ignore_ascii_case(name)
    } else {
        allowed == name
    }
}

/// Keep, in source order, every variable from `source` that [`ProgramSpec`]
/// admits: a portable ASCII identifier name (`[A-Za-z_][A-Za-z0-9_]*`) that is
/// not secret-named, with no NUL in its value, deduplicated case-insensitively
/// on Windows and exactly elsewhere (the first wins). There is no allowlist,
/// unlike [`helper_environment`]: given
/// [`sanitized_child_env`](crate::security::redact::sanitized_child_env), it
/// keeps what a bare-name launch passed except the names `ProgramSpec` refuses,
/// such as `ProgramFiles(x86)` or Windows' hidden `=C:` entries.
pub fn admissible_environment(
    source: impl IntoIterator<Item = (OsString, OsString)>,
) -> Vec<(OsString, OsString)> {
    let mut seen = BTreeSet::new();
    let mut kept = Vec::new();
    for (name, value) in source {
        let Some(text) = name.to_str() else { continue };
        let identifier = text
            .bytes()
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
        if !identifier || is_secret_env_var(text) || value.as_encoded_bytes().contains(&0) {
            continue;
        }
        let identity = if cfg!(windows) {
            text.to_ascii_uppercase()
        } else {
            text.to_owned()
        };
        if seen.insert(identity) {
            kept.push((name, value));
        }
    }
    kept
}

/// A Node launch with structured argv; no shell and no PATH lookup. An
/// admission error about `working_directory` is
/// [`HelperErrorKind::WorkingDirectory`], whose message carries no Node
/// install remedy; any other admission error is [`HelperErrorKind::Program`].
pub fn node_spec(
    node: &Path,
    arguments: Vec<OsString>,
    working_directory: &Path,
    environment: Vec<(OsString, OsString)>,
) -> Result<ProgramSpec, HelperError> {
    ProgramSpec::resolve(node, arguments, working_directory, environment).map_err(|error| {
        HelperError::new(Helper::Node, HelperErrorKind::from_launch(error), vec![])
    })
}

/// `node <npm-cli.js> run <script> [-- <script_args>...]`. The script name must
/// be a plain identifier (ASCII alphanumerics, `:`, `-`, `_`, `.`; not starting
/// with `-`), so it can never become an npm option or shell text. Paths and
/// script arguments are passed as native argv without identifier rules; npm then
/// hands the arguments to the package script through its configured shell. A
/// script argument holding a carriage return or line feed is refused: on the
/// Windows reference host cmd.exe, npm's script shell, cut the argument at the
/// line break and silently dropped every argument after it (exit 0).
pub fn npm_script_spec(
    node: &Path,
    npm_cli: &Path,
    script: &str,
    script_arguments: Vec<OsString>,
    working_directory: &Path,
    environment: Vec<(OsString, OsString)>,
) -> Result<ProgramSpec, HelperError> {
    validate_script_name(script)?;
    validate_script_arguments(&script_arguments)?;
    let resolved = admit_script(npm_cli).map_err(|rejection| script_error(npm_cli, rejection))?;
    let cli = node_script_path(&resolved.path)?;
    let mut arguments = vec![cli.into_os_string(), "run".into(), script.into()];
    if !script_arguments.is_empty() {
        arguments.push("--".into());
        arguments.extend(script_arguments);
    }
    node_spec(node, arguments, working_directory, environment)
}

/// `node <npm-cli.js> <arguments...>`: npm with its own arguments passed
/// through unchanged, for example `run <script>` or `test`. Every argument
/// holding a carriage return or line feed is refused, for the reason given on
/// [`npm_script_spec`]; nothing else is checked, as npm itself parses them.
pub fn npm_cli_spec(
    node: &Path,
    npm_cli: &Path,
    arguments: Vec<OsString>,
    working_directory: &Path,
    environment: Vec<(OsString, OsString)>,
) -> Result<ProgramSpec, HelperError> {
    validate_script_arguments(&arguments)?;
    let resolved = admit_script(npm_cli).map_err(|rejection| script_error(npm_cli, rejection))?;
    let mut argv = vec![node_script_path(&resolved.path)?.into_os_string()];
    argv.extend(arguments);
    node_spec(node, argv, working_directory, environment)
}

/// The launch for a `node` or `npm` command through the resolver, or `Ok(None)`
/// for any other command, which the caller keeps launching as before.
///
/// The command name is compared exactly: `node.exe`, `npm.cmd` or a path is
/// not recognised and gets `Ok(None)`. `node` becomes the resolved Node with
/// `arguments`; `npm` becomes [`npm_cli_spec`] with `arguments` unchanged, and
/// a carriage return or line feed in any of them is refused before anything
/// is resolved. A missing or refused helper is an actionable [`HelperError`]
/// (R7.3), and nothing may be started in its place. `working_directory` must
/// be absolute, and `environment` must already be admissible (see
/// [`admissible_environment`]).
pub fn helper_launch(
    command: &str,
    arguments: &[String],
    working_directory: &Path,
    search: &HelperSearch,
    settings: &HelperSettings,
    environment: Vec<(OsString, OsString)>,
) -> Result<Option<ProgramSpec>, HelperError> {
    let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    match command {
        "node" => {
            let node = resolve_node(search, settings)?;
            node_spec(node.path(), arguments, working_directory, environment).map(Some)
        }
        "npm" => {
            validate_script_arguments(&arguments)?;
            let node = resolve_node(search, settings)?;
            let cli = resolve_npm_cli(&node, search, settings)?;
            npm_cli_spec(
                node.path(),
                cli.path(),
                arguments,
                working_directory,
                environment,
            )
            .map(Some)
        }
        _ => Ok(None),
    }
}

/// Refuse a script argument that the script shell would not pass intact. Only
/// CR and LF are refused; every other byte, including `&`, `%`, `^`, quotes
/// and non-ASCII text, was observed to reach the script unchanged.
pub fn validate_script_arguments(arguments: &[OsString]) -> Result<(), HelperError> {
    let breaks_line = |argument: &OsString| {
        argument
            .as_encoded_bytes()
            .iter()
            .any(|byte| matches!(byte, b'\r' | b'\n'))
    };
    if arguments.iter().any(breaks_line) {
        return Err(HelperError::new(
            Helper::NpmCli,
            HelperErrorKind::Refused {
                reason: "an npm script argument must not contain a carriage return or line feed",
            },
            vec![],
        ));
    }
    Ok(())
}

/// Refuse any npm script name that is not a plain identifier.
pub fn validate_script_name(script: &str) -> Result<(), HelperError> {
    let valid = !script.is_empty()
        && !script.starts_with('-')
        && script
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_' | b'.'));
    if valid {
        Ok(())
    } else {
        Err(HelperError::new(
            Helper::NpmCli,
            HelperErrorKind::Refused {
                reason: "the npm script name must be a plain identifier (ASCII letters, digits, \
                         ':', '-', '_', '.'; not starting with '-')",
            },
            vec![],
        ))
    }
}

/// The form of a canonical script path that Node can open.
///
/// Host evidence (Windows 11, Node 24.15.0, npm 11.17.0): Node itself launches
/// from a `\\?\` verbatim executable path, but given `\\?\C:\...\npm-cli.js`
/// npm fails at startup in `fs.realpathSync` with `EISDIR: illegal operation on
/// a directory, lstat 'C:'`. The same path without the prefix works, and so
/// does `npm run` from a verbatim working directory. So a verbatim drive path
/// loses its `\\?\` prefix and a verbatim UNC path becomes `\\server\share`;
/// the result must canonicalize back to the same canonical path, or it is
/// refused (Win32 normalization such as trailing dots or spaces would change
/// the file it names). Other verbatim forms have no plain spelling: refused.
#[cfg(windows)]
pub fn node_script_path(canonical: &Path) -> Result<PathBuf, HelperError> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Component, Prefix};

    let refused =
        |reason| HelperError::new(Helper::NpmCli, HelperErrorKind::Refused { reason }, vec![]);
    let wide: Vec<u16> = canonical.as_os_str().encode_wide().collect();
    let plain = match canonical.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            // `\\?\C:\...` -> `C:\...`
            Prefix::VerbatimDisk(_) => PathBuf::from(OsString::from_wide(&wide[4..])),
            // `\\?\UNC\server\share\...` -> `\\server\share\...`
            Prefix::VerbatimUNC(..) => {
                let mut unc = vec![u16::from(b'\\')];
                unc.extend_from_slice(&wide[7..]);
                PathBuf::from(OsString::from_wide(&unc))
            }
            Prefix::Verbatim(_) | Prefix::DeviceNS(_) => {
                return Err(refused(
                    "the npm CLI path has no drive-letter or UNC spelling that Node can open",
                ))
            }
            Prefix::Disk(_) | Prefix::UNC(..) => canonical.to_path_buf(),
        },
        _ => canonical.to_path_buf(),
    };
    match std::fs::canonicalize(&plain) {
        Ok(again) if again == canonical => Ok(plain),
        _ => Err(refused(
            "the npm CLI path does not keep its identity without the verbatim prefix",
        )),
    }
}

/// The form of a canonical script path that Node can open: unchanged off Windows.
#[cfg(not(windows))]
pub fn node_script_path(canonical: &Path) -> Result<PathBuf, HelperError> {
    Ok(canonical.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_names_accept_plain_identifiers_only() {
        for good in ["validate", "validate:mods", "test-fuzz", "a_b.c", "x1"] {
            assert!(validate_script_name(good).is_ok(), "{good}");
        }
        for bad in [
            "",
            "-x",
            "--prefix=x",
            "validate & calc",
            "a b",
            "a;b",
            "$(x)",
            "a|b",
            "é",
            "a\"b",
            "%PATH%",
            "a\\b",
        ] {
            let error = validate_script_name(bad).unwrap_err();
            assert!(
                matches!(error.kind(), HelperErrorKind::Refused { .. }),
                "{bad}"
            );
        }
    }

    #[test]
    fn script_arguments_with_line_breaks_are_refused_before_anything_resolves() {
        let missing = Path::new("/nonexistent/helper");
        for bad in ["x\necho INJECTED", "x\r\necho INJECTED", "tail\r", "\n"] {
            let error = npm_script_spec(
                missing,
                missing,
                "echo-argv",
                vec![OsString::from("ok"), OsString::from(bad)],
                missing,
                vec![],
            )
            .unwrap_err();
            assert!(
                matches!(error.kind(), HelperErrorKind::Refused { reason } if reason.contains("line feed")),
                "{bad:?}: {error}"
            );
        }
        for good in ["a b", "q\"uote", "x&y", "%PATH%", "c^d", "東京 é", "\t", ""] {
            assert!(
                validate_script_arguments(&[OsString::from(good)]).is_ok(),
                "{good:?}"
            );
        }
    }

    #[test]
    fn app_alias_detection_needs_the_component_sequence() {
        let stub = Path::new(r"C:\Users\x\AppData\Local\Microsoft\WindowsApps\python3.exe");
        let upper = Path::new(r"C:\U\APPDATA\LOCAL\MICROSOFT\WINDOWSAPPS\python3.exe");
        let program_files = Path::new(r"C:\Program Files\WindowsApps\Python\python3.exe");
        let joined = Path::new(r"C:\MicrosoftWindowsApps\python3.exe");
        assert_eq!(is_app_execution_alias(stub), cfg!(windows));
        assert_eq!(is_app_execution_alias(upper), cfg!(windows));
        assert!(!is_app_execution_alias(program_files));
        assert!(!is_app_execution_alias(joined));
    }

    #[cfg(windows)]
    #[test]
    fn environment_names_match_case_insensitively_and_dedupe() {
        let kept = helper_environment([
            (OsString::from("Path"), OsString::from("a")),
            (OsString::from("PATH"), OsString::from("b")),
            (OsString::from("systemroot"), OsString::from("c")),
        ]);
        assert_eq!(
            kept,
            vec![
                (OsString::from("Path"), OsString::from("a")),
                (OsString::from("systemroot"), OsString::from("c")),
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn verbatim_drive_paths_lose_only_their_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("cli é 名.js");
        std::fs::write(&file, "").unwrap();
        let canonical = std::fs::canonicalize(&file).unwrap();
        assert!(canonical.as_os_str().to_string_lossy().starts_with(r"\\?\"));
        let plain = node_script_path(&canonical).unwrap();
        assert!(!plain.as_os_str().to_string_lossy().starts_with(r"\\?\"));
        assert_eq!(std::fs::canonicalize(&plain).unwrap(), canonical);
    }

    #[test]
    fn display_carries_the_remedy_and_no_paths() {
        let error = HelperError::new(
            Helper::Python3,
            HelperErrorKind::NotFound,
            vec![SearchedCandidate {
                path: PathBuf::from("/secret-looking/dir/python"),
                rejection: CandidateRejection::NotAccepted,
            }],
        );
        let text = error.to_string();
        assert!(text.contains("Install Python 3 yourself"), "{text}");
        assert!(
            text.contains("configure an explicit path to a real Python 3 executable where the caller supports one"),
            "{text}"
        );
        // No operator setting exists yet, so none may be promised.
        assert!(!text.contains("setting"), "{text}");
        assert!(
            text.contains("Nothing is downloaded or installed"),
            "{text}"
        );
        assert!(text.contains(&format!(
            "{PYTHON_ALIAS_NAME} was found but is not accepted"
        )));
        assert!(!text.contains("secret-looking"), "{text}");
    }

    #[test]
    fn remedies_promise_no_operator_setting() {
        for helper in [Helper::Node, Helper::NpmCli, Helper::Python3] {
            let text = HelperError::new(helper, HelperErrorKind::NotFound, vec![]).to_string();
            assert!(text.contains("yourself"), "{text}");
            assert!(text.contains("where the caller supports one"), "{text}");
            assert!(!text.contains("setting"), "{text}");
            assert!(
                text.ends_with("Nothing is downloaded or installed automatically."),
                "{text}"
            );
        }
    }

    #[test]
    fn node_spec_does_not_blame_node_for_the_working_directory() {
        // A real executable stands in for Node: the test binary itself.
        let node = std::env::current_exe().unwrap();
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("file");
        std::fs::write(&file, b"x").unwrap();
        for directory in [
            temp.path().join("missing"),
            file,
            PathBuf::from("relative-dir"),
        ] {
            let error = node_spec(&node, vec![], &directory, vec![]).unwrap_err();
            assert_eq!(error.helper(), Helper::Node);
            assert!(
                matches!(error.kind(), HelperErrorKind::WorkingDirectory(_)),
                "{directory:?}: {error:?}"
            );
            let text = error.to_string();
            assert!(text.contains("working directory"), "{text}");
            assert!(!text.contains("Install"), "{text}");
            assert!(!text.contains("is required"), "{text}");
        }
        // An executable problem is still the helper's.
        let error =
            node_spec(&temp.path().join("no-node"), vec![], temp.path(), vec![]).unwrap_err();
        assert!(
            matches!(error.kind(), HelperErrorKind::Program(_)),
            "{error:?}"
        );
        assert!(error.to_string().contains("Install Node.js yourself"));
    }
}

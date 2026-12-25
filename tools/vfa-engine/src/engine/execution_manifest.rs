//! What a trusted run would execute, listed without executing any of it
//! (design D5, task 4.5).
//!
//! [`ExecutionManifest::observe`] reads one checkout and lists the files and
//! runtimes that one typed operation uses, each with its SHA-256. It starts no
//! process, not even to ask a runtime for its version, and writes nothing.
//!
//! Where reading cannot tell what a file brings in, the manifest records an
//! [`Uncertainty`] and is incomplete. This is for honest code: a script the
//! user trusts has the user's own permissions and could hide what it loads, so
//! a complete manifest is a list to check for changes, not a sandbox.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use super::findings::{hash_regular, FileReadError, SafeRoot};
use super::helper_runtime::{
    find_from_package_script, is_app_execution_alias, resolve_node, resolve_npm_cli,
    resolve_python3, validate_script_name, Helper, HelperError, HelperSearch, HelperSettings,
    ResolvedHelper,
};
use super::session::{ContextTag, NativeFileId};
use crate::security::sanitize::sanitize_line;

/// The authoritative exporter, relative to the checkout root.
pub const EXPORTER: &str = "scripts/export-marketplace-agents.mjs";

/// The directories the exporter reads its data from.
const EXPORT_DATA: [&str; 3] = ["agents", "catalog", "skills"];

/// The exporter's own source file limit.
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_RUNTIME_BYTES: u64 = 512 * 1024 * 1024;
/// A smaller `node` does not hold Node itself. The official Windows builds of
/// 18 to 24 are 64 MB or more. Volta's stand-in for `node.exe` is under 6 MB,
/// and Debian's `node` is 27 kB that loads the rest from a shared library.
const MIN_NODE_BYTES: u64 = 16 * 1024 * 1024;
/// Files and directories visited for one manifest.
const MAX_ENTRIES: usize = 50_000;

/// Node modules that cannot load other code, start a program or use the
/// network. Any other one makes the manifest incomplete.
const INERT_NODE_MODULES: [&str; 26] = [
    "assert",
    "assert/strict",
    "buffer",
    "constants",
    "crypto",
    "events",
    "fs",
    "fs/promises",
    "os",
    "path",
    "path/posix",
    "path/win32",
    "perf_hooks",
    "process",
    "querystring",
    "readline",
    "readline/promises",
    "stream",
    "stream/promises",
    "string_decoder",
    "timers",
    "timers/promises",
    "tty",
    "url",
    "util",
    "zlib",
];

/// Names through which JavaScript loads code, starts a program or uses the
/// network without an import statement that says so.
const LOADING_NAMES: [&str; 14] = [
    "EventSource",
    "Function",
    "WebAssembly",
    "WebSocket",
    "Worker",
    "_linkedBinding",
    "createRequire",
    "dlopen",
    "eval",
    "execve",
    "fetch",
    "getBuiltinModule",
    "require",
    "setEngine",
];

/// Settings in a project's `.npmrc` that change what npm installs or prints,
/// not what `npm run` starts. Any other one makes the manifest incomplete.
const INERT_NPM_SETTINGS: [&str; 11] = [
    "audit",
    "engine-strict",
    "fund",
    "ignore-scripts",
    "legacy-peer-deps",
    "loglevel",
    "package-lock",
    "progress",
    "registry",
    "save-exact",
    "update-notifier",
];

const UNNAMED_IMPORT: &str = "an import that names no file in this checkout";

/// One kind of work a trusted helper can do. A manifest, and so a trust grant,
/// is for exactly one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelperOperation {
    /// `npm run <name>`: one script of the checkout's `package.json`.
    PackageScript(String),
    /// The exporter's `--plan-json`, which plans and writes nothing.
    ExportPreview,
    /// The exporter's `--apply-plan`, which writes a confirmed plan.
    ExportApply,
}

impl HelperOperation {
    /// What the operation is known to do beyond reading, for disclosure before
    /// a run (R15.8). Declared by this engine, not observed.
    pub fn effects(&self) -> &'static [DeclaredEffect] {
        match self {
            Self::PackageScript(_) => &[
                DeclaredEffect::RunsShell,
                DeclaredEffect::StartsPrograms,
                DeclaredEffect::MayWriteCheckout,
                DeclaredEffect::MayUseNetwork,
            ],
            Self::ExportPreview => &[],
            Self::ExportApply => &[DeclaredEffect::WritesDestination],
        }
    }
}

impl fmt::Display for HelperOperation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PackageScript(name) => {
                write!(formatter, "run the package script {}", sanitize_line(name))
            }
            Self::ExportPreview => formatter.write_str("preview an export"),
            Self::ExportApply => formatter.write_str("apply an export"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclaredEffect {
    RunsShell,
    StartsPrograms,
    MayWriteCheckout,
    MayUseNetwork,
    WritesDestination,
}

impl fmt::Display for DeclaredEffect {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::RunsShell => "npm runs each command through its configured shell",
            Self::StartsPrograms => "may start other programs found on PATH",
            Self::MayWriteCheckout => "may write files in this checkout",
            Self::MayUseNetwork => "may use the network",
            Self::WritesDestination => "writes the planned files into the export destination",
        })
    }
}

/// Why a file is listed. When several reasons apply, the first one here wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FileRole {
    /// `package.json`, a lockfile or the project's `.npmrc`.
    Configuration,
    /// A file that a command names.
    Script,
    /// A file that a listed script imports.
    Module,
    /// Any other file below the directory of a named script, or below a
    /// directory that a command names.
    Neighbour,
    /// Data the exporter reads.
    Data,
}

/// One listed file, by its `/`-separated path below the checkout root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestFile {
    pub path: String,
    pub role: FileRole,
    pub sha256: String,
    pub bytes: u64,
}

/// One program the operation uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeFile {
    pub helper: Helper,
    /// The resolved native path, whose content is hashed.
    pub path: PathBuf,
    /// Where it was found, before links were followed.
    pub found: PathBuf,
    pub sha256: String,
    pub bytes: u64,
}

/// One thing the listing could not follow. Display text is one line without
/// control or invisible characters; the fields hold the text as found.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Uncertainty {
    NpmConfiguration,
    PythonModules,
    NoLockfile,
    /// The runtime is a script, carries another program's name or is too small
    /// to be the runtime itself, as the launchers of version managers are. What
    /// it starts or loads is not listed.
    Launcher(Helper),
    /// Package scripts would find no program under this name.
    NotFound(Helper),
    /// A program that package scripts find under this name and that could not
    /// be read, so its content is not listed.
    Unreadable {
        helper: Helper,
        path: String,
    },
    /// A package script command that is not followed, or only in part.
    Command {
        script: String,
        command: String,
    },
    /// A file that a command or an import names and that is not there.
    Missing {
        path: String,
    },
    /// A link, a special file or one that cannot be read. Its content is not
    /// listed.
    NotListed {
        path: String,
    },
    /// A script that can bring in code in a way that is not followed.
    Loads {
        path: String,
        what: String,
    },
}

impl fmt::Display for Uncertainty {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let clean = sanitize_line;
        match self {
            Self::NpmConfiguration => formatter.write_str(
                "npm uses its own installed files, a shell, and user and global settings that are \
                 not listed",
            ),
            Self::PythonModules => formatter.write_str(
                "Python scripts can load modules from installed packages and other directories \
                 that are not listed",
            ),
            Self::NoLockfile => {
                formatter.write_str("the checkout has no lockfile, so installed packages can vary")
            }
            Self::Launcher(helper) => write!(
                formatter,
                "{helper} is not the whole program: it starts or loads another file, as a \
                 version manager's launcher does, and that one is not listed"
            ),
            Self::NotFound(helper) => write!(
                formatter,
                "package scripts would not find {helper}: it is not on PATH"
            ),
            Self::Unreadable { helper, path } => write!(
                formatter,
                "package scripts start {helper} from {}, which cannot be read",
                clean(path)
            ),
            Self::Command { script, command } => write!(
                formatter,
                "the package script {} runs a command that is not followed completely: {}",
                clean(script),
                clean(command)
            ),
            Self::Missing { path } => write!(formatter, "{} is used but missing", clean(path)),
            Self::NotListed { path } => write!(
                formatter,
                "{} is a link, a special file or unreadable, so its content is not listed",
                clean(path)
            ),
            Self::Loads { path, what } => write!(
                formatter,
                "{} uses {}, which can bring in code, programs or network access that is not \
                 listed",
                clean(path),
                clean(what)
            ),
        }
    }
}

/// Why no manifest could be established. Nothing may be started without one.
#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("the selected checkout cannot be listed: {0}")]
    Source(String),
    #[error("package.json is not a JSON object with a \"scripts\" object")]
    InvalidPackage,
    #[error("package.json has no script named {}", sanitize_line(.0))]
    UnknownScript(String),
    #[error("{} cannot be listed: {reason}", sanitize_line(path))]
    File { path: String, reason: String },
    #[error("a file name below {} is not valid Unicode", sanitize_line(.0))]
    FileName(String),
    #[error("more than {MAX_ENTRIES} files and directories would be listed")]
    TooMany,
    #[error(transparent)]
    Helper(#[from] HelperError),
}

/// One difference between two manifests of the same operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InventoryChange {
    Added(String),
    Removed(String),
    Changed(String),
    /// The program itself, or where it is found.
    Runtime(Helper),
    /// What could not be followed is different.
    Uncertainties,
}

impl fmt::Display for InventoryChange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let clean = sanitize_line;
        match self {
            Self::Added(path) => write!(formatter, "{} was added", clean(path)),
            Self::Removed(path) => write!(formatter, "{} was removed", clean(path)),
            Self::Changed(path) => write!(formatter, "{} changed", clean(path)),
            Self::Runtime(helper) => write!(formatter, "{helper} changed"),
            Self::Uncertainties => {
                formatter.write_str("the parts that could not be listed changed")
            }
        }
    }
}

/// The files and programs one operation uses in one selected checkout.
///
/// The files are read one after another, so this is not an atomic snapshot: a
/// program running as the same user can change one between a check and a launch.
#[derive(Debug)]
pub struct ExecutionManifest {
    context: ContextTag,
    operation: HelperOperation,
    files: Vec<ManifestFile>,
    runtimes: Vec<RuntimeFile>,
    uncertainties: Vec<Uncertainty>,
    revision: String,
}

impl ExecutionManifest {
    /// List what `operation` would run in the checkout of `context`. Reads
    /// every listed file, so call it for a requested run and off a UI thread,
    /// never while the user only browses.
    pub fn observe(
        context: &ContextTag,
        operation: &HelperOperation,
        search: &HelperSearch,
        settings: &HelperSettings,
    ) -> Result<Self, ManifestError> {
        context
            .source()
            .verify_current()
            .map_err(|error| ManifestError::Source(error.to_string()))?;
        let mut inventory = Inventory {
            root: SafeRoot::open(context).map_err(ManifestError::Source)?,
            directory: context.source().root(),
            files: BTreeMap::new(),
            runtimes: Vec::new(),
            uncertainties: BTreeSet::new(),
            visited: 0,
            walked: BTreeSet::new(),
            guessing: false,
            named: BTreeMap::new(),
        };
        let package = inventory
            .read("package.json", FileRole::Configuration)?
            .ok_or_else(|| missing("package.json"))?;
        let mut locked = false;
        for lockfile in ["package-lock.json", "npm-shrinkwrap.json"] {
            locked |= inventory.read(lockfile, FileRole::Configuration)?.is_some();
        }
        let npmrc = inventory.read(".npmrc", FileRole::Configuration)?;

        let node = resolve_node(search, settings)?;
        inventory.runtime(&node)?;
        match operation {
            HelperOperation::PackageScript(name) => {
                validate_script_name(name)?;
                inventory.runtime(&resolve_npm_cli(&node, search, settings)?)?;
                inventory.uncertain(Uncertainty::NpmConfiguration);
                if !locked {
                    inventory.uncertain(Uncertainty::NoLockfile);
                }
                inventory.npm_settings(&npmrc.unwrap_or_default());
                inventory.package_script(&package, name)?;
                inventory.found_by_name(search)?;
            }
            HelperOperation::ExportPreview | HelperOperation::ExportApply => {
                inventory.javascript(EXPORTER)?;
                if !inventory.files.contains_key(EXPORTER) {
                    return Err(missing(EXPORTER));
                }
                for directory in EXPORT_DATA {
                    inventory.tree(directory, FileRole::Data)?;
                }
                inventory.agent_files()?;
            }
        }
        inventory
            .root
            .verify_named_identity()
            .map_err(ManifestError::Source)?;

        let mut manifest = Self {
            context: context.clone(),
            operation: operation.clone(),
            files: inventory.files.into_values().collect(),
            runtimes: inventory.runtimes,
            uncertainties: inventory.uncertainties.into_iter().collect(),
            revision: String::new(),
        };
        manifest.revision = manifest.digest();
        Ok(manifest)
    }

    pub fn context(&self) -> &ContextTag {
        &self.context
    }
    pub fn operation(&self) -> &HelperOperation {
        &self.operation
    }
    /// Every listed file, ordered by path.
    pub fn files(&self) -> &[ManifestFile] {
        &self.files
    }
    /// The programs the operation uses. The first Node and the first npm start
    /// it. Another one follows when package scripts would find it by name.
    pub fn runtimes(&self) -> &[RuntimeFile] {
        &self.runtimes
    }
    pub fn runtime(&self, helper: Helper) -> Option<&RuntimeFile> {
        self.runtimes.iter().find(|file| file.helper == helper)
    }
    pub fn uncertainties(&self) -> &[Uncertainty] {
        &self.uncertainties
    }
    /// True when nothing was found that reading could not follow.
    pub fn is_complete(&self) -> bool {
        self.uncertainties.is_empty()
    }
    /// SHA-256 over the checkout identity, the operation and the whole listing.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// What is different from an earlier manifest of the same operation.
    pub fn changes_since(&self, earlier: &Self) -> Vec<InventoryChange> {
        let index = |manifest: &Self| -> BTreeMap<String, ManifestFile> {
            manifest
                .files
                .iter()
                .map(|file| (file.path.clone(), file.clone()))
                .collect()
        };
        let (before, now) = (index(earlier), index(self));
        let mut changes = Vec::new();
        for path in before.keys().chain(now.keys()).collect::<BTreeSet<_>>() {
            match (before.get(path), now.get(path)) {
                (None, _) => changes.push(InventoryChange::Added(path.clone())),
                (_, None) => changes.push(InventoryChange::Removed(path.clone())),
                (old, new) if old != new => changes.push(InventoryChange::Changed(path.clone())),
                _ => {}
            }
        }
        for helper in [Helper::Node, Helper::NpmCli, Helper::Python3] {
            let of = |manifest: &Self| -> Vec<RuntimeFile> {
                let all = manifest.runtimes.iter();
                all.filter(|file| file.helper == helper).cloned().collect()
            };
            if of(earlier) != of(self) {
                changes.push(InventoryChange::Runtime(helper));
            }
        }
        if earlier.uncertainties != self.uncertainties {
            changes.push(InventoryChange::Uncertainties);
        }
        changes
    }

    fn digest(&self) -> String {
        let mut hasher = Sha256::new();
        // Every field is preceded by its length, so no two listings can encode
        // to the same bytes.
        let mut add = |bytes: &[u8]| {
            hasher.update((bytes.len() as u64).to_le_bytes());
            hasher.update(bytes);
        };
        add(b"vfa-execution-manifest/1");
        add(self.context.source().root().as_os_str().as_encoded_bytes());
        match self.context.source().native_id() {
            NativeFileId::Unix { device, inode } => {
                add(&device.to_le_bytes());
                add(&inode.to_le_bytes());
            }
            NativeFileId::Windows { volume, file } => {
                add(&volume.to_le_bytes());
                add(&file.to_le_bytes());
            }
        }
        add(format!("{:?}", self.operation).as_bytes());
        add(&(self.files.len() as u64).to_le_bytes());
        for file in &self.files {
            add(file.path.as_bytes());
            add(format!("{:?}", file.role).as_bytes());
            add(file.sha256.as_bytes());
        }
        add(&(self.runtimes.len() as u64).to_le_bytes());
        for file in &self.runtimes {
            add(format!("{:?}", file.helper).as_bytes());
            add(file.path.as_os_str().as_encoded_bytes());
            add(file.found.as_os_str().as_encoded_bytes());
            add(file.sha256.as_bytes());
        }
        for uncertainty in &self.uncertainties {
            add(format!("{uncertainty:?}").as_bytes());
        }
        hex(&hasher.finalize())
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn missing(path: &str) -> ManifestError {
    ManifestError::File {
        path: path.into(),
        reason: "it is missing".into(),
    }
}

/// The listing while it is being built.
struct Inventory<'a> {
    root: SafeRoot<'a>,
    directory: &'a Path,
    files: BTreeMap<String, ManifestFile>,
    runtimes: Vec<RuntimeFile>,
    uncertainties: BTreeSet<Uncertainty>,
    visited: usize,
    /// Directories that [`Self::tree`] has listed completely.
    walked: BTreeSet<String>,
    /// True while the package script being read is only one that might run.
    guessing: bool,
    /// Runtimes that commands name, and whether one that certainly runs does.
    named: BTreeMap<Helper, bool>,
}

impl Inventory<'_> {
    fn uncertain(&mut self, uncertainty: Uncertainty) {
        self.uncertainties.insert(uncertainty);
    }

    fn visit(&mut self) -> Result<(), ManifestError> {
        self.visited += 1;
        if self.visited > MAX_ENTRIES {
            return Err(ManifestError::TooMany);
        }
        Ok(())
    }

    /// List a resolved runtime by its content, without running it.
    fn runtime(&mut self, resolved: &ResolvedHelper) -> Result<(), ManifestError> {
        let (helper, path) = (resolved.helper(), resolved.path());
        #[cfg(unix)]
        let opened = {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
                .open(path)
        };
        #[cfg(windows)]
        let opened = crate::fs_identity::open_no_follow(path, crate::fs_identity::NodeKind::File)
            .map_err(std::io::Error::from);
        let observed = opened.map_err(FileReadError::from).and_then(|mut file| {
            let mut start = Vec::new();
            (&mut file).take(2).read_to_end(&mut start)?;
            file.rewind()?;
            let (sha256, bytes) = hash_regular(&mut file, MAX_RUNTIME_BYTES, None)?;
            Ok((sha256, bytes, start == b"#!"))
        });
        let (sha256, bytes, is_script) = observed.map_err(|error| ManifestError::File {
            path: path.display().to_string(),
            reason: match error {
                FileReadError::Missing | FileReadError::InvalidName => "it is missing".into(),
                FileReadError::Unavailable(reason) => reason,
            },
        })?;
        let named = |prefix: &str| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().to_lowercase().starts_with(prefix))
        };
        let is_launcher = match helper {
            Helper::Node => is_script || !named("node") || bytes < MIN_NODE_BYTES,
            Helper::Python3 => is_script || !(named("python") || named("pypy")),
            Helper::NpmCli => !named("npm-cli.js"),
        };
        if is_launcher {
            self.uncertain(Uncertainty::Launcher(helper));
        }
        self.runtimes.push(RuntimeFile {
            helper,
            path: path.to_path_buf(),
            found: resolved.found().to_path_buf(),
            sha256,
            bytes,
        });
        Ok(())
    }

    /// Note that a command names `helper`.
    fn names(&mut self, helper: Helper, certainly: bool) {
        *self.named.entry(helper).or_default() |= certainly && !self.guessing;
    }

    /// List what the scripts' shell would start under the runtimes' names, as
    /// far as that is not listed yet. A setting or an installed package can make
    /// it another program than the one that starts npm. Only a runtime that is
    /// certainly needed and cannot be started ends the listing (R7.3).
    fn found_by_name(&mut self, search: &HelperSearch) -> Result<(), ManifestError> {
        // Most installed commands are started by Node, whatever they are called.
        self.names(Helper::Node, false);
        self.names(Helper::NpmCli, false);
        if self.named.contains_key(&Helper::Python3) {
            self.uncertain(Uncertainty::PythonModules);
        }
        for (helper, needed) in std::mem::take(&mut self.named) {
            let found = find_from_package_script(helper, self.directory, search);
            if let Some(found) = &found {
                let mut listed = self.runtimes.iter();
                if listed.any(|file| file.helper == helper && file.path == found.path())
                    || self.runtime(found).is_ok()
                {
                    continue;
                }
            }
            // One that cannot be read can still start. On Windows, a link that
            // leads nowhere cannot, nor what is there in place of a Python that
            // is not installed.
            let starts = found.as_ref().is_some_and(|found| {
                found.path().is_file() && !is_app_execution_alias(found.found())
            });
            if needed && !starts {
                // The settings do not reach the shell, so they do not help here.
                let settings = HelperSettings::default();
                match helper {
                    Helper::Node => drop(resolve_node(search, &settings)?),
                    Helper::Python3 => drop(resolve_python3(search, &settings)?),
                    Helper::NpmCli => {}
                }
            }
            match found {
                Some(found) => self.uncertain(Uncertainty::Unreadable {
                    helper,
                    path: found.found().display().to_string(),
                }),
                // It comes with Node, so a missing one is not worth a line.
                None if helper == Helper::NpmCli => {}
                None => self.uncertain(Uncertainty::NotFound(helper)),
            }
        }
        Ok(())
    }

    /// Say that the project's `.npmrc` can change what a script runs: npm passes
    /// `node-options` on to Node, for one. Nothing else is repeated from the
    /// file, since any other text in it can be a secret.
    fn npm_settings(&mut self, npmrc: &[u8]) {
        for line in String::from_utf8_lossy(npmrc).split(['\r', '\n']) {
            let line = line.trim();
            if line.is_empty() || line.starts_with([';', '#']) {
                continue;
            }
            let name = line.split_once('=').map_or(line, |(name, _)| name).trim();
            // Credentials for one registry, and the registry of one scope.
            if name.starts_with("//") || (name.starts_with('@') && name.ends_with(":registry")) {
                continue;
            }
            if !INERT_NPM_SETTINGS.contains(&name) {
                let what = match name {
                    "node-options" => "the npm setting node-options",
                    "script-shell" => "the npm setting script-shell",
                    _ => "an npm setting that is not read",
                };
                self.uncertain(Uncertainty::Loads {
                    path: ".npmrc".into(),
                    what: what.into(),
                });
            }
        }
    }

    fn is_directory(&self, path: &str) -> bool {
        std::fs::symlink_metadata(self.directory.join(path)).is_ok_and(|found| found.is_dir())
    }

    fn exists(&self, path: &str) -> bool {
        std::fs::symlink_metadata(self.directory.join(path)).is_ok()
    }

    /// List one file and return the bytes that were hashed, or `None` when
    /// nothing is there.
    fn read(&mut self, path: &str, role: FileRole) -> Result<Option<Vec<u8>>, ManifestError> {
        self.visit()?;
        let failed = |reason: String| ManifestError::File {
            path: path.into(),
            reason,
        };
        let mut kept = Vec::new();
        let (sha256, bytes) = match self.root.observe(path, MAX_FILE_BYTES, Some(&mut kept)) {
            Ok(observed) => observed,
            Err(FileReadError::Missing | FileReadError::InvalidName) => return Ok(None),
            Err(FileReadError::Unavailable(reason)) => return Err(failed(reason)),
        };
        if let Some(known) = self.files.get_mut(path) {
            if known.sha256 != sha256 {
                return Err(failed("it changed while it was being listed".into()));
            }
            known.role = known.role.min(role);
        } else {
            self.files.insert(
                path.into(),
                ManifestFile {
                    path: path.into(),
                    role,
                    sha256,
                    bytes,
                },
            );
        }
        Ok(Some(kept))
    }

    /// List every file below `start` that is not listed yet. A link or special
    /// file is recorded, never followed. A missing directory lists nothing.
    fn tree(&mut self, start: &str, role: FileRole) -> Result<(), ManifestError> {
        // Most scripts share their directory with others.
        if self.walked.contains(start) {
            return Ok(());
        }
        let mut pending = vec![start.to_owned()];
        while let Some(directory) = pending.pop() {
            let failed = |error: std::io::Error| ManifestError::File {
                path: directory.clone(),
                reason: format!("the directory cannot be read: {:?}", error.kind()),
            };
            let native = self.directory.join(&directory);
            match std::fs::symlink_metadata(&native) {
                Ok(metadata) if metadata.is_dir() => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) if error.kind() != std::io::ErrorKind::InvalidFilename => {
                    return Err(failed(error))
                }
                // A link, or a name or a whole path that this system does not
                // allow. A directory can be nested too deeply to be looked at.
                _ => {
                    self.uncertain(Uncertainty::NotListed { path: directory });
                    continue;
                }
            }
            for entry in std::fs::read_dir(&native).map_err(failed)? {
                let entry = entry.map_err(failed)?;
                let kind = entry.file_type().map_err(failed)?;
                let name = entry
                    .file_name()
                    .into_string()
                    .map_err(|_| ManifestError::FileName(directory.clone()))?;
                let path = format!("{directory}/{name}");
                if kind.is_dir() {
                    self.visit()?;
                    pending.push(path);
                } else if !kind.is_file() {
                    self.visit()?;
                    self.uncertain(Uncertainty::NotListed { path });
                } else if !self.files.contains_key(&path) && self.read(&path, role)?.is_none() {
                    return Err(ManifestError::File {
                        path,
                        reason: "it disappeared while it was being listed".into(),
                    });
                }
            }
        }
        self.walked.insert(start.into());
        Ok(())
    }

    /// List the harness files that agent metadata names outside the exporter's
    /// data directories. Metadata that does not parse is refused by the
    /// exporter itself.
    fn agent_files(&mut self) -> Result<(), ManifestError> {
        let metadata = self
            .files
            .keys()
            .filter(|path| path.starts_with("agents/") && path.ends_with("/metadata.json"))
            .cloned()
            .collect::<Vec<_>>();
        for path in metadata {
            let bytes = self.read(&path, FileRole::Data)?.unwrap_or_default();
            let document: Value = serde_json::from_slice(&bytes).unwrap_or_default();
            let Some(variants) = document["harness_variants"].as_object() else {
                continue;
            };
            for named in variants.values().filter_map(Value::as_str) {
                match resolve("", named) {
                    Some(file) if self.files.contains_key(&file) => {}
                    Some(file) if self.read(&file, FileRole::Data)?.is_some() => {}
                    _ => self.uncertain(Uncertainty::Missing { path: named.into() }),
                }
            }
        }
        Ok(())
    }

    /// List the scripts `npm run <name>` reaches through commands it can
    /// follow, in the order npm would first reach them.
    fn package_script(&mut self, package: &[u8], name: &str) -> Result<(), ManifestError> {
        let package: Value =
            serde_json::from_slice(package).map_err(|_| ManifestError::InvalidPackage)?;
        let scripts = package["scripts"]
            .as_object()
            .ok_or(ManifestError::InvalidPackage)?;
        if !scripts.contains_key(name) {
            return Err(ManifestError::UnknownScript(name.into()));
        }
        let mut seen = BTreeSet::new();
        // Scripts that certainly run come first, so that each is read as one.
        let mut pending = vec![name.to_owned()];
        let mut possible = Vec::new();
        loop {
            let next = pending.pop();
            self.guessing |= next.is_none();
            let Some(name) = next.or_else(|| possible.pop()) else {
                break;
            };
            if !seen.insert(name.clone()) {
                continue;
            }
            // npm runs these two around a script of any name.
            for script in [format!("pre{name}"), name.clone(), format!("post{name}")] {
                let Some(text) = scripts.get(&script) else {
                    continue;
                };
                let text = text.as_str().ok_or(ManifestError::InvalidPackage)?;
                let Some(commands) = shell_words(text) else {
                    self.not_followed(&script, text, plain_words(text))?;
                    possible.extend(named_scripts(text, scripts));
                    continue;
                };
                for words in commands {
                    let words: Vec<&str> = words.iter().map(String::as_str).collect();
                    match words[..] {
                        ["npm", "run", next] if scripts.contains_key(next) => {
                            self.names(Helper::Node, true);
                            let runs = if self.guessing {
                                &mut possible
                            } else {
                                &mut pending
                            };
                            runs.push(next.to_owned());
                        }
                        // Any further word could name another package, such as
                        // `--prefix`, or a file for the script to run.
                        ["npm", ..] => {
                            self.names(Helper::Node, true);
                            let text = words.join(" ");
                            self.not_followed(&script, &text, words.iter().copied())?;
                            possible.extend(named_scripts(&text, scripts));
                        }
                        // The later commands can name files of another
                        // directory, or scripts of another package. Those of the
                        // same name here are listed: one too many only asks once
                        // more, and a later command can change back.
                        ["cd" | "chdir" | "pushd", ..] => {
                            self.not_followed(&script, text, plain_words(text))?;
                            possible.extend(named_scripts(text, scripts));
                            break;
                        }
                        _ => match self.command(&script, &words) {
                            // A script that only might run cannot end the
                            // listing over a file, unless that file changed.
                            Err(
                                ManifestError::File { path, .. } | ManifestError::FileName(path),
                            ) if self.guessing && !self.files.contains_key(&path) => {
                                self.uncertain(Uncertainty::NotListed { path });
                                self.not_followed(&script, &words.join(" "), words.into_iter())?;
                            }
                            other => other?,
                        },
                    }
                }
            }
        }
        Ok(())
    }

    /// Name a command that is not followed, or not completely. The files that
    /// its `words` mention are listed if they can be read, so that a change to
    /// one is noticed. What they bring in is not.
    fn not_followed<'w>(
        &mut self,
        script: &str,
        command: &str,
        words: impl Iterator<Item = &'w str>,
    ) -> Result<(), ManifestError> {
        if command.contains("python3") {
            self.names(Helper::Python3, false);
        }
        self.uncertain(Uncertainty::Command {
            script: script.into(),
            command: command.into(),
        });
        // Whole, as the value of an option, or in text for another program.
        let parts = words.flat_map(|word| {
            let values = word.split(['=', ',']);
            std::iter::once(word).chain(values).chain(plain_words(word))
        });
        for file in parts.filter_map(|part| resolve("", part)) {
            match self.read(&file, FileRole::Script) {
                // Most words name no file, or one that is not a regular file.
                Err(ManifestError::File { .. }) if !self.files.contains_key(&file) => {}
                other => drop(other?),
            }
        }
        Ok(())
    }

    /// List the files that one command names.
    fn command(&mut self, script: &str, words: &[&str]) -> Result<(), ManifestError> {
        let named = |word: &str| !word.starts_with('-');
        let (files, arguments): (&[&str], &[&str]) = match words {
            ["node", "--test", files @ ..] if files.iter().all(|word| named(word)) => (files, &[]),
            ["python3", "-m", "unittest", "discover", "-s", directory, options @ ..] => {
                self.names(Helper::Python3, true);
                let found = resolve("", directory).filter(|found| self.is_directory(found));
                // These options choose among the listed files or print more. The
                // others can name a directory to import from.
                let known = matches!(options, [] | ["-v"] | ["-p", _] | ["-p", _, "-v"]);
                if found.is_none() || !known {
                    self.not_followed(script, &words.join(" "), words.iter().copied())?;
                }
                if let Some(directory) = found {
                    self.tree(&directory, FileRole::Neighbour)?;
                }
                return Ok(());
            }
            ["node" | "python3", file, arguments @ ..] if named(file) => {
                (std::slice::from_ref(&words[1]), arguments)
            }
            _ => (&[], &[]),
        };
        match words[0] {
            "node" => self.names(Helper::Node, true),
            "python3" => self.names(Helper::Python3, true),
            _ => {}
        }
        // Node tries these on the name of a script, before it takes the name for
        // a directory. Its test runner does not.
        let endings: &[&str] = match words {
            ["node", first, ..] if *first != "--test" => &["", ".js", ".json", ".node"],
            _ => &[],
        };
        let started = |file: String| {
            let mut names = endings.iter().map(|ending| format!("{file}{ending}"));
            names
                .find(|name| self.exists(name) && !self.is_directory(name))
                .unwrap_or(file)
        };
        // A pattern or a directory stands for files that are chosen at run time.
        let followed = files
            .iter()
            .map(|file| resolve("", file).map(started))
            .collect::<Option<Vec<_>>>()
            .filter(|files| {
                !files.is_empty()
                    && !files
                        .iter()
                        .any(|file| file.contains(['*', '[', '{']) || self.is_directory(file))
            });
        // What a script does with a file it is given cannot be told, so only
        // arguments that name none are taken as understood.
        let plain = |word: &&str| {
            let text = word.trim_start_matches('-');
            text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') && !self.exists(text)
        };
        if followed.is_none() || !arguments.iter().all(plain) {
            self.not_followed(script, &words.join(" "), words.iter().copied())?;
        }
        for file in followed.unwrap_or_default() {
            if words[0] == "node" {
                self.javascript(&file)?;
            } else if self.read(&file, FileRole::Script)?.is_none() {
                self.uncertain(Uncertainty::Missing { path: file.clone() });
            }
            // A script in the root would list the whole checkout, so only it is.
            // One that is missing can be written by an earlier command.
            if let Some((directory, _)) = file.rsplit_once('/') {
                self.tree(directory, FileRole::Neighbour)?;
            }
        }
        Ok(())
    }

    /// List a JavaScript file and everything it imports statically.
    fn javascript(&mut self, script: &str) -> Result<(), ManifestError> {
        let mut seen = BTreeSet::new();
        let mut pending = vec![(script.to_owned(), FileRole::Script)];
        while let Some((path, role)) = pending.pop() {
            if !seen.insert(path.clone()) {
                continue;
            }
            let Some(bytes) = self.read(&path, role)? else {
                self.uncertain(Uncertainty::Missing { path });
                continue;
            };
            let extension = path.rsplit_once('.').map_or("", |(_, extension)| extension);
            if !["cjs", "json", "mjs"].contains(&extension) {
                self.package_scope(&path)?;
            }
            let scan = match (extension, std::str::from_utf8(&bytes)) {
                ("json", _) => continue,
                ("js" | "mjs" | "cjs", Ok(source)) => scan_javascript(source),
                _ => ModuleScan {
                    loads: ["a file format that is not read".to_owned()].into(),
                    ..ModuleScan::default()
                },
            };
            let mut loads = scan.loads;
            for module in scan.imports {
                if let Some(name) = module.strip_prefix("node:") {
                    if !INERT_NODE_MODULES.contains(&name) {
                        loads.insert(format!("the Node module {name}"));
                    }
                } else if module.starts_with("./") || module.starts_with("../") {
                    let parent = path.rsplit_once('/').map_or("", |(parent, _)| parent);
                    match resolve(parent, &module) {
                        Some(file) if !self.is_directory(&file) => {
                            pending.push((file, FileRole::Module))
                        }
                        _ => {
                            loads.insert(UNNAMED_IMPORT.into());
                        }
                    }
                } else if is_package_name(&module) {
                    loads.insert(format!("the installed package {module}"));
                } else {
                    // Often text between two strings, so it is not repeated.
                    loads.insert(UNNAMED_IMPORT.into());
                }
            }
            for what in loads {
                self.uncertain(Uncertainty::Loads {
                    path: path.clone(),
                    what,
                });
            }
        }
        Ok(())
    }

    /// List the nearest `package.json` above a script whose own ending does not
    /// tell Node whether it is a module. The one in the root is always listed.
    fn package_scope(&mut self, script: &str) -> Result<(), ManifestError> {
        let mut inner = script;
        while let Some((directory, _)) = inner.rsplit_once('/') {
            let package = format!("{directory}/package.json");
            match self.read(&package, FileRole::Configuration) {
                Ok(Some(_)) => break,
                Ok(None) => {}
                // Node follows a link and passes over a directory, so go on.
                Err(ManifestError::File { path, .. }) if !self.files.contains_key(&path) => {
                    self.uncertain(Uncertainty::NotListed { path });
                }
                Err(error) => return Err(error),
            }
            inner = directory;
        }
        Ok(())
    }
}

/// `relative` seen from the directory `base`, as a plain path below the
/// checkout root. `None` when it leaves the root or needs any decoding.
fn resolve(base: &str, relative: &str) -> Option<String> {
    if relative.starts_with('/') || relative.contains(['\\', ':', '%', '?', '#', '\0']) {
        return None;
    }
    let mut parts: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// The words of a command that is not followed, without its other syntax.
fn plain_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || "-_.:@/".contains(c)))
        .filter(|word| !word.is_empty())
}

/// The package scripts that `text` runs through npm, as far as its words show.
fn named_scripts(text: &str, scripts: &Map<String, Value>) -> Vec<String> {
    let words: Vec<&str> = plain_words(text)
        .filter(|word| !word.starts_with('-'))
        .collect();
    words
        .windows(2)
        .filter(|pair| ["npm", "run", "run-script"].contains(&pair[0]))
        .filter(|pair| scripts.contains_key(pair[1]))
        .map(|pair| pair[1].to_owned())
        .collect()
}

fn is_package_name(module: &str) -> bool {
    module.starts_with(|c: char| c == '@' || c.is_ascii_alphanumeric())
        && module
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@/._-".contains(&byte))
}

/// The commands of a package script joined by `&&`, each split into words.
/// `None` for any other shell syntax, which is not interpreted here.
fn shell_words(text: &str) -> Option<Vec<Vec<String>>> {
    let mut commands = vec![Vec::new()];
    let mut word: Option<String> = None;
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            ' ' => commands.last_mut()?.extend(word.take()),
            '&' if characters.next_if_eq(&'&').is_some() => {
                commands.last_mut()?.extend(word.take());
                commands.push(Vec::new());
            }
            '"' => {
                let quoted = word.get_or_insert_default();
                loop {
                    match characters.next()? {
                        '"' => break,
                        '$' | '`' | '\\' | '%' | '!' => return None,
                        other => quoted.push(other),
                    }
                }
            }
            plain if plain.is_alphanumeric() || "-_./:=@,+".contains(plain) => {
                word.get_or_insert_default().push(plain)
            }
            _ => return None,
        }
    }
    commands.last_mut()?.extend(word);
    commands
        .iter()
        .all(|command| !command.is_empty())
        .then_some(commands)
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ModuleScan {
    /// Module names from static imports, re-exports and literal `import()`.
    imports: BTreeSet<String>,
    /// Other ways the text can bring in code.
    loads: BTreeSet<String>,
}

/// Find what a JavaScript file loads, by its words rather than by parsing it.
/// Text in strings and block comments counts too, so a mistake adds an import
/// or an uncertainty rather than dropping one. Only whole-line `//` comments are
/// skipped. The exception is `binding`, which is an ordinary name as well: taking
/// it out of `process` beside a string that holds a brace is not noticed.
fn scan_javascript(source: &str) -> ModuleScan {
    let mut text = String::with_capacity(source.len());
    // True after a backslash at the end of a line, which continues a string.
    let mut continued = false;
    for line in source.split_inclusive('\n') {
        // The other characters could end the comment, or show that the line is
        // inside a block comment or a template.
        let ends = ["*/", "`", "${", "\r", "\u{2028}", "\u{2029}"];
        let body = line.trim_end();
        let comment = body.trim_start().starts_with("//");
        if comment && !continued && !ends.iter().any(|end| body.contains(end)) {
            text.push('\n');
        } else {
            text.push_str(line);
        }
        continued = body.ends_with('\\');
    }

    let mut scan = ModuleScan::default();
    let part = |character: char| character.is_alphanumeric() || matches!(character, '_' | '$');
    let mut start = 0;
    while start < text.len() {
        let rest = &text[start..];
        let length = rest
            .find(|character| !part(character))
            .unwrap_or(rest.len());
        let (word, after) = rest.split_at(length);
        let before = text[..start].trim_end();
        start += length.max(rest.chars().next().map_or(1, char::len_utf8));
        let after = after.trim_start();
        match word {
            "import" => {
                let called = after.strip_prefix('(').map(str::trim_start);
                if let Some(module) = called.and_then(|argument| {
                    let (module, tail) = string_literal(argument)?;
                    tail.trim_start().starts_with([')', ',']).then_some(module)
                }) {
                    scan.imports.insert(module.into());
                } else if let Some((module, _)) = string_literal(after) {
                    scan.imports.insert(module.into());
                } else if !is_import_meta(after) && !names_a_module(after, part) {
                    scan.loads.insert(UNNAMED_IMPORT.into());
                }
            }
            "from" => {
                if let Some((module, _)) = string_literal(after) {
                    scan.imports.insert(module.into());
                } else if after.starts_with(['"', '\'', '/']) {
                    scan.loads.insert(UNNAMED_IMPORT.into());
                }
            }
            // An ordinary name too, so only where it reads as a property or as
            // one of the names between braces. Two rough tests for the latter:
            // each finds some that the other misses.
            "binding"
                if before.ends_with(['.', '"', '\'', '`'])
                    || is_taken_by_name(after)
                    || (before.ends_with(['{', ','])
                        && (after.starts_with([',', '}', ':']) || after.starts_with("as "))) =>
            {
                scan.loads.insert("process.binding".into());
            }
            name if LOADING_NAMES.contains(&name) => {
                scan.loads.insert(name.into());
            }
            _ => {}
        }
    }
    scan
}

/// The quoted text at the start of `text` and what follows it. `None` when it
/// holds an escape, so that nothing here has to decode one.
fn string_literal(text: &str) -> Option<(&str, &str)> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let (literal, tail) = text[1..].split_once(quote)?;
    (!literal.contains(['\\', '\n'])).then_some((literal, tail))
}

/// True when the braces around the name can be those of an `import { .. } from`
/// or a `const { .. } =`: either the next closing one or the one that balances,
/// since a string or comment can hold a brace too.
fn is_taken_by_name(after: &str) -> bool {
    let closes_a_pattern = |index: usize| {
        let tail = after[index + 1..].trim_start();
        tail.starts_with("from") || (tail.starts_with('=') && !tail.starts_with("=="))
    };
    let mut depth = 0_usize;
    let balancing = after.char_indices().find(|(_, character)| {
        match character {
            '{' => depth += 1,
            '}' if depth == 0 => return true,
            '}' => depth -= 1,
            _ => {}
        }
        false
    });
    after.find('}').is_some_and(closes_a_pattern)
        || balancing.is_some_and(|(index, _)| closes_a_pattern(index))
}

fn is_import_meta(after: &str) -> bool {
    after
        .strip_prefix('.')
        .is_some_and(|property| property.trim_start().starts_with("meta"))
}

/// True for the clause of a static import, up to the `from` that names its
/// module. The module itself is read at that word.
fn names_a_module(after: &str, part: impl Fn(char) -> bool) -> bool {
    let clause = after.split(['"', '\'']).next().unwrap_or_default();
    clause.len() < after.len()
        && clause
            .chars()
            .all(|c| part(c) || c.is_whitespace() || matches!(c, '{' | '}' | ',' | '*'))
        && clause
            .trim_end()
            .strip_suffix("from")
            .is_some_and(|names| !names.ends_with(part))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn imports(source: &str) -> Vec<String> {
        let scan = scan_javascript(source);
        assert!(scan.loads.is_empty(), "{source}: {scan:?}");
        scan.imports.into_iter().collect()
    }

    #[test]
    fn every_static_import_form_is_followed() {
        for source in [
            "import \"./a.mjs\";",
            "import'./a.mjs'",
            "import a from './a.mjs';",
            "import a, * as b from \"./a.mjs\";",
            "import {\n  a,\n  b as c,\n} from \"./a.mjs\";",
            "import data from \"./a.mjs\" with { type: \"json\" };",
            "export { a } from \"./a.mjs\";",
            "export * from \"./a.mjs\";",
            "x();import a from \"./a.mjs\"",
            "const a = await import(\"./a.mjs\");",
            "import(\"./a.mjs\", options)",
            "// an import in a comment\nimport \"./a.mjs\";",
            "import \"./a.mjs\";\nlet binding = one(binding);\nf([a, binding], { b: binding }); { binding = 1; } [a, binding.b]",
        ] {
            assert_eq!(imports(source), ["./a.mjs"], "{source}");
        }
        for source in [
            "",
            "import.meta.url",
            "import . meta.url",
            "  // require(x), eval and import(x)\n",
            "important(); reimport(); $import; Array.from(\"x\");",
        ] {
            assert_eq!(imports(source), [""; 0], "{source}");
        }
    }

    #[test]
    fn a_load_that_names_no_file_is_reported_and_never_dropped() {
        for source in [
            "import(name)",
            "import(\"./a\" + name)",
            "import(`./a.mjs`)",
            "import(\"./\\x61.mjs\")",
            "import /* x */ a from b",
            "import defer.x",
            "import",
            "export * from /* x */ \"./a.mjs\"",
            "export * from \"./\\x61.mjs\"",
            "new Function(text)",
            "module.require(name)",
            "import p from \"node:process\"; p.binding(name)",
            "import { binding } from \"node:process\"",
            "import { env, binding as b, argv } from \"node:process\"",
            "const { binding, a = {} } = process",
            "const { a = { b: 1 }, binding, c = {} } = process",
            "(({ binding }) => binding(name))(process)",
            "const { env, // a note\n  binding } = process",
            "const { binding = null } = process",
            "const { binding = {}, env: { a } } = process",
            "const { binding = \"{\" } = process",
            "process[`binding`](name)",
            "f(process.binding)",
            "process[\"binding\"](name)",
            "crypto.setEngine(path)",
            // A line that only looks like a whole-line comment.
            "/*\n// */ import(name)",
            "// x\rimport(name)",
            "// x\u{2028}import(name)",
            "`\n// ${import(name)}`",
            "a = \"x\\\n// \"; import(name)",
            "a = 'x\\\r\n// '; import(name)",
        ] {
            let scan = scan_javascript(source);
            assert!(!scan.loads.is_empty(), "{source}: {scan:?}");
        }
    }

    #[test]
    fn only_plain_commands_are_split() {
        assert_eq!(
            shell_words("npm run a:b && python3 -m x -p \"test_*.py\" -v").unwrap(),
            [
                vec!["npm", "run", "a:b"],
                vec!["python3", "-m", "x", "-p", "test_*.py", "-v"]
            ]
        );
        for text in [
            "", "a &&", "a & b", "a; b", "a | b", "a > b", "a $B", "a `b`", "a \"$B\"", "a 'b'",
            "a \"b", "a *.py", "a %B%", "(a)", "a\nb", "a\\b", "~/a",
        ] {
            assert_eq!(shell_words(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_listing_past_its_bound_is_refused() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir(temp.path().join("catalog")).unwrap();
        std::fs::write(
            temp.path().join("package.json"),
            r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
        )
        .unwrap();
        let mut session = crate::engine::session::SourceSession::new();
        let snapshot = session.select(temp.path()).unwrap();
        let context = snapshot.context();
        let mut inventory = Inventory {
            root: SafeRoot::open(context).unwrap(),
            directory: context.source().root(),
            files: BTreeMap::new(),
            runtimes: Vec::new(),
            uncertainties: BTreeSet::new(),
            visited: MAX_ENTRIES - 1,
            walked: BTreeSet::new(),
            guessing: false,
            named: BTreeMap::new(),
        };
        let role = FileRole::Configuration;
        assert!(inventory.read("package.json", role).unwrap().is_some());
        assert!(matches!(
            inventory.read("package.json", role),
            Err(ManifestError::TooMany)
        ));
        // Nor is that, or a file that changed meanwhile, taken for a word that
        // names no file.
        assert!(matches!(
            inventory.not_followed("x", "", ["a", "package.json"].into_iter()),
            Err(ManifestError::TooMany)
        ));
        // A link is not read, but it counts. A directory counts once, however
        // many scripts are in it.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("x", temp.path().join("catalog/link")).unwrap();
            assert!(matches!(
                inventory.tree("catalog", role),
                Err(ManifestError::TooMany)
            ));
            inventory.visited = 0;
            for _ in 0..2 {
                inventory.tree("catalog", role).unwrap();
                assert_eq!(inventory.visited, 1);
            }
        }
        inventory.visited = 0;
        inventory
            .not_followed("x", "", ["a", "package.json"].into_iter())
            .unwrap();
        std::fs::write(temp.path().join("package.json"), "{}").unwrap();
        assert!(matches!(
            inventory.not_followed("x", "", ["a", "package.json"].into_iter()),
            Err(ManifestError::File { .. })
        ));
    }

    #[test]
    fn paths_stay_below_the_root_without_decoding() {
        assert_eq!(resolve("", "./a/../b.mjs").unwrap(), "b.mjs");
        assert_eq!(resolve("a/b", "../c.mjs").unwrap(), "a/c.mjs");
        for (base, path) in [
            ("", ".."),
            ("a", "../../b"),
            ("a", "../../a/b"),
            ("", "/etc/passwd"),
            ("", "C:/x"),
            ("", "a\\b"),
            ("", "a%2Fb"),
            ("", "a?b"),
            ("", "a#b"),
            ("", "."),
        ] {
            assert_eq!(resolve(base, path), None, "{base} {path}");
        }
    }
}

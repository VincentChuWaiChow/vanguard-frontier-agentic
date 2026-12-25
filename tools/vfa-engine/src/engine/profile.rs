//! Desktop-only profile identity and cooperative, session-long writer ownership.
//!
//! This module never opens the legacy index, preferences, or operation journal.
//! Future writers must retain the owner (for example, in an `Arc<ProfileOwner>`)
//! before opening those files. OS locks exclude cooperating application writers;
//! they do not defend against a malicious process running as the same user.

use std::fs::{self, File, Metadata, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
#[cfg(windows)]
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("a private native data root is unavailable: {0}")]
    UnavailableDataRoot(&'static str),
    #[error("profile/data root must be absolute: {0:?}")]
    RelativeRoot(PathBuf),
    #[error("invalid private profile {path:?}: {reason}")]
    InvalidRoot { path: PathBuf, reason: &'static str },
    #[error("unsafe profile lock {path:?}: {reason}")]
    UnsafeLock { path: PathBuf, reason: &'static str },
    #[error("profile is already owned by another session: {root:?}")]
    Busy { root: PathBuf },
    #[error("cannot {operation} at {path:?}: {source}")]
    Io {
        operation: &'static str,
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Canonical native identity for one Desktop profile, not evidence of ownership.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfilePaths {
    root: PathBuf,
    journal: PathBuf,
    preferences: PathBuf,
    lock_file: PathBuf,
}

impl ProfilePaths {
    /// Establish only the selected private directory and canonicalize its identity.
    ///
    /// Without an override, Linux follows XDG: an absolute `XDG_DATA_HOME`,
    /// otherwise `$HOME/.local/share`. macOS/Windows use their native per-user
    /// data directories. When none can be named, discovery fails: nothing falls
    /// back to HOME itself, a temporary directory, or an in-memory profile.
    /// Existing directory permissions are never changed.
    /// On Windows, each directory created here gets a protected DACL with one
    /// inheritable full-access entry for the process token's user, so it never
    /// inherits the data root's ACL. An existing directory keeps its ACL and
    /// data, and is refused unless the token user owns it and its protected
    /// DACL allows only that user: it is never repaired or migrated.
    pub fn resolve(explicit_root: Option<&Path>) -> Result<Self, ProfileError> {
        let selected = match explicit_root {
            Some(path) => path.to_path_buf(),
            None => native_data_root()?
                .join("vanguard-frontier-agentic")
                .join("desktop"),
        };
        if !selected.is_absolute() {
            return Err(ProfileError::RelativeRoot(selected));
        }
        // Remove trailing separators/dot components without interpreting `..`
        // ahead of the filesystem (which could change symlink semantics).
        let selected: PathBuf = selected.components().collect();
        ensure_directory(&selected)?;
        validate_root(&selected)?;
        let root = fs::canonicalize(&selected)
            .map_err(|error| path_io("canonicalize profile", &selected, error))?;
        validate_root(&root)?;
        Ok(Self {
            journal: root.join("operations.sqlite"),
            preferences: root.join("preferences.json"),
            lock_file: root.join(".owner.lock"),
            root,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn journal(&self) -> &Path {
        &self.journal
    }

    pub fn preferences(&self) -> &Path {
        &self.preferences
    }

    pub fn lock_file(&self) -> &Path {
        &self.lock_file
    }
}

/// A temporary directory with a missing child the engine creates private to
/// this user: on Windows a `TempDir` keeps the ACL of %TEMP%, which is refused.
#[cfg(test)]
pub(crate) fn private_temp_dir() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let profile = ProfilePaths::resolve(Some(&temp.path().join("profile"))).unwrap();
    let root = profile.root().to_path_buf();
    (temp, root)
}

/// Non-clonable owner: dropping it releases the OS lock.
///
/// No PID/liveness inference, lock-file truncation, unlink, or replacement is
/// involved. `File` makes this guard `Send + Sync`; sharing the guard with `Arc`
/// retains the *same* ownership rather than opening another lock handle.
#[derive(Debug)]
pub struct ProfileOwner {
    paths: ProfilePaths,
    lock: File,
}

impl Drop for ProfileOwner {
    /// Unlock, do not only close: on Unix a program that another thread is just
    /// starting has a copy of the open file until it runs, and a lock lasts until
    /// the last copy is closed. Closing releases it if this fails.
    fn drop(&mut self) {
        let _ = fs2::FileExt::unlock(&self.lock);
    }
}

impl ProfileOwner {
    pub fn acquire(paths: ProfilePaths) -> Result<Self, ProfileError> {
        validate_root(paths.root())?;
        #[cfg_attr(not(unix), allow(unused_variables))]
        let missing = match fs::symlink_metadata(paths.lock_file()) {
            Ok(metadata) => {
                validate_lock(paths.lock_file(), &metadata)?;
                false
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => true,
            Err(error) => return Err(path_io("inspect profile lock", paths.lock_file(), error)),
        };
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC);
        #[cfg(windows)]
        // Open reparse points themselves for rejection, and forbid deletion
        // sharing while the handle is held. Read/write sharing permits a second
        // session to reach the actual OS lock and receive the named Busy error.
        options.custom_flags(0x0020_0000).share_mode(0x0000_0003);
        let lock = options
            .open(paths.lock_file())
            .map_err(|error| path_io("open profile lock", paths.lock_file(), error))?;
        // The umask can narrow the mode of a lock this call just created.
        #[cfg(unix)]
        if missing {
            lock.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|error| path_io("set private lock mode", paths.lock_file(), error))?;
        }
        validate_open_lock(paths.lock_file(), &lock)?;
        if let Err(error) = fs2::FileExt::try_lock_exclusive(&lock) {
            let contended = fs2::lock_contended_error().raw_os_error();
            if error.kind() == io::ErrorKind::WouldBlock
                || (contended.is_some() && contended == error.raw_os_error())
            {
                return Err(ProfileError::Busy {
                    root: paths.root.clone(),
                });
            }
            return Err(path_io(
                "lock profile exclusively",
                paths.lock_file(),
                error,
            ));
        }
        validate_open_lock(paths.lock_file(), &lock)?;
        Ok(Self { paths, lock })
    }

    pub fn paths(&self) -> &ProfilePaths {
        &self.paths
    }
}

/// The XDG Base Directory rule: an absolute `XDG_DATA_HOME`, otherwise
/// `$HOME/.local/share`. An empty or relative value is ignored, as the
/// specification says. HOME must already be a directory of the effective user:
/// it is never created, and another user's HOME (as under `sudo -E`) would get
/// directories that user cannot remove.
#[cfg(target_os = "linux")]
fn native_data_root() -> Result<PathBuf, ProfileError> {
    let absolute = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if let Some(root) = absolute("XDG_DATA_HOME") {
        return Ok(root);
    }
    absolute("HOME")
        .filter(|home| {
            // SAFETY: geteuid has no preconditions and does not mutate state.
            let euid = unsafe { libc::geteuid() };
            fs::metadata(home).is_ok_and(|metadata| metadata.is_dir() && metadata.uid() == euid)
        })
        .map(|home| home.join(".local").join("share"))
        .ok_or(ProfileError::UnavailableDataRoot(
            "no absolute XDG_DATA_HOME, and HOME is not an absolute existing directory of the effective user",
        ))
}

#[cfg(any(target_os = "macos", windows))]
fn native_data_root() -> Result<PathBuf, ProfileError> {
    dirs_next::data_local_dir().ok_or(ProfileError::UnavailableDataRoot(
        "native per-user data directory is unavailable",
    ))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn native_data_root() -> Result<PathBuf, ProfileError> {
    Err(ProfileError::UnavailableDataRoot(
        "native profile discovery is unsupported on this platform",
    ))
}

fn ensure_directory(path: &Path) -> Result<(), ProfileError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(ProfileError::InvalidRoot {
            path: path.to_path_buf(),
            reason: "expected a directory, not a symlink or non-directory",
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            // A directory created here before a later `..` would sit outside
            // the profile, so a missing one is never created.
            if path.ends_with("..") {
                return Err(ProfileError::InvalidRoot {
                    path: path.to_path_buf(),
                    reason: "a missing directory precedes `..`",
                });
            }
            let parent = path.parent().ok_or_else(|| ProfileError::InvalidRoot {
                path: path.to_path_buf(),
                reason: "missing parent directory",
            })?;
            // Only the selected root must not be a link; an existing ancestor
            // may be a link to a directory, as canonicalize later allows.
            if !fs::metadata(parent).is_ok_and(|metadata| metadata.is_dir()) {
                ensure_directory(parent)?;
            }
            #[cfg(unix)]
            let created = fs::DirBuilder::new().mode(0o700).create(path);
            #[cfg(windows)]
            let created = owner_only::create_dir(path);
            #[cfg(not(any(unix, windows)))]
            let created = fs::create_dir(path);
            match created {
                Ok(()) => {
                    // The umask can narrow the requested mode.
                    #[cfg(unix)]
                    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
                        .map_err(|error| path_io("set private directory mode", path, error))?;
                    Ok(())
                }
                // Not ours: resolve validates the selected root itself, and a
                // non-directory ancestor fails the next create.
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
                Err(error) => Err(path_io("create private directory", path, error)),
            }
        }
        Err(error) => Err(path_io("inspect profile directory", path, error)),
    }
}

/// Windows refusal of an existing root: nothing is repaired or migrated.
#[cfg(windows)]
const NOT_PRIVATE_ROOT: &str = "profile directory is not private to the current user (owner or ACL); choose a new empty location or recreate it, existing data is not changed";

fn validate_root(path: &Path) -> Result<(), ProfileError> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| path_io("inspect private profile", path, error))?;
    let reason = if !metadata.is_dir() || metadata.file_type().is_symlink() {
        Some("expected a real directory")
    } else if metadata.permissions().readonly() {
        Some("directory is read-only")
    } else {
        #[cfg(unix)]
        {
            // SAFETY: geteuid has no preconditions and does not mutate state.
            if metadata.uid() != unsafe { libc::geteuid() } {
                Some("directory is not owned by the effective user")
            } else if metadata.permissions().mode() & 0o777 != 0o700 {
                Some("directory must have private owner rwx permissions (0700)")
            } else {
                None
            }
        }
        #[cfg(windows)]
        {
            if !owner_only::private_directory(path)
                .map_err(|error| path_io("inspect private profile security", path, error))?
            {
                Some(NOT_PRIVATE_ROOT)
            } else {
                None
            }
        }
        #[cfg(not(any(unix, windows)))]
        {
            None
        }
    };
    match reason {
        Some(reason) => Err(ProfileError::InvalidRoot {
            path: path.to_path_buf(),
            reason,
        }),
        None => Ok(()),
    }
}

fn validate_lock(path: &Path, metadata: &Metadata) -> Result<(), ProfileError> {
    let mut reason = None;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        reason = Some("expected a regular non-symlink file");
    } else if metadata.permissions().readonly() {
        reason = Some("lock file is read-only");
    }
    #[cfg(unix)]
    {
        // SAFETY: geteuid has no preconditions and does not mutate state.
        if metadata.uid() != unsafe { libc::geteuid() }
            || metadata.permissions().mode() & 0o777 != 0o600
            || metadata.nlink() != 1
        {
            reason = Some("lock must be user-owned, private (0600), and single-link");
        }
    }
    #[cfg(windows)]
    if metadata.file_attributes() & 0x400 != 0 {
        reason = Some("lock cannot be a reparse point");
    }
    match reason {
        Some(reason) => Err(ProfileError::UnsafeLock {
            path: path.to_path_buf(),
            reason,
        }),
        None => Ok(()),
    }
}

fn validate_open_lock(path: &Path, file: &File) -> Result<(), ProfileError> {
    let opened = file
        .metadata()
        .map_err(|error| path_io("inspect open lock", path, error))?;
    let named =
        fs::symlink_metadata(path).map_err(|error| path_io("inspect named lock", path, error))?;
    validate_lock(path, &opened)?;
    validate_lock(path, &named)?;
    #[cfg(unix)]
    if opened.dev() != named.dev() || opened.ino() != named.ino() {
        return Err(ProfileError::UnsafeLock {
            path: path.to_path_buf(),
            reason: "lock path no longer names the open file",
        });
    }
    // The name is re-opened no-follow with FILE_READ_ATTRIBUTES only, which
    // neither reads the byte-range-locked bytes nor conflicts with sharing.
    #[cfg(windows)]
    {
        use crate::fs_identity::{id_of, id_of_path_no_follow, NoFollowError, NodeKind};
        let opened =
            id_of(file).map_err(|error| path_io("identify open lock", path, error.into()))?;
        // A reparse point or non-file now at the name is not the open file.
        let named = match id_of_path_no_follow(path, NodeKind::File) {
            Ok(named) => Some(named),
            Err(NoFollowError::Io(error)) => {
                return Err(path_io("identify named lock", path, error))
            }
            Err(_) => None,
        };
        if named != Some(opened) {
            return Err(ProfileError::UnsafeLock {
                path: path.to_path_buf(),
                reason: "lock path no longer names the open file",
            });
        }
        if !owner_only::private_file(file)
            .map_err(|error| path_io("inspect lock security", path, error))?
        {
            return Err(ProfileError::UnsafeLock {
                path: path.to_path_buf(),
                reason: "lock is not private to the current user (owner or ACL)",
            });
        }
    }
    Ok(())
}

/// Owner-only directory creation: the security descriptor is applied by
/// `CreateDirectoryW` itself, so the directory never exists with the parent's
/// inherited ACL, not even briefly. The read-only privacy checks here hold an
/// existing root, the lock and the journal files to the same user-only rule.
#[cfg(windows)]
pub(crate) mod owner_only {
    use std::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;
    use std::ptr;

    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, HANDLE};
    use windows_sys::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows_sys::Win32::Security::{
        EqualSid, GetAce, GetSecurityDescriptorControl, GetTokenInformation, TokenUser,
        ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
        PSID, SECURITY_ATTRIBUTES, SE_DACL_PROTECTED, TOKEN_QUERY, TOKEN_USER,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateDirectoryW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, READ_CONTROL,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    use crate::fs_identity::{check_opened, NodeKind};

    // winnt.h ACE types, without enabling another windows-sys feature. Only
    // these allow access; the deny family may stay in a private DACL.
    const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
    const DENY_ACE_TYPES: [u8; 4] = [
        1,  // ACCESS_DENIED_ACE_TYPE
        6,  // ACCESS_DENIED_OBJECT_ACE_TYPE
        10, // ACCESS_DENIED_CALLBACK_ACE_TYPE
        12, // ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE
    ];

    /// Whether the directory at `path` (not followed if a reparse point) is
    /// private: see [`private_file`]; its DACL must also be protected, so
    /// nothing a parent grants later reaches it.
    pub(crate) fn private_directory(path: &Path) -> io::Result<bool> {
        let directory = OpenOptions::new()
            .access_mode(READ_CONTROL | FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .open(path)?;
        check_opened(&directory, NodeKind::Directory)?;
        private(&directory, true)
    }

    /// Whether an open file (its handle needs READ_CONTROL) is private: the
    /// process token's user owns it, its DACL is present, and every
    /// access-allowed entry, inherited or explicit, names that user only.
    /// Any other allowing entry type is refused. Read-only: nothing is changed.
    pub(crate) fn private_file(file: &File) -> io::Result<bool> {
        private(file, false)
    }

    fn private(file: &File, protected: bool) -> io::Result<bool> {
        let user = TokenUserSid::current()?;
        let mut owner: PSID = ptr::null_mut();
        let mut dacl: *mut ACL = ptr::null_mut();
        let mut descriptor: *mut c_void = ptr::null_mut();
        // SAFETY: the handle is owned by `file` and stays open for the call;
        // every out pointer is a valid local or null for information not
        // requested.
        let status = unsafe {
            GetSecurityInfo(
                file.as_raw_handle(),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                &mut owner,
                ptr::null_mut(),
                &mut dacl,
                ptr::null_mut(),
                &mut descriptor,
            )
        };
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let descriptor = LocalBuffer(descriptor);
        // A null DACL grants everyone full access.
        // SAFETY: `owner` points into the live descriptor; `user.sid()` lives
        // as long as `user`.
        if dacl.is_null() || owner.is_null() || unsafe { EqualSid(owner, user.sid()) } == 0 {
            return Ok(false);
        }
        let mut control = 0u16;
        let mut revision = 0u32;
        // SAFETY: `descriptor` is the live descriptor returned above.
        if unsafe { GetSecurityDescriptorControl(descriptor.0, &mut control, &mut revision) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if protected && control & SE_DACL_PROTECTED == 0 {
            return Ok(false);
        }
        // SAFETY: `dacl` points into the live descriptor, which `descriptor`
        // frees only after this loop; each entry is read only within the type
        // its header declares.
        unsafe {
            for index in 0..u32::from((*dacl).AceCount) {
                let mut entry = ptr::null_mut();
                if GetAce(dacl, index, &mut entry) == 0 {
                    return Err(io::Error::last_os_error());
                }
                let kind = (*entry.cast::<ACE_HEADER>()).AceType;
                let allowed = if kind == ACCESS_ALLOWED_ACE_TYPE {
                    let ace = entry.cast::<ACCESS_ALLOWED_ACE>();
                    let sid = ptr::addr_of_mut!((*ace).SidStart).cast();
                    EqualSid(sid, user.sid()) != 0
                } else {
                    DENY_ACE_TYPES.contains(&kind)
                };
                if !allowed {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Frees a `LocalAlloc`-ed buffer returned by a Win32 conversion call.
    struct LocalBuffer(*mut c_void);

    impl Drop for LocalBuffer {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: the pointer came from a Win32 call documented to
                // allocate with LocalAlloc, and it is freed exactly once here.
                unsafe { LocalFree(self.0) };
            }
        }
    }

    /// Closes a token handle opened by `OpenProcessToken`.
    struct Token(HANDLE);

    impl Drop for Token {
        fn drop(&mut self) {
            // SAFETY: the handle was opened by OpenProcessToken, is owned only
            // by this guard, and is closed exactly once here.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// The process token's user SID (`TokenUser`), in a buffer it owns.
    pub(super) struct TokenUserSid {
        // u64 words keep the TOKEN_USER header aligned for pointer reads.
        buffer: Vec<u64>,
    }

    impl TokenUserSid {
        pub(super) fn current() -> io::Result<Self> {
            let mut handle: HANDLE = ptr::null_mut();
            // SAFETY: GetCurrentProcess returns a pseudo-handle that needs no
            // closing; the out pointer is a valid local.
            if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle) } == 0 {
                return Err(io::Error::last_os_error());
            }
            let token = Token(handle);
            let mut needed = 0u32;
            // SAFETY: a size query with a null buffer of length zero writes
            // only the required length to a valid local; failure is expected.
            unsafe { GetTokenInformation(token.0, TokenUser, ptr::null_mut(), 0, &mut needed) };
            if needed == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
            // SAFETY: the buffer is writable for at least `needed` bytes and
            // 8-byte aligned, which satisfies TOKEN_USER's alignment.
            let filled = unsafe {
                GetTokenInformation(
                    token.0,
                    TokenUser,
                    buffer.as_mut_ptr().cast(),
                    needed,
                    &mut needed,
                )
            };
            if filled == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Self { buffer })
        }

        /// Valid for as long as `self` lives: the SID points into `buffer`.
        pub(super) fn sid(&self) -> PSID {
            // SAFETY: GetTokenInformation(TokenUser) filled the buffer with a
            // TOKEN_USER header whose SID pointer refers to the same buffer.
            unsafe { (*self.buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid }
        }

        /// The SID in string form, for example `S-1-5-21-...`.
        pub(super) fn to_sid_string(&self) -> io::Result<String> {
            let mut text: *mut u16 = ptr::null_mut();
            // SAFETY: `sid()` is a valid SID while `self` lives; the out
            // pointer is a valid local.
            if unsafe { ConvertSidToStringSidW(self.sid(), &mut text) } == 0 {
                return Err(io::Error::last_os_error());
            }
            let text = LocalBuffer(text.cast());
            let start = text.0.cast::<u16>().cast_const();
            let mut len = 0;
            // SAFETY: on success the call returns a NUL-terminated UTF-16
            // string, read here only up to its terminator while `text` lives.
            let wide = unsafe {
                while *start.add(len) != 0 {
                    len += 1;
                }
                std::slice::from_raw_parts(start, len)
            };
            Ok(String::from_utf16_lossy(wide))
        }
    }

    /// Create one directory whose DACL is protected (nothing inherited from
    /// the parent) and holds exactly one entry: the current user, full access,
    /// inherited by files and subdirectories. No SYSTEM or Administrators.
    pub(super) fn create_dir(path: &Path) -> io::Result<()> {
        let sid = TokenUserSid::current()?.to_sid_string()?;
        let sddl: Vec<u16> = format!("O:{sid}D:P(A;OICI;FA;;;{sid})")
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let mut descriptor: *mut c_void = ptr::null_mut();
        // SAFETY: `sddl` is NUL-terminated and outlives the call; the
        // descriptor out pointer is a valid local; the size pointer may be null.
        let converted = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            )
        };
        if converted == 0 {
            return Err(io::Error::last_os_error());
        }
        let descriptor = LocalBuffer(descriptor);
        let wide = native_path(path)?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: 0,
        };
        // SAFETY: `wide` is NUL-terminated; `attributes` and the descriptor it
        // points to stay alive until the call returns.
        if unsafe { CreateDirectoryW(wide.as_ptr(), &attributes) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// NUL-terminated wide path, as `fs::create_dir` would pass it: an interior
    /// NUL is refused, and a path too long for the plain Win32 form is made
    /// absolute (normalized like any Win32 path) and given the `\\?\` prefix.
    fn native_path(path: &Path) -> io::Result<Vec<u16>> {
        // CreateDirectoryW's plain-path limit: MAX_PATH less an 8.3 file name.
        const PLAIN_LIMIT: usize = 248;
        let plain: Vec<u16> = path.as_os_str().encode_wide().collect();
        if plain.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "path contains an interior NUL",
            ));
        }
        // std counts the terminating NUL against the limit, so the plain form
        // keeps at most PLAIN_LIMIT - 2 units, as fs::create_dir does.
        let mut wide = if plain.len() + 1 < PLAIN_LIMIT || plain.starts_with(&wide_str(r"\\?\")) {
            plain
        } else {
            let full: Vec<u16> = std::path::absolute(path)?
                .as_os_str()
                .encode_wide()
                .collect();
            if full.starts_with(&wide_str(r"\\?\")) {
                full
            } else if let Some(device) = full.strip_prefix(&wide_str(r"\\.\")[..]) {
                // A device-namespace path becomes verbatim, as std does.
                let mut verbatim = wide_str(r"\\?\");
                verbatim.extend_from_slice(device);
                verbatim
            } else if let Some(share) = full.strip_prefix(&wide_str(r"\\")[..]) {
                let mut verbatim = wide_str(r"\\?\UNC\");
                verbatim.extend_from_slice(share);
                verbatim
            } else {
                let mut verbatim = wide_str(r"\\?\");
                verbatim.extend_from_slice(&full);
                verbatim
            }
        };
        wide.push(0);
        Ok(wide)
    }

    fn wide_str(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }
}

fn path_io(operation: &'static str, path: &Path, source: io::Error) -> ProfileError {
    ProfileError::Io {
        operation,
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_owner_frees_the_profile_while_a_copy_of_its_handle_lives() {
        let temp = tempfile::tempdir().unwrap();
        let paths = ProfilePaths::resolve(Some(&temp.path().join("profile"))).unwrap();
        let owner = ProfileOwner::acquire(paths.clone()).unwrap();
        // What a program has that another thread is just starting.
        let _copy = owner.lock.try_clone().unwrap();
        assert!(matches!(
            ProfileOwner::acquire(paths.clone()),
            Err(ProfileError::Busy { .. })
        ));
        drop(owner);
        ProfileOwner::acquire(paths).unwrap();
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW,
        SetNamedSecurityInfoW, SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows_sys::Win32::Security::{
        EqualSid, GetAce, GetSecurityDescriptorControl, GetSecurityDescriptorDacl,
        ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION,
        INHERITED_ACE, OBJECT_INHERIT_ACE, OWNER_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION, PSID, SE_DACL_PROTECTED,
        UNPROTECTED_DACL_SECURITY_INFORMATION,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ALL_ACCESS, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    };

    /// winnt.h `ACCESS_ALLOWED_ACE_TYPE`, without enabling another feature.
    const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;

    #[derive(Debug, PartialEq, Eq)]
    struct Ace {
        kind: u8,
        flags: u8,
        mask: u32,
        current_user: bool,
    }

    #[derive(Debug, PartialEq, Eq)]
    struct Dacl {
        protected: bool,
        aces: Vec<Ace>,
    }

    /// Read a path's DACL as the OS stores it; a null DACL fails the test.
    fn dacl_of(path: &Path, user: &owner_only::TokenUserSid) -> Dacl {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut dacl: *mut ACL = ptr::null_mut();
        let mut descriptor = ptr::null_mut();
        // SAFETY: `wide` is NUL-terminated; every out pointer is a valid local
        // or null for information not requested.
        let status = unsafe {
            GetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut dacl,
                ptr::null_mut(),
                &mut descriptor,
            )
        };
        assert_eq!(status, 0, "GetNamedSecurityInfoW({path:?})");
        assert!(!dacl.is_null(), "a null DACL grants everyone access");
        let mut control = 0u16;
        let mut revision = 0u32;
        // SAFETY: `descriptor` is the live descriptor returned above.
        let read = unsafe { GetSecurityDescriptorControl(descriptor, &mut control, &mut revision) };
        assert_ne!(read, 0, "GetSecurityDescriptorControl({path:?})");
        let mut aces = Vec::new();
        // SAFETY: `dacl` points into the live descriptor; each ACE pointer is
        // read only within its header-declared type before the descriptor is
        // freed, exactly once, at the end of this block.
        unsafe {
            for index in 0..u32::from((*dacl).AceCount) {
                let mut entry = ptr::null_mut();
                assert_ne!(GetAce(dacl, index, &mut entry), 0, "GetAce({index})");
                let header = &*entry.cast::<ACE_HEADER>();
                let (mask, current_user) = if header.AceType == ACCESS_ALLOWED_ACE_TYPE {
                    let allowed = &*entry.cast::<ACCESS_ALLOWED_ACE>();
                    let sid = ptr::addr_of!(allowed.SidStart).cast_mut().cast();
                    (allowed.Mask, EqualSid(sid, user.sid()) != 0)
                } else {
                    (0, false)
                };
                aces.push(Ace {
                    kind: header.AceType,
                    flags: header.AceFlags,
                    mask,
                    current_user,
                });
            }
            LocalFree(descriptor);
        }
        Dacl {
            protected: control & SE_DACL_PROTECTED != 0,
            aces,
        }
    }

    /// Whether the token user owns `path`: an elevated administrator's token
    /// would otherwise make the Administrators group the owner.
    fn owned_by_user(path: &Path, user: &owner_only::TokenUserSid) -> bool {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut owner: PSID = ptr::null_mut();
        let mut descriptor = ptr::null_mut();
        // SAFETY: `wide` is NUL-terminated; every out pointer is a valid local
        // or null for information not requested.
        let status = unsafe {
            GetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION,
                &mut owner,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                &mut descriptor,
            )
        };
        assert_eq!(status, 0, "GetNamedSecurityInfoW({path:?})");
        // SAFETY: `owner` points into the live descriptor, which is freed
        // exactly once after the comparison.
        unsafe {
            let same = EqualSid(owner, user.sid()) != 0;
            LocalFree(descriptor);
            same
        }
    }

    #[test]
    fn created_profile_directories_get_one_protected_current_user_entry() {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path().join("missing parent");
        let root = parent.join("desktop");
        let paths = ProfilePaths::resolve(Some(&root)).unwrap();
        let owner = ProfileOwner::acquire(paths.clone()).unwrap();
        fs::write(owner.paths().preferences(), b"{}").unwrap();
        let user = owner_only::TokenUserSid::current().unwrap();
        assert!(user.to_sid_string().unwrap().starts_with("S-1-"));
        let own = Ace {
            kind: ACCESS_ALLOWED_ACE_TYPE,
            flags: (OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE) as u8,
            mask: FILE_ALL_ACCESS,
            current_user: true,
        };
        for created in [&parent, paths.root()] {
            assert!(owned_by_user(created, &user), "{created:?}");
            assert_eq!(
                dacl_of(created, &user),
                Dacl {
                    protected: true,
                    aces: vec![Ace { ..own }],
                },
                "{created:?}"
            );
        }
        let inherited = Ace {
            flags: INHERITED_ACE as u8,
            ..own
        };
        for file in [paths.lock_file(), paths.preferences()] {
            assert_eq!(
                dacl_of(file, &user),
                Dacl {
                    protected: false,
                    aces: vec![Ace { ..inherited }],
                },
                "{file:?}"
            );
        }
        drop(owner);
    }

    /// A root past the plain Win32 length goes through the `\\?\` form and
    /// still gets the one protected entry.
    #[test]
    fn a_long_created_root_gets_the_same_acl() {
        let dir = tempfile::tempdir().unwrap();
        let mut root = dir.path().to_path_buf();
        for index in 0..6 {
            root.push(format!("segment-{index}-{}", "x".repeat(40)));
        }
        assert!(root.as_os_str().len() > 260, "{}", root.as_os_str().len());
        let paths = ProfilePaths::resolve(Some(&root)).unwrap();
        let user = owner_only::TokenUserSid::current().unwrap();
        assert!(owned_by_user(paths.root(), &user));
        let dacl = dacl_of(paths.root(), &user);
        assert!(dacl.protected);
        assert_eq!(dacl.aces.len(), 1, "{dacl:?}");
        assert!(dacl.aces[0].current_user);
    }

    /// Adds an explicit Everyone read entry to a file this test created; the
    /// entries it inherits from the private profile stay.
    fn grant_everyone_read(path: &Path) {
        set_dacl(path, "D:(A;;FR;;;WD)", false);
    }

    /// Sets the explicit DACL of a path this test created from SDDL; when not
    /// `protected`, the entries it inherits stay.
    fn set_dacl(path: &Path, sddl: &str, protected: bool) {
        let sddl: Vec<u16> = sddl.encode_utf16().chain(Some(0)).collect();
        let protection = if protected {
            PROTECTED_DACL_SECURITY_INFORMATION
        } else {
            UNPROTECTED_DACL_SECURITY_INFORMATION
        };
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut descriptor = ptr::null_mut();
        let (mut present, mut defaulted) = (0, 0);
        let mut dacl: *mut ACL = ptr::null_mut();
        // SAFETY: both strings are NUL-terminated; every out pointer is a
        // valid local; `dacl` points into `descriptor`, which is freed exactly
        // once after the set call.
        unsafe {
            assert_ne!(
                ConvertStringSecurityDescriptorToSecurityDescriptorW(
                    sddl.as_ptr(),
                    SDDL_REVISION_1,
                    &mut descriptor,
                    ptr::null_mut(),
                ),
                0
            );
            assert_ne!(
                GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted),
                0
            );
            let status = SetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | protection,
                ptr::null_mut(),
                ptr::null_mut(),
                dacl,
                ptr::null(),
            );
            LocalFree(descriptor);
            assert_eq!(status, 0, "SetNamedSecurityInfoW({path:?})");
        }
    }

    fn is_not_private_root(result: &Result<ProfilePaths, ProfileError>) -> bool {
        matches!(result, Err(ProfileError::InvalidRoot { reason, .. })
            if reason.contains("not private to the current user"))
    }

    /// An engine-created profile passes again: re-resolve, re-acquire, and a
    /// reopened journal; its preferences file inherits only the user entry.
    #[test]
    fn an_engine_created_profile_is_accepted_again_with_its_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("profile");
        let paths = ProfilePaths::resolve(Some(&root)).unwrap();
        let owner = std::sync::Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        fs::write(paths.preferences(), b"{}").unwrap();
        crate::persistence::operations::OperationJournal::open(owner.clone())
            .unwrap()
            .close()
            .unwrap();
        drop(owner);
        assert_eq!(ProfilePaths::resolve(Some(&root)).unwrap(), paths);
        let owner = std::sync::Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        crate::persistence::operations::OperationJournal::open(owner)
            .unwrap()
            .close()
            .unwrap();
        let user = owner_only::TokenUserSid::current().unwrap();
        for file in [paths.lock_file(), paths.journal(), paths.preferences()] {
            assert!(owned_by_user(file, &user), "{file:?}");
            assert!(
                dacl_of(file, &user).aces.iter().all(|ace| ace.current_user),
                "{file:?}"
            );
        }
    }

    /// REFUSE: an existing root with the ACL it inherited from %TEMP% is
    /// refused, and neither its ACL nor its data changes.
    #[test]
    fn an_existing_inherited_acl_profile_directory_is_refused_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("operations.sqlite"), b"existing data").unwrap();
        let user = owner_only::TokenUserSid::current().unwrap();
        let before = dacl_of(dir.path(), &user);
        assert!(!before.protected, "{before:?}");
        let refused = ProfilePaths::resolve(Some(dir.path()));
        assert!(is_not_private_root(&refused), "{refused:?}");
        assert_eq!(dacl_of(dir.path(), &user), before);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        assert_eq!(
            fs::read(dir.path().join("operations.sqlite")).unwrap(),
            b"existing data"
        );
    }

    /// A directory allowing only the user is still refused when its DACL is
    /// not protected: a later grant on a parent would reach it.
    #[test]
    fn an_unprotected_user_only_directory_is_refused_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let parent = ProfilePaths::resolve(Some(&dir.path().join("private parent"))).unwrap();
        let root = parent.root().join("inherited");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("preferences.json"), b"{}").unwrap();
        let user = owner_only::TokenUserSid::current().unwrap();
        let before = dacl_of(&root, &user);
        assert!(owned_by_user(&root, &user));
        assert!(!before.protected, "{before:?}");
        assert!(before.aces.iter().all(|ace| ace.current_user), "{before:?}");
        let refused = ProfilePaths::resolve(Some(&root));
        assert!(is_not_private_root(&refused), "{refused:?}");
        assert_eq!(dacl_of(&root, &user), before);
        assert_eq!(fs::read(root.join("preferences.json")).unwrap(), b"{}");
    }

    /// A private root whose lock grants another SID is refused at acquire.
    #[test]
    fn a_lock_granting_everyone_is_refused_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ProfilePaths::resolve(Some(&dir.path().join("profile"))).unwrap();
        drop(ProfileOwner::acquire(paths.clone()).unwrap());
        fs::write(paths.lock_file(), b"lock bytes").unwrap();
        grant_everyone_read(paths.lock_file());
        let user = owner_only::TokenUserSid::current().unwrap();
        let before = dacl_of(paths.lock_file(), &user);
        assert!(
            before.aces.iter().any(|ace| !ace.current_user),
            "{before:?}"
        );
        let refused = ProfileOwner::acquire(paths.clone());
        assert!(
            matches!(&refused, Err(ProfileError::UnsafeLock { reason, .. })
                if reason.contains("not private to the current user")),
            "{refused:?}"
        );
        assert_eq!(dacl_of(paths.lock_file(), &user), before);
        assert_eq!(fs::read(paths.lock_file()).unwrap(), b"lock bytes");
    }

    /// A protected root that also allows Everyone is refused: the per-entry
    /// rule applies to the root, not only the protection flag.
    #[test]
    fn a_protected_root_granting_everyone_is_refused_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ProfilePaths::resolve(Some(&dir.path().join("profile"))).unwrap();
        let user = owner_only::TokenUserSid::current().unwrap();
        let sid = user.to_sid_string().unwrap();
        set_dacl(
            paths.root(),
            &format!("D:P(A;OICI;FA;;;{sid})(A;OICI;FR;;;WD)"),
            true,
        );
        let before = dacl_of(paths.root(), &user);
        assert!(before.protected, "{before:?}");
        assert!(
            before.aces.iter().any(|ace| !ace.current_user),
            "{before:?}"
        );
        let refused = ProfilePaths::resolve(Some(paths.root()));
        assert!(is_not_private_root(&refused), "{refused:?}");
        assert_eq!(dacl_of(paths.root(), &user), before);
    }

    /// Only plain access-allowed entries can name the user: a conditional
    /// (callback) allow entry for Everyone on the lock is refused.
    #[test]
    fn a_lock_with_a_callback_allow_entry_is_refused_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ProfilePaths::resolve(Some(&dir.path().join("profile"))).unwrap();
        drop(ProfileOwner::acquire(paths.clone()).unwrap());
        set_dacl(
            paths.lock_file(),
            "D:(XA;;FR;;;WD;(Exists WIN://SYSAPPID))",
            false,
        );
        let user = owner_only::TokenUserSid::current().unwrap();
        let before = dacl_of(paths.lock_file(), &user);
        assert!(
            before
                .aces
                .iter()
                .any(|ace| ace.kind != ACCESS_ALLOWED_ACE_TYPE),
            "{before:?}"
        );
        let refused = ProfileOwner::acquire(paths.clone());
        assert!(
            matches!(&refused, Err(ProfileError::UnsafeLock { reason, .. })
                if reason.contains("not private to the current user")),
            "{refused:?}"
        );
        assert_eq!(dacl_of(paths.lock_file(), &user), before);
    }

    /// A private root whose journal grants another SID: the profile is owned,
    /// but the journal is refused before SQLite opens it.
    #[test]
    fn a_journal_granting_everyone_is_refused_unchanged() {
        use crate::persistence::operations::{JournalError, OperationJournal};
        let dir = tempfile::tempdir().unwrap();
        let paths = ProfilePaths::resolve(Some(&dir.path().join("profile"))).unwrap();
        let owner = std::sync::Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        OperationJournal::open(owner.clone())
            .unwrap()
            .close()
            .unwrap();
        grant_everyone_read(paths.journal());
        let user = owner_only::TokenUserSid::current().unwrap();
        let before = (
            dacl_of(paths.journal(), &user),
            fs::read(paths.journal()).unwrap(),
        );
        assert!(
            before.0.aces.iter().any(|ace| !ace.current_user),
            "{before:?}"
        );
        let refused = OperationJournal::open(owner).map(drop);
        assert!(
            matches!(&refused, Err(JournalError::InvalidStore(reason))
                if reason.contains("private to the current user")),
            "{refused:?}"
        );
        let after = (
            dacl_of(paths.journal(), &user),
            fs::read(paths.journal()).unwrap(),
        );
        assert_eq!(after, before);
    }

    /// `acquire` opens the lock without delete sharing, so its own handle
    /// cannot be renamed away between the open and this check. A handle that
    /// shares delete stands in for that window here.
    #[test]
    fn a_replaced_lock_path_no_longer_names_the_open_file() {
        let temp = tempfile::tempdir().unwrap();
        let profile = ProfilePaths::resolve(Some(&temp.path().join("profile"))).unwrap();
        let dir = profile.root();
        let path = dir.join(".owner.lock");
        fs::write(&path, b"lock").unwrap();
        let held = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .open(&path)
            .unwrap();
        validate_open_lock(&path, &held).unwrap();
        fs::rename(&path, dir.join("moved")).unwrap();
        fs::write(&path, b"lock").unwrap();
        let replaced = validate_open_lock(&path, &held);
        assert!(
            matches!(
                &replaced,
                Err(ProfileError::UnsafeLock { reason, .. })
                    if *reason == "lock path no longer names the open file"
            ),
            "{replaced:?}"
        );
        fs::remove_file(&path).unwrap();
        assert!(matches!(
            validate_open_lock(&path, &held),
            Err(ProfileError::Io { .. })
        ));
        fs::rename(dir.join("moved"), &path).unwrap();
        validate_open_lock(&path, &held).unwrap();
    }
}

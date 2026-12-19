//! Windows native file identity and no-follow opens.
//!
//! Identity is the volume serial number plus the 128-bit file identifier from
//! `GetFileInformationByHandleEx(FileIdInfo)`. The 64-bit identifier of
//! `BY_HANDLE_FILE_INFORMATION` is not used: Microsoft documents that it is not
//! guaranteed to be unique on ReFS. Microsoft also documents that file systems
//! may reuse identifiers over time, so an equal identity means "the same object
//! as observed now", not proof that nothing changed in between.
//!
//! A no-follow open passes `FILE_FLAG_OPEN_REPARSE_POINT`, so a reparse point is
//! opened itself rather than its target, and then refuses every handle whose
//! attributes carry `FILE_ATTRIBUTE_REPARSE_POINT`, whatever its tag (symbolic
//! link, junction or any other). Every handle shares read, write and delete, so
//! holding one does not stop the user renaming or deleting the object itself.
//! It does stop a rename of any ancestor directory of the object (observed on
//! NTFS: os error 5, access denied) for as long as the handle is open; Unix has
//! no such effect. Every failure is returned; nothing falls back to path text,
//! sizes or timestamps.
//!
//! A cloud-file placeholder (an online-only file or folder) is not detected:
//! the cloud files API hides its reparse points from every process except sync
//! engines and processes whose main image is under `%SystemRoot%`, so the open
//! sees no `FILE_ATTRIBUTE_REPARSE_POINT` and accepts it as an ordinary object.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::size_of;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::{
    FileAttributeTagInfo, FileIdInfo, GetFileInformationByHandleEx, GetFileType,
    FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_TAG_INFO,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_READ_ATTRIBUTES,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TYPE_DISK,
};

/// Volume serial number plus the 128-bit file identifier of one object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowsFileId {
    pub volume: u64,
    pub file: u128,
}

/// What a no-follow open requires the object to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    File,
    Directory,
}

impl fmt::Display for NodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::File => "regular file",
            Self::Directory => "directory",
        })
    }
}

/// Why a no-follow open or identity query refused a path or handle.
#[derive(Debug, thiserror::Error)]
pub enum NoFollowError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("path is a reparse point")]
    ReparsePoint,
    #[error("expected a {0}")]
    WrongKind(NodeKind),
    #[error("file identity is not usable")]
    UnusableIdentity,
}

impl NoFollowError {
    /// True only for an operating-system "not found" result.
    pub fn is_not_found(&self) -> bool {
        matches!(self, Self::Io(error) if error.kind() == io::ErrorKind::NotFound)
    }
}

impl From<NoFollowError> for io::Error {
    fn from(error: NoFollowError) -> Self {
        match error {
            NoFollowError::Io(error) => error,
            other => io::Error::new(io::ErrorKind::InvalidData, other.to_string()),
        }
    }
}

/// Access requested by a no-follow open.
#[derive(Clone, Copy)]
enum Access {
    /// FILE_READ_ATTRIBUTES only: enough for identity and attribute queries.
    Attributes,
    /// GENERIC_READ, for reading a regular file's bytes.
    Read,
}

/// Opens `path` without following a reparse point and refuses anything that is
/// not a plain `kind`. A regular file is opened for reading; a directory only
/// with FILE_READ_ATTRIBUTES, which is all identity needs.
pub fn open_no_follow(path: &Path, kind: NodeKind) -> Result<File, NoFollowError> {
    let access = match kind {
        NodeKind::File => Access::Read,
        NodeKind::Directory => Access::Attributes,
    };
    open_with(path, kind, access)
}

/// Identity of an open handle.
pub fn id_of(file: &File) -> Result<WindowsFileId, NoFollowError> {
    let mut info = FILE_ID_INFO::default();
    // SAFETY: the handle is owned by `file` and stays open for the call; the
    // buffer is a live, writable FILE_ID_INFO and its exact size is passed.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileIdInfo,
            (&raw mut info).cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error().into());
    }
    // Lossless: the 16 identifier bytes in their stored order.
    let file = u128::from_le_bytes(info.FileId.Identifier);
    // An all-zero or all-ones identifier cannot tell files apart, so it is
    // refused rather than compared (a fail-closed house rule).
    if file == 0 || file == u128::MAX {
        return Err(NoFollowError::UnusableIdentity);
    }
    Ok(WindowsFileId {
        volume: info.VolumeSerialNumber,
        file,
    })
}

/// Identity of the object `path` names, opened no-follow with
/// FILE_READ_ATTRIBUTES only and held just for the query.
pub fn id_of_path_no_follow(path: &Path, kind: NodeKind) -> Result<WindowsFileId, NoFollowError> {
    id_of(&open_with(path, kind, Access::Attributes)?)
}

fn open_with(path: &Path, kind: NodeKind, access: Access) -> Result<File, NoFollowError> {
    let mut options = OpenOptions::new();
    match access {
        Access::Attributes => options.access_mode(FILE_READ_ATTRIBUTES),
        Access::Read => options.read(true),
    };
    let mut flags = FILE_FLAG_OPEN_REPARSE_POINT;
    if kind == NodeKind::Directory {
        // CreateFileW returns a directory handle only with backup semantics.
        flags |= FILE_FLAG_BACKUP_SEMANTICS;
    }
    options
        .custom_flags(flags)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE);
    let file = options.open(path)?;
    check_opened(&file, kind)?;
    Ok(file)
}

/// Refuses a handle that is a reparse point, not on a disk, or not `kind`.
fn check_opened(file: &File, kind: NodeKind) -> Result<(), NoFollowError> {
    // SAFETY: the handle is owned by `file` and stays open for the call.
    if unsafe { GetFileType(file.as_raw_handle()) } != FILE_TYPE_DISK {
        return Err(NoFollowError::WrongKind(kind));
    }
    let mut tag = FILE_ATTRIBUTE_TAG_INFO::default();
    // SAFETY: the handle is owned by `file` and stays open for the call; the
    // buffer is a live, writable FILE_ATTRIBUTE_TAG_INFO of the size passed.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileAttributeTagInfo,
            (&raw mut tag).cast(),
            size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error().into());
    }
    if tag.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(NoFollowError::ReparsePoint);
    }
    let directory = tag.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0;
    if directory != (kind == NodeKind::Directory) {
        return Err(NoFollowError::WrongKind(kind));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use tempfile::TempDir;

    fn junction(link: &Path, target: &Path) {
        let made = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }

    #[test]
    fn read_attributes_access_is_enough_for_a_128_bit_identity() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("a");
        std::fs::write(&path, b"x").unwrap();
        // Identity-only opens request FILE_READ_ATTRIBUTES and nothing else.
        let by_name = id_of_path_no_follow(&path, NodeKind::File).unwrap();
        let attributes_only = open_with(&path, NodeKind::File, Access::Attributes).unwrap();
        assert_eq!(id_of(&attributes_only).unwrap(), by_name);
        let read = open_no_follow(&path, NodeKind::File).unwrap();
        assert_eq!(id_of(&read).unwrap(), by_name);
        let directory = id_of_path_no_follow(dir.path(), NodeKind::Directory).unwrap();
        assert_eq!(directory.volume, by_name.volume);
        assert_ne!(directory.file, by_name.file);
    }

    #[test]
    fn distinct_files_and_hard_links_are_told_apart_by_identity() {
        let dir = TempDir::new().unwrap();
        let (a, b, link) = (
            dir.path().join("a"),
            dir.path().join("b"),
            dir.path().join("link"),
        );
        std::fs::write(&a, b"same bytes").unwrap();
        std::fs::write(&b, b"same bytes").unwrap();
        std::fs::hard_link(&a, &link).unwrap();
        let id = |path: &Path| id_of_path_no_follow(path, NodeKind::File).unwrap();
        assert_ne!(id(&a), id(&b));
        assert_eq!(id(&a), id(&link));
        // A different spelling of the same name is the same object.
        let upper = dir.path().join("A");
        assert_eq!(id(&upper), id(&a));
        let dotted = dir.path().join("sub").join("..").join("a");
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        assert_eq!(id(&dotted), id(&a));
    }

    #[test]
    fn reparse_points_and_wrong_kinds_are_refused_not_followed() {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("target");
        std::fs::create_dir(&target).unwrap();
        let linked = dir.path().join("linked");
        junction(&linked, &target);
        assert!(matches!(
            id_of_path_no_follow(&linked, NodeKind::Directory),
            Err(NoFollowError::ReparsePoint)
        ));
        // A junction is a directory, so a file open fails before any query.
        assert!(id_of_path_no_follow(&linked, NodeKind::File).is_err());
        assert!(matches!(
            open_no_follow(&linked, NodeKind::Directory),
            Err(NoFollowError::ReparsePoint)
        ));
        let file = dir.path().join("file");
        std::fs::write(&file, b"x").unwrap();
        assert!(matches!(
            open_no_follow(&file, NodeKind::Directory),
            Err(NoFollowError::WrongKind(NodeKind::Directory))
        ));
        // Without backup semantics a directory does not open as a file at all.
        assert!(open_no_follow(&target, NodeKind::File).is_err());
        let missing = open_no_follow(&dir.path().join("missing"), NodeKind::File).unwrap_err();
        assert!(missing.is_not_found(), "{missing:?}");
        // A file symbolic link, where this account may create one.
        let symlink = dir.path().join("symlink");
        match std::os::windows::fs::symlink_file(&file, &symlink) {
            Ok(()) => assert!(matches!(
                open_no_follow(&symlink, NodeKind::File),
                Err(NoFollowError::ReparsePoint)
            )),
            // ERROR_PRIVILEGE_NOT_HELD: no symlink privilege or Developer Mode.
            Err(error) if error.raw_os_error() == Some(1314) => println!(
                "SKIP reparse_points_and_wrong_kinds_are_refused_not_followed: no symlink \
                 privilege (os error 1314); file reparse-point refusal not exercised"
            ),
            Err(error) => panic!("cannot create the symlink: {error}"),
        }
    }

    #[test]
    fn a_held_handle_allows_renaming_the_object_but_blocks_its_ancestors() {
        // Renaming an ancestor of a held directory is refused while the
        // handle is open (a Windows limitation, recorded in the README).
        let dir = TempDir::new().unwrap();
        let parent = dir.path().join("parent");
        std::fs::create_dir_all(parent.join("child")).unwrap();
        let child = open_no_follow(&parent.join("child"), NodeKind::Directory).unwrap();
        let error = std::fs::rename(&parent, dir.path().join("parent-moved")).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(5), "{error}");
        drop(child);
        std::fs::rename(&parent, dir.path().join("parent-moved")).unwrap();

        let root = dir.path().join("root");
        std::fs::create_dir(&root).unwrap();
        let held = open_no_follow(&root, NodeKind::Directory).unwrap();
        let before = id_of(&held).unwrap();
        let moved = dir.path().join("moved");
        std::fs::rename(&root, &moved).unwrap();
        std::fs::create_dir(&root).unwrap();
        assert_eq!(id_of(&held).unwrap(), before);
        assert_eq!(
            id_of_path_no_follow(&moved, NodeKind::Directory).unwrap(),
            before
        );
        assert_ne!(
            id_of_path_no_follow(&root, NodeKind::Directory).unwrap(),
            before
        );
        let file = dir.path().join("file");
        std::fs::write(&file, b"x").unwrap();
        let reading = open_no_follow(&file, NodeKind::File).unwrap();
        std::fs::rename(&file, dir.path().join("renamed")).unwrap();
        std::fs::remove_file(dir.path().join("renamed")).unwrap();
        drop(reading);
    }
}

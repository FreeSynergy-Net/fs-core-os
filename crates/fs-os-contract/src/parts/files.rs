//! The parts that judge a folder or a file through an open handle: private folder, trusted path, file handle, module folder, key file.
//!
//! Pattern: Sealed Template - sealed traits with Away defaults; every judgement is made on the open handle (the no-follow rule),
//! never on a path twice. The path SYNTAX and its limits (separator, reserved names, length, case folding) are not here: they live in
//! the path format of a family; these parts only open, measure and store by handle, with one last check of their own (a name is ONE
//! plain name: no separator, no NUL, not `.` or `..`).

use std::ffi::OsStr;
use std::fs::File;
use std::path::{Path, PathBuf};

use crate::away::{Answer, AwayReason, away};
use crate::handle::OsHandle;
use crate::sealed::Sealed;

/// The ONE place where packaged module folders live: below the compiled system set, so no other set is widened for them.
pub const PACKAGED_MODULES: &str = "/usr/libexec/freesynergy/modules";

/// The ONE place where package-owned DATA of the system lives (the trusted keys of the door and the like): root owns every part of the
/// way, and it is the only data folder a system floor accepts next to the folders of the tools. A caller passes this constant and no
/// other data folder.
pub const SYSTEM_DATA: &str = "/usr/share/freesynergy";

/// A folder that is private to this person, held open. Only a node makes one, from a handle it judged: no field is public (the `compile_fail` row below proves only that, the seal itself is the checked rule OS-4), so no
/// other crate can build one from a handle of its own.
///
/// ```compile_fail,E0451
/// fn forge(handle: fs_os_contract::OsHandle) -> fs_os_contract::PrivateFolder {
///     fs_os_contract::PrivateFolder { handle }
/// }
/// ```
#[derive(Debug)]
pub struct PrivateFolder {
    handle: OsHandle,
}

#[cfg_attr(
    not(unix),
    allow(dead_code, reason = "only the unix nodes make these values")
)]
impl PrivateFolder {
    #[doc(hidden)]
    #[must_use]
    pub fn new(handle: OsHandle) -> Self {
        Self { handle }
    }

    /// The open handle of the folder, borrowed.
    #[must_use]
    pub fn handle(&self) -> crate::handle::OsBorrowed<'_> {
        crate::handle::borrowed(&self.handle)
    }
}

/// Who may own the way to a trusted path (the floor only narrows).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathFloor {
    /// Root or this person.
    Person,
    /// Root only, below one of the anchors (each below the compiled system folders).
    System {
        /// The folders the path must lie below.
        anchors: Vec<PathBuf>,
    },
    /// Root only, below the one place of root's own state (`/var/lib/freesynergy`): stage folders and the like. It is no place a tool is
    /// trusted from: `trust_tool` never uses it.
    RootState,
}

/// What a trusted path must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathTarget {
    /// A regular file.
    File,
    /// A folder.
    Folder,
}

/// The kind of install a module folder comes from: it says who may own it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    /// Put there by the package manager: owned by root.
    Packaged,
    /// The person's own install: owned by this user (and nobody else, root included).
    Unpackaged,
}

/// A file or folder that was judged, held open: the facts come from the handle. Only a node makes one, from a handle it judged: no
/// field is public, so no other crate can build one from a handle of its own.
///
/// ```compile_fail,E0451
/// fn forge(handle: fs_os_contract::OsHandle) -> fs_os_contract::Judged {
///     fs_os_contract::Judged { handle, device: 1, inode: 1 }
/// }
/// ```
#[derive(Debug)]
pub struct Judged {
    handle: OsHandle,
    device: u64,
    inode: u64,
}

#[cfg_attr(
    not(any(target_os = "linux", target_os = "android")),
    allow(dead_code, reason = "only the linux nodes make these values so far")
)]
impl Judged {
    #[doc(hidden)]
    #[must_use]
    pub fn new(handle: OsHandle, device: u64, inode: u64) -> Self {
        Self {
            handle,
            device,
            inode,
        }
    }

    #[doc(hidden)]
    #[must_use]
    pub fn owned_handle(&self) -> &OsHandle {
        &self.handle
    }

    /// The judged handle, borrowed: read or run through it, never by the path again.
    #[must_use]
    pub fn handle(&self) -> crate::handle::OsBorrowed<'_> {
        crate::handle::borrowed(&self.handle)
    }

    /// The device of the thing.
    #[must_use]
    pub const fn device(&self) -> u64 {
        self.device
    }

    /// The inode of the thing.
    #[must_use]
    pub const fn inode(&self) -> u64 {
        self.inode
    }

    /// The judged handle, taken out (it cannot be put back into a `Judged`).
    #[must_use]
    pub fn into_handle(self) -> OsHandle {
        self.handle
    }
}

/// The judged folder and file of a module folder. Only a node makes one: no field is public.
///
/// ```compile_fail,E0451
/// fn forge(folder: fs_os_contract::Judged, file: fs_os_contract::OsHandle) -> fs_os_contract::ModuleFolder {
///     fs_os_contract::ModuleFolder { folder, file }
/// }
/// ```
#[derive(Debug)]
pub struct ModuleFolder {
    folder: Judged,
    file: OsHandle,
}

#[cfg_attr(
    not(any(target_os = "linux", target_os = "android")),
    allow(dead_code, reason = "only the linux nodes make these values so far")
)]
impl ModuleFolder {
    #[doc(hidden)]
    #[must_use]
    pub fn new(folder: Judged, file: OsHandle) -> Self {
        Self { folder, file }
    }

    /// The judged folder.
    #[must_use]
    pub const fn folder(&self) -> &Judged {
        &self.folder
    }

    /// The judged file, borrowed (a path handle; read it through the file-handle part, never by the path).
    #[must_use]
    pub fn file(&self) -> crate::handle::OsBorrowed<'_> {
        crate::handle::borrowed(&self.file)
    }
}

/// Open a folder that only this person owns and can write.
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::PrivateFolderPart for Mine {}
/// ```
pub trait PrivateFolderPart: Sealed {
    /// Opens the folder through a no-follow handle and judges owner and mode on the handle.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when the folder is not private.
    fn open_private(&self, _folder: &Path) -> Answer<PrivateFolder> {
        away(AwayReason::NotAnswered)
    }
}

/// Judge a path by handle, ancestor by ancestor.
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::TrustedPathPart for Mine {}
/// ```
pub trait TrustedPathPart: Sealed {
    /// Walks the path by handle and hands back the final handle with its facts.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when a link, a foreign owner or a writable way is met.
    fn judge(&self, _path: &Path, _floor: &PathFloor, _target: PathTarget) -> Answer<Judged> {
        away(AwayReason::NotAnswered)
    }
}

/// Open and reopen files by handle.
///
/// `reopen_for_read` takes the JUDGED handle type, never a bare handle. A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::FileHandlePart for Mine {}
/// ```
pub trait FileHandlePart: Sealed {
    /// Opens ONE plain name below a judged folder with no-follow and judges the file on the handle.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when the name is not one plain name, or the file is not what the
    /// install and the target say.
    fn open_in(
        &self,
        _folder: &Judged,
        _name: &OsStr,
        _install: Install,
        _target: PathTarget,
    ) -> Answer<Judged> {
        away(AwayReason::NotAnswered)
    }

    /// A readable file from a judged handle.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when the handle cannot be read as a file.
    fn reopen_for_read(&self, _judged: &Judged) -> Answer<File> {
        away(AwayReason::NotAnswered)
    }
}

/// Check a module folder and its file.
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::ModuleFolderPart for Mine {}
/// ```
pub trait ModuleFolderPart: Sealed {
    /// The module folder `folder` and its file `file_name`: a packaged folder is judged under the system floor below
    /// [`PACKAGED_MODULES`], an unpackaged one under the person's floor; the file is a regular file with no setuid or setgid bit.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` names the first rule that does not hold.
    fn check_module_folder(
        &self,
        _folder: &Path,
        _file_name: &OsStr,
        _install: Install,
    ) -> Answer<ModuleFolder> {
        away(AwayReason::NotAnswered)
    }
}

/// Read a secret key file of THIS person through a private folder. For user-owned secrets only: a root-owned list (the door's trusted
/// keys) needs its own part.
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::KeyFilePart for Mine {}
/// ```
pub trait KeyFilePart: Sealed {
    /// The bytes of a key file (ONE plain name) below a private folder; a file that is not a regular file of this person, has a
    /// second link or any group or other permission is refused.
    ///
    /// # Errors
    /// `Away` when the family has no such rule (Windows until its ACL rule has rows); `Refused` when the file is loose, wrong or
    /// larger than the bound (`TooLarge`). `Refused(Gone)` means exactly "no such name in this folder" (the folder is a held handle):
    /// a store that wrote a key before must not read `Gone` as "start fresh"; a key that has disappeared is a refusal for the store.
    fn read_key(&self, _folder: &PrivateFolder, _name: &OsStr) -> Answer<Vec<u8>> {
        away(AwayReason::NotAnswered)
    }

    /// Creates a NEW key file (ONE plain name) below a private folder with exactly these bytes, mode 0600, owner this person, one link.
    /// It never overwrites and never follows a link: a name that is already there is refused whatever it is. The bytes go to a
    /// temporary name of the same folder first and get the final name by one atomic link, so the final name never holds half a key;
    /// the bytes and the new name (the folder) are flushed to disk before the answer; every failed path leaves no file behind.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused(AlreadyThere)` when the name is taken; `Refused(TooLarge)` for empty bytes
    /// or bytes over the bound of the part; `Refused(NotTrusted)` when the name is not one plain name.
    fn write_key(&self, _folder: &PrivateFolder, _name: &OsStr, _bytes: &[u8]) -> Answer<()> {
        away(AwayReason::NotAnswered)
    }
}

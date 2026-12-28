//! The module folder: the judged folder and file of a module, and the part that checks them.
//!
//! Pattern: Sealed Template - the same rule as the other folder parts (see `files`): judged by open handle, never by a path twice.

use std::ffi::OsStr;
use std::path::Path;

use super::files::{Install, Judged};
use crate::away::{Answer, AwayReason, away};
use crate::handle::OsHandle;
use crate::sealed::Sealed;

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

/// Check a module folder and its file.
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::ModuleFolderPart for Mine {}
/// ```
pub trait ModuleFolderPart: Sealed {
    /// The module folder `folder` and its file `file_name`: a packaged folder is judged under the system floor below
    /// [`PACKAGED_MODULES`](super::PACKAGED_MODULES), an unpackaged one under the person's floor; the file is a regular file with no setuid or setgid bit.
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

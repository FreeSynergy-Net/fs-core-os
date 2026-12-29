//! The node: one family's answers, picked ONCE by the composition root.
//!
//! Pattern: Composite (the family tree) + Null Object - `RootNode` answers every part `Away`; a family node wraps its parent and
//! overrides only what is its own. The node is picked by the TARGET (and, for the distro, by one handle-based read of `os-release`
//! made inside this crate, an unknown distro failing closed to the linux node with the program and package parts Away); never by an
//! environment variable, a setting or a flag.

use crate::parts::OutputFolderPart;
use crate::parts::{
    BootClockPart, FileHandlePart, KeyFilePart, LinkPart, ModuleFolderPart, PackageSystemPart,
    PeerPart, PlacesPart, PrivateFolderPart, PrivilegePart, ProcessImagePart, ProcessesPart,
    ScreenPart, SealedStartPart, TrustedPathPart, TrustedProgramPart,
};
use crate::sealed::Sealed;

/// The whole of an OS as the parts a family answers. A node is passed around by the composition root and used from many threads, so it is `Send + Sync`.
///
/// A crate outside `fs-core-os` cannot make a node:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::OsNode for Mine {}
/// ```
pub trait OsNode: Sealed + Send + Sync {
    /// The name of the family node (`os`, `unix`, `linux`, ...).
    fn name(&self) -> &'static str;
    /// The peer part.
    fn peer(&self) -> &dyn PeerPart;
    /// The trusted-path part.
    fn trusted_path(&self) -> &dyn TrustedPathPart;
    /// The trusted-program part.
    fn trusted_program(&self) -> &dyn TrustedProgramPart;
    /// The process-image part.
    fn process_image(&self) -> &dyn ProcessImagePart;
    /// The key-file part.
    fn key_file(&self) -> &dyn KeyFilePart;
    /// The private-folder part.
    fn private_folder(&self) -> &dyn PrivateFolderPart;
    /// The file-handle part.
    fn file_handle(&self) -> &dyn FileHandlePart;
    /// The module-folder part.
    fn module_folder(&self) -> &dyn ModuleFolderPart;
    /// The privilege part.
    fn privilege(&self) -> &dyn PrivilegePart;
    /// The boot-clock part.
    fn boot_clock(&self) -> &dyn BootClockPart;
    /// The link part.
    fn link(&self) -> &dyn LinkPart;
    /// The places part.
    fn places(&self) -> &dyn PlacesPart;
    /// The processes part.
    fn processes(&self) -> &dyn ProcessesPart;
    /// The package-system part.
    fn package_system(&self) -> &dyn PackageSystemPart;
    /// The screen part: every family is away until it gives it (a default, so a family written before this part stays a node).
    fn screen(&self) -> &dyn ScreenPart {
        &RootNode
    }
    /// The sealed-start part: every family is away until it gives it (a default, so a family written before this part stays a node).
    fn sealed_start(&self) -> &dyn SealedStartPart {
        &RootNode
    }
    /// The output-folder part.
    fn output_folder(&self) -> &dyn OutputFolderPart;
}

/// The root: every part is away until a family gives it.
#[derive(Clone, Copy, Debug, Default)]
pub struct RootNode;

impl Sealed for RootNode {}
impl PeerPart for RootNode {}
impl TrustedPathPart for RootNode {}
impl TrustedProgramPart for RootNode {}
impl ProcessImagePart for RootNode {}
impl KeyFilePart for RootNode {}
impl PrivateFolderPart for RootNode {}
impl FileHandlePart for RootNode {}
impl ModuleFolderPart for RootNode {}
impl PrivilegePart for RootNode {}
impl BootClockPart for RootNode {}
impl LinkPart for RootNode {}
impl PlacesPart for RootNode {}
impl ProcessesPart for RootNode {
    fn running(&self, _files: &crate::PackageFiles) -> crate::Running {
        crate::Running::Unknown
    }
}
impl PackageSystemPart for RootNode {}
impl ScreenPart for RootNode {}
impl SealedStartPart for RootNode {}
impl OutputFolderPart for RootNode {}

impl OsNode for RootNode {
    fn name(&self) -> &'static str {
        "os"
    }
    fn peer(&self) -> &dyn PeerPart {
        self
    }
    fn trusted_path(&self) -> &dyn TrustedPathPart {
        self
    }
    fn trusted_program(&self) -> &dyn TrustedProgramPart {
        self
    }
    fn process_image(&self) -> &dyn ProcessImagePart {
        self
    }
    fn key_file(&self) -> &dyn KeyFilePart {
        self
    }
    fn private_folder(&self) -> &dyn PrivateFolderPart {
        self
    }
    fn file_handle(&self) -> &dyn FileHandlePart {
        self
    }
    fn module_folder(&self) -> &dyn ModuleFolderPart {
        self
    }
    fn privilege(&self) -> &dyn PrivilegePart {
        self
    }
    fn boot_clock(&self) -> &dyn BootClockPart {
        self
    }
    fn link(&self) -> &dyn LinkPart {
        self
    }
    fn places(&self) -> &dyn PlacesPart {
        self
    }
    fn processes(&self) -> &dyn ProcessesPart {
        self
    }
    fn package_system(&self) -> &dyn PackageSystemPart {
        self
    }
    fn output_folder(&self) -> &dyn OutputFolderPart {
        self
    }
}

/// Makes a node that implements every part itself an `OsNode` (the accessors are the node itself). Used by the nodes below the root
/// that are not built from a parent: a part not overridden stays the default `Away`.
macro_rules! own_os_node {
    ($node:ty, $name:literal) => {
        impl Sealed for $node {}
        impl KeyFilePart for $node {}
        impl PrivateFolderPart for $node {}
        impl FileHandlePart for $node {}
        impl ModuleFolderPart for $node {}
        impl TrustedPathPart for $node {}
        impl TrustedProgramPart for $node {}
        impl ProcessImagePart for $node {}
        impl LinkPart for $node {}
        impl PlacesPart for $node {}
        impl ProcessesPart for $node {
            fn running(&self, _files: &$crate::PackageFiles) -> $crate::Running {
                $crate::Running::Unknown
            }
        }
        impl PackageSystemPart for $node {}
        impl OutputFolderPart for $node {}
        impl OsNode for $node {
            fn name(&self) -> &'static str {
                $name
            }
            fn peer(&self) -> &dyn PeerPart {
                self
            }
            fn trusted_path(&self) -> &dyn TrustedPathPart {
                self
            }
            fn trusted_program(&self) -> &dyn TrustedProgramPart {
                self
            }
            fn process_image(&self) -> &dyn ProcessImagePart {
                self
            }
            fn key_file(&self) -> &dyn KeyFilePart {
                self
            }
            fn private_folder(&self) -> &dyn PrivateFolderPart {
                self
            }
            fn file_handle(&self) -> &dyn FileHandlePart {
                self
            }
            fn module_folder(&self) -> &dyn ModuleFolderPart {
                self
            }
            fn privilege(&self) -> &dyn PrivilegePart {
                self
            }
            fn boot_clock(&self) -> &dyn BootClockPart {
                self
            }
            fn link(&self) -> &dyn LinkPart {
                self
            }
            fn places(&self) -> &dyn PlacesPart {
                self
            }
            fn processes(&self) -> &dyn ProcessesPart {
                self
            }
            fn package_system(&self) -> &dyn PackageSystemPart {
                self
            }
            fn output_folder(&self) -> &dyn OutputFolderPart {
                self
            }
        }
    };
}
pub(crate) use own_os_node;

//! The parts of an OS: what a family answers, each with the Away default.
//!
//! Pattern: Template + Null Object - one small trait per OS behaviour; every method has a default that answers `Away`, so a node
//! writes only its difference and a family without the part is refused by the caller, never given a weaker answer. The SECURITY parts
//! (`PeerPart`, `TrustedPathPart`, `TrustedProgramPart`, `ProcessImagePart`, `KeyFilePart`, `PrivateFolderPart`, `FileHandlePart`,
//! `PrivilegePart`, `BootClockPart`, and the `Duplex` stream) are SEALED: only the node types of this crate implement them. The
//! replaceable parts (`LinkPart`, `PlacesPart`, `ProcessesPart`, `PackageSystemPart`) are open. Secret random is not a part at all:
//! it is the function `random`, chosen inside this crate by target, never passed in.

mod files;
mod identity;
mod module_folder;
mod open;
mod output;
mod programs;

pub use files::{
    FileHandlePart, Install, Judged, KeyFilePart, PACKAGED_MODULES, PathFloor, PathTarget,
    PrivateFolder, PrivateFolderPart, SYSTEM_DATA, TrustedPathPart,
};
pub use identity::{BootClockPart, Duplex, ImageIdentity, Link, PeerPart, ProcessImagePart};
pub use module_folder::{ModuleFolder, ModuleFolderPart};
pub use open::{LinkKind, LinkPart, PackageSystemPart, PlacesPart, ProcessesPart};
pub use output::{OutputFolder, OutputFolderPart, OutputSink, PassedFile};
pub use programs::{
    ElevatedCommand, PLAN_ID_DOMAIN, PlanId, PrivilegePart, ToolIdentity, TrustedProgramPart,
    TrustedTool,
};

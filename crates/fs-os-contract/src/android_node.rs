//! The android node: its own node in the tree (beside `unix`, below the root). Android real code waits for its family repo, so every part is
//! the root's `Away(not-answered)` (the prompt says `no-elevation`): never the Linux answer.
//!
//! Pattern: Null Object - the node exists so an Android build gets "away, not built" and never another family's answer. Pure: no
//! operating-system call, so it compiles and is asked on every target.

use crate::node::{OsNode, own_os_node};
use crate::parts::{
    BootClockPart, FileHandlePart, KeyFilePart, LinkPart, ModuleFolderPart, OutputFolderPart,
    PackageSystemPart, PeerPart, PlacesPart, PrivateFolderPart, PrivilegePart, ProcessImagePart,
    ProcessesPart, TrustedPathPart, TrustedProgramPart,
};
use crate::sealed::Sealed;

/// The android family.
#[derive(Clone, Copy, Debug, Default)]
pub struct AndroidNode;

own_os_node!(AndroidNode, "android");
impl PeerPart for AndroidNode {}
impl PrivilegePart for AndroidNode {}
impl BootClockPart for AndroidNode {}

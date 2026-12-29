//! The harmony node: its own node in the tree (beside `unix`, below the root). A harmony build (`target_env = "ohos"`, a Linux kernel
//! underneath) is NOT a Linux system for this crate: no part answers like the Linux node, every part is the root's `Away(not-answered)`
//! (the prompt says `no-elevation`: harmony has none for us). A part that harmony gives later replaces the default here, with a row.
//!
//! Pattern: Null Object - the node exists so a harmony build gets "away, not built" and never another family's answer. Pure: no
//! operating-system call, so it compiles and is asked on every target.

use crate::node::OsNode;
use crate::node::own_os_node;
use crate::parts::{
    BootClockPart, FileHandlePart, KeyFilePart, LinkPart, ModuleFolderPart, OutputFolderPart,
    PackageSystemPart, PeerPart, PlacesPart, PrivateFolderPart, PrivilegePart, ProcessImagePart,
    ProcessesPart, TrustedPathPart, TrustedProgramPart,
};
use crate::sealed::Sealed;

/// The harmony family.
#[derive(Clone, Copy, Debug, Default)]
pub struct HarmonyNode;

own_os_node!(HarmonyNode, "harmony");
impl PeerPart for HarmonyNode {}
impl PrivilegePart for HarmonyNode {}
impl BootClockPart for HarmonyNode {}

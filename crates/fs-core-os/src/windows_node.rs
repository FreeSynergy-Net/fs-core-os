//! The windows node: its own node in the tree (beside `unix`, below the root). Its parts are not built yet, so every part is the root's
//! `Away(not-answered)`: never the Linux or Unix answer. A part that a Windows build gives later (the token user of a pipe client, the
//! elevation prompt, the boot clock) replaces the default here, with a row.
//!
//! Pattern: Null Object - the node exists so a row can ask the part ON windows and get "away, not built" instead of another family's answer.
//! Pure: no operating-system call, so it compiles and is asked on every target.

use std::ffi::OsString;

use crate::away::{Answer, AwayReason, away};
use crate::node::{OsNode, own_os_node};
use crate::parts::{
    BootClockPart, ElevatedCommand, FileHandlePart, KeyFilePart, LinkPart, ModuleFolderPart,
    OutputFolderPart, PackageSystemPart, PeerPart, PlacesPart, PrivateFolderPart, PrivilegePart,
    ProcessImagePart, ProcessesPart, TrustedPathPart, TrustedProgramPart,
};
use crate::sealed::Sealed;

/// The windows family.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsNode;

own_os_node!(WindowsNode, "windows");
impl PeerPart for WindowsNode {}
// the part's own default is the web's reason `no-elevation`; windows HAS a prompt that is not built, so it answers not-answered
impl PrivilegePart for WindowsNode {
    fn can_ask(&self) -> Answer<()> {
        away(AwayReason::NotAnswered)
    }
    fn argv_for(&self, _command: &ElevatedCommand) -> Answer<Vec<OsString>> {
        away(AwayReason::NotAnswered)
    }
}
impl BootClockPart for WindowsNode {}

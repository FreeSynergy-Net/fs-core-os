//! The web node: a browser or WASI-less host family. It has no local stream, no elevation prompt and no clock that counts suspend, and says so
//! with its own reasons (never the answer of another family).
//!
//! Pattern: Null Object with named reasons - a node below the root (the data tree puts `web` beside `unix`); every part not named here is the
//! root's `Away(not-answered)`. Pure: no operating-system call, so it compiles and is asked on every target.

use crate::peer_facts::PeerFacts;
use fs_core_time::{BootId, Ticks};

use crate::away::{Answer, AwayReason, away};
use crate::handle::{OsBorrowed, OsHandle};
use crate::node::{OsNode, own_os_node};
use crate::parts::{
    BootClockPart, FileHandlePart, KeyFilePart, LinkPart, ModuleFolderPart, OutputFolderPart,
    PackageSystemPart, PeerPart, PlacesPart, PrivateFolderPart, PrivilegePart, ProcessImagePart,
    ProcessesPart, TrustedPathPart, TrustedProgramPart,
};
use crate::sealed::Sealed;

/// The web family: a page or worker, no local peer, no elevation, no suspend count.
#[derive(Clone, Copy, Debug, Default)]
pub struct WebNode;

own_os_node!(WebNode, "web");

impl PeerPart for WebNode {
    fn peer_of(&self, _end: OsBorrowed<'_>) -> Answer<PeerFacts> {
        away(AwayReason::NoLocalPeer)
    }
    fn is_same_user(&self, _peer: &PeerFacts) -> Answer<bool> {
        away(AwayReason::NoLocalPeer)
    }
    fn peer_process(&self, _peer: &PeerFacts) -> Answer<OsHandle> {
        away(AwayReason::NoLocalPeer)
    }
}

// the elevation prompt: the part's own default is `Away(no-elevation)`, which is exactly the web's answer
impl PrivilegePart for WebNode {}

impl BootClockPart for WebNode {
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        away(AwayReason::NoSuspendCount)
    }
}

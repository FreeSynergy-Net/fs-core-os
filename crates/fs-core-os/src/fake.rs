//! The dev-only fakes of the sealed parts, for tests of the connector, the door and the hosts.
//!
//! Pattern: Test double behind a rustc cfg - the fakes exist only when the build is run with `--cfg fs_os_fake` (RUSTFLAGS of a
//! test run). It is NOT a cargo feature: no `Cargo.toml` of a dependent can switch it on, and cargo's feature unification cannot carry it
//! into a release build. A build with the cfg and without `debug_assertions` (a release build) does not compile. A fake can say
//! "another user", "gone", "no pid" and a scripted boot clock, so the rows of the connector and the door need no second route. Secret
//! random is NOT faked: there is none to fake.

#[cfg(not(debug_assertions))]
compile_error!(
    "fs_os_fake is a test cfg: a release build must never hold the fakes of the sealed parts"
);

use crate::peer_facts::{PeerFacts, ProcessStart, UserId};
use fs_core_time::{BootId, Ticks};

#[cfg(not(unix))]
use crate::away::away;
use crate::away::{Answer, AwayReason, Refusal, RefusedReason};
use crate::handle::OsBorrowed;
use crate::parts::{BootClockPart, Link, PeerPart};
use crate::sealed::Sealed;

/// A node whose peer and boot clock are scripted; every other part is away.
#[derive(Clone, Debug)]
pub struct FakeNode {
    peer: Answer<PeerFacts>,
    boot: Answer<(BootId, Ticks)>,
    me: UserId,
}

impl FakeNode {
    /// A node whose peer answers `peer` and whose boot clock answers `boot`.
    #[must_use]
    pub const fn new(peer: Answer<PeerFacts>, boot: Answer<(BootId, Ticks)>) -> Self {
        Self {
            peer,
            boot,
            me: UserId::from_unix_uid(0),
        }
    }

    /// The user this fake process runs as (the same-user rule compares the peer's user with it).
    #[must_use]
    pub fn with_me(mut self, me: UserId) -> Self {
        self.me = me;
        self
    }

    /// The peer is this user, this process, started at `started`.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_is(user: UserId, pid: u32, started: ProcessStart) -> Answer<PeerFacts> {
        Ok(PeerFacts { user, pid, started })
    }

    /// The peer is gone.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_gone() -> Answer<PeerFacts> {
        Err(Refusal::Refused(RefusedReason::Gone))
    }

    /// The peer cannot be looked at.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_unlookable() -> Answer<PeerFacts> {
        Err(Refusal::Refused(RefusedReason::Unlookable))
    }

    /// The family names no process id: no door seat.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_without_pid() -> Answer<PeerFacts> {
        Err(Refusal::Away(AwayReason::NoPeerPid))
    }
}

impl Sealed for FakeNode {}

impl PeerPart for FakeNode {
    fn peer_of(&self, _end: OsBorrowed<'_>) -> Answer<PeerFacts> {
        self.peer.clone()
    }

    fn is_same_user(&self, peer: &PeerFacts) -> Answer<bool> {
        Ok(peer.user == self.me)
    }
}

impl BootClockPart for FakeNode {
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        self.boot.clone()
    }
}

/// A connected local stream as a fake link: its own descriptor is the end the peer part reads.
#[cfg(unix)]
struct FakeLink(std::os::unix::net::UnixStream);

#[cfg(unix)]
impl std::io::Read for FakeLink {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        std::io::Read::read(&mut self.0, buffer)
    }
}

#[cfg(unix)]
impl std::io::Write for FakeLink {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        std::io::Write::write(&mut self.0, bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        std::io::Write::flush(&mut self.0)
    }
}

#[cfg(unix)]
impl Sealed for FakeLink {}

#[cfg(unix)]
impl crate::parts::Duplex for FakeLink {
    fn end(&self) -> OsBorrowed<'_> {
        std::os::fd::AsFd::as_fd(&self.0)
    }

    fn set_read_bound(&mut self, bound: Option<std::time::Duration>) -> std::io::Result<()> {
        self.0.set_read_timeout(bound)
    }

    fn set_write_bound(&mut self, bound: Option<std::time::Duration>) -> std::io::Result<()> {
        self.0.set_write_timeout(bound)
    }
}

/// Two connected links (unix): what the connector rows use instead of a socket they make themselves.
///
/// # Errors
/// `Away` where the family has no local stream; `Refused(Unlookable)` when the system cannot make the pair.
pub fn link_pair() -> Answer<(Link, Link)> {
    #[cfg(unix)]
    {
        let (one, two) = std::os::unix::net::UnixStream::pair()
            .map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
        Ok((
            Link::new(Box::new(FakeLink(one))),
            Link::new(Box::new(FakeLink(two))),
        ))
    }
    #[cfg(not(unix))]
    {
        away(AwayReason::NoLocalPeer)
    }
}

impl crate::node::OsNode for FakeNode {
    fn name(&self) -> &'static str {
        "fake"
    }
    fn peer(&self) -> &dyn PeerPart {
        self
    }
    fn trusted_path(&self) -> &dyn crate::parts::TrustedPathPart {
        &crate::node::RootNode
    }
    fn trusted_program(&self) -> &dyn crate::parts::TrustedProgramPart {
        &crate::node::RootNode
    }
    fn process_image(&self) -> &dyn crate::parts::ProcessImagePart {
        &crate::node::RootNode
    }
    fn key_file(&self) -> &dyn crate::parts::KeyFilePart {
        &crate::node::RootNode
    }
    fn private_folder(&self) -> &dyn crate::parts::PrivateFolderPart {
        &crate::node::RootNode
    }
    fn file_handle(&self) -> &dyn crate::parts::FileHandlePart {
        &crate::node::RootNode
    }
    fn module_folder(&self) -> &dyn crate::parts::ModuleFolderPart {
        &crate::node::RootNode
    }
    fn privilege(&self) -> &dyn crate::parts::PrivilegePart {
        &crate::node::RootNode
    }
    fn boot_clock(&self) -> &dyn BootClockPart {
        self
    }
    fn link(&self) -> &dyn crate::parts::LinkPart {
        &crate::node::RootNode
    }
    fn places(&self) -> &dyn crate::parts::PlacesPart {
        &crate::node::RootNode
    }
    fn processes(&self) -> &dyn crate::parts::ProcessesPart {
        &crate::node::RootNode
    }
    fn package_system(&self) -> &dyn crate::parts::PackageSystemPart {
        &crate::node::RootNode
    }
    fn output_folder(&self) -> &dyn crate::parts::OutputFolderPart {
        &crate::node::RootNode
    }
}

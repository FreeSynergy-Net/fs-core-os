//! The parts that say WHO is on the other end and WHEN: the stream, the peer, the process image and the boot clock.
//!
//! Pattern: Sealed Template - sealed traits with Away defaults. The peer is read from the stream's OWN handle (`Link::end`), never
//! from what a link reports about itself.

use std::io::{Read, Write};
use std::time::Duration;

use crate::peer_facts::PeerFacts;
use fs_core_time::{BootId, Ticks};

use crate::away::{Answer, AwayReason, away};
use crate::handle::OsBorrowed;
use crate::sealed::Sealed;

/// A connected local stream. Only a node makes one.
///
/// A crate outside `fs-core-os` cannot implement it:
/// ```compile_fail,E0277
/// struct Mine;
/// impl std::io::Read for Mine { fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) } }
/// impl std::io::Write for Mine {
///     fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { Ok(b.len()) }
///     fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
/// }
/// impl fs_core_os::Duplex for Mine { fn end(&self) -> fs_core_os::OsBorrowed<'_> { unimplemented!() } }
/// ```
pub trait Duplex: Read + Write + Send + Sealed {
    /// The stream's own handle: what the peer part reads.
    fn end(&self) -> OsBorrowed<'_>;

    /// Bounds how long one read may wait; `None` lifts the bound. The bound is per call, NOT a deadline for a whole message: a peer that
    /// trickles bytes keeps a `read_exact` alive, so a total deadline is the caller's. After a write has hit its bound the amount sent is
    /// unknown on every family: the caller drops the link. A bound is a property of the link: it can be changed between two calls
    /// without cloning the stream, and a silent peer ends a read at the bound with a timeout error. Every family implements it
    /// (no default): Unix = a socket timeout, Windows = its pipe way.
    ///
    /// # Errors
    /// The io error of the family when the bound cannot be set (a zero bound is refused).
    fn set_read_bound(&mut self, bound: Option<Duration>) -> std::io::Result<()>;

    /// Bounds how long one write may wait; `None` lifts the bound. Same rules as [`Duplex::set_read_bound`].
    ///
    /// # Errors
    /// The io error of the family when the bound cannot be set (a zero bound is refused).
    fn set_write_bound(&mut self, bound: Option<Duration>) -> std::io::Result<()>;
}

/// An accepted or connected local stream: what the connector carries. It reads and writes; its facts come only from `end`.
pub struct Link {
    stream: Box<dyn Duplex>,
}

impl Link {
    /// Wraps a stream a node made (hidden: only a node of the `fs-os-*` family makes a link, a rule checked by OS-4, not by the compiler).
    #[doc(hidden)]
    #[must_use]
    pub fn new(stream: Box<dyn Duplex>) -> Self {
        Self { stream }
    }

    /// The stream's own handle, for the peer part.
    #[must_use]
    pub fn end(&self) -> OsBorrowed<'_> {
        self.stream.end()
    }

    /// Bounds one read (see [`Duplex::set_read_bound`]); a silent peer ends the read at the bound.
    ///
    /// # Errors
    /// The io error of the family.
    pub fn set_read_bound(&mut self, bound: Option<Duration>) -> std::io::Result<()> {
        self.stream.set_read_bound(bound)
    }

    /// Bounds one write (see [`Duplex::set_write_bound`]).
    ///
    /// # Errors
    /// The io error of the family.
    pub fn set_write_bound(&mut self, bound: Option<Duration>) -> std::io::Result<()> {
        self.stream.set_write_bound(bound)
    }
}

impl Read for Link {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.stream.read(buffer)
    }
}

impl Write for Link {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.stream.write(buffer)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

/// Who is on the other end of a link: the user id, the process id and its start, read ONCE.
///
/// A node without a process id answers `Away(NoPeerPid)`: no door seat, never a user-only seat. A crate outside `fs-core-os`
/// cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::PeerPart for Mine {}
/// ```
pub trait PeerPart: Sealed + Send + Sync {
    /// The facts of the peer of this stream end.
    ///
    /// # Errors
    /// `Away` when the family has no local peer or no process id; `Refused` when the peer is gone or cannot be looked at.
    fn peer_of(&self, _end: OsBorrowed<'_>) -> Answer<PeerFacts> {
        away(AwayReason::NotAnswered)
    }

    /// True when the peer is the user this process runs as (the same-user rule).
    ///
    /// # Errors
    /// `Away` when the family has no user ids.
    fn is_same_user(&self, _peer: &PeerFacts) -> Answer<bool> {
        away(AwayReason::NotAnswered)
    }

    /// The handle of the process the facts name, PROVED to be that very process (the start time of the process id is read again after
    /// the handle was made and must equal the start of the facts; a handle whose process ended is refused). Ask `image_of` with it.
    ///
    /// # Errors
    /// `Away` when the family has no process handle; `Refused(Gone)` when the process ended or its id is another process now;
    /// `Refused(Unlookable)` when no handle could be made.
    fn peer_process(&self, _peer: &PeerFacts) -> Answer<crate::handle::OsHandle> {
        away(AwayReason::NotAnswered)
    }
}

/// The identity of the program image a process runs: the resolved path, device and inode of its executable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageIdentity {
    /// The resolved path of the program file.
    pub path: std::path::PathBuf,
    /// The device of the executable.
    pub device: u64,
    /// The inode of the executable.
    pub inode: u64,
}

/// What program a process runs, looked at through the process's own handle.
///
/// A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::ProcessImagePart for Mine {}
/// ```
pub trait ProcessImagePart: Sealed + Send + Sync {
    /// The image identity of the process this handle names.
    ///
    /// # Errors
    /// `Away` when the family cannot look; `Refused` when the process is gone or cannot be looked at.
    fn image_of(&self, _process: OsBorrowed<'_>) -> Answer<ImageIdentity> {
        away(AwayReason::NotAnswered)
    }
}

/// The boot id and the ticks since boot, counting suspend.
///
/// A family whose clock does not count suspend answers `Away(NoSuspendCount)` and the caller refuses: such a clock never feeds a
/// grace, a deadline or an epoch. A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::BootClockPart for Mine {}
/// ```
pub trait BootClockPart: Sealed + Send + Sync {
    /// The boot id and the ticks, from one consistent look.
    ///
    /// # Errors
    /// `Away` when the family has no clock that counts suspend; `Refused` when the two looks disagree.
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        away(AwayReason::NotAnswered)
    }
}

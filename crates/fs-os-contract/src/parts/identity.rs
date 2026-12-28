//! The parts that say WHO is on the other end and WHEN: the stream, the peer, the process image and the boot clock.
//!
//! Pattern: Sealed Template - sealed traits with Away defaults. The peer is read from the stream's OWN handle (`Link::end`), never
//! from what a link reports about itself.

use std::io::{Read, Write};

use crate::peer_facts::PeerFacts;
use fs_core_time::{BootId, Ticks};

use crate::away::{Answer, AwayReason, away};
use crate::handle::OsBorrowed;
use crate::sealed::Sealed;

/// A connected local stream. Only a node makes one.
///
/// A crate outside `fs-os-contract` cannot implement it:
/// ```compile_fail,E0277
/// struct Mine;
/// impl std::io::Read for Mine { fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) } }
/// impl std::io::Write for Mine {
///     fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { Ok(b.len()) }
///     fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
/// }
/// impl fs_os_contract::Duplex for Mine { fn end(&self) -> fs_os_contract::OsBorrowed<'_> { unimplemented!() } }
/// ```
pub trait Duplex: Read + Write + Send + Sealed {
    /// The stream's own handle: what the peer part reads.
    fn end(&self) -> OsBorrowed<'_>;
}

/// An accepted or connected local stream: what the connector carries. It reads and writes; its facts come only from `end`.
pub struct Link {
    stream: Box<dyn Duplex>,
}

impl Link {
    /// Wraps a stream a node made (crate-private: only nodes make a link).
    #[cfg_attr(
        not(unix),
        expect(
            dead_code,
            reason = "the unix node makes the first real link in the next head; the fake makes one now"
        )
    )]
    #[doc(hidden)]
    pub fn new(stream: Box<dyn Duplex>) -> Self {
        Self { stream }
    }

    /// The stream's own handle, for the peer part.
    #[must_use]
    pub fn end(&self) -> OsBorrowed<'_> {
        self.stream.end()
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
/// A node without a process id answers `Away(NoPeerPid)`: no door seat, never a user-only seat. A crate outside `fs-os-contract`
/// cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::PeerPart for Mine {}
/// ```
pub trait PeerPart: Sealed {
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
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::ProcessImagePart for Mine {}
/// ```
pub trait ProcessImagePart: Sealed {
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
/// grace, a deadline or an epoch. A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::BootClockPart for Mine {}
/// ```
pub trait BootClockPart: Sealed {
    /// The boot id and the ticks, from one consistent look.
    ///
    /// # Errors
    /// `Away` when the family has no clock that counts suspend; `Refused` when the two looks disagree.
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        away(AwayReason::NotAnswered)
    }
}

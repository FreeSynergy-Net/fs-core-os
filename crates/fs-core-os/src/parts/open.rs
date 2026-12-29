//! The replaceable parts: link, places, processes, package systems.
//!
//! Pattern: Template + Null Object - open traits with Away defaults. They carry no identity or trust fact, so a host or a test may
//! swap them; the surface of each grows when its first node answers.

use std::path::PathBuf;

use super::Link;
use crate::away::{Answer, AwayReason, away};

/// The kind of local link a family offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LinkKind {
    /// A stream in a private folder (Unix socket).
    LocalStream,
    /// A named pipe.
    NamedPipe,
    /// Inside one process (a web build).
    InProcess,
}

/// How programs on this machine talk to each other.
pub trait LinkPart: Send + Sync {
    /// The kind of link of this family.
    ///
    /// # Errors
    /// `Away` where the family has none (ios: local inter-program talk).
    fn kind(&self) -> Answer<LinkKind> {
        away(AwayReason::NotAnswered)
    }

    /// Starts listening below `place`: the family takes the lock that says who owns the name BEFORE it looks at an old socket, removes
    /// an old socket only when nobody answers on it, binds, sets the mode to the owner alone before the first connection can come,
    /// and refuses a folder that is not the one that was opened. The default is `Away`.
    ///
    /// # Errors
    /// `Away` where the family has none; `Refused(Busy)` when a live listener owns the name; `Refused(WrongKind)` when something that is
    /// not a socket is at the name; `Refused(TooLarge)` when the address is too long for the system.
    fn listen(&self, _place: &super::ListenPlace<'_>) -> Answer<super::Listener> {
        away(AwayReason::NotAnswered)
    }

    /// Connects to the listener below `place` (the other side of [`listen`](Self::listen)): the family opens the same place, connects, and
    /// checks WHO owns the other end before the first byte is sent or read: Unix by the peer credentials of the connected socket (the owner
    /// must be this user), Windows by the security identifier in the server's token. A listener of another owner is refused and the
    /// connection is dropped without a byte. The default is `Away`.
    ///
    /// # Errors
    /// `Away` where the family has none; `Refused(Gone)` when nobody listens at the name; `Refused(NotTrusted)` when the other end is not
    /// owned by this user; `Refused(WrongKind)` when something that is not a socket is at the name.
    fn connect(&self, _place: &super::ListenPlace<'_>) -> Answer<Link> {
        away(AwayReason::NotAnswered)
    }
}

/// The folders of a person.
pub trait PlacesPart: Send + Sync {
    /// The data folder of this person. A security folder is never taken from an environment variable without the private-folder check.
    ///
    /// # Errors
    /// `Away` where the family has no such place.
    fn data_folder(&self) -> Answer<PathBuf> {
        away(AwayReason::NotAnswered)
    }
}

/// Whether a program of a package runs now.
///
/// Fail closed: `Unknown` is NOT `No`. A caller that decides on it (a remove or an update of a package) treats `Unknown` like `Yes`: it
/// asks or refuses and says why. A family without a way answers `Unknown` on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Running {
    /// A process of the person runs one of the files.
    Yes,
    /// Every process the family may look at was looked at and none runs one of the files.
    No,
    /// Not found out: a process could not be looked at (and no other said `Yes`), the processes cannot be listed, the file list is empty,
    /// or the family has no way.
    Unknown,
}

/// Starting and listing the module services of a person.
pub trait ProcessesPart: Send + Sync {
    /// Whether a process of the host's OWN OS user runs one of `files` (compared by device and inode where the family can, never by
    /// a command line or an environment). The family looks at a compiled ceiling of entries; an unreadable entry is skipped; when nothing
    /// matched and any entry was skipped or the ceiling was reached the answer is [`Running::Unknown`], never `No`. An empty list is
    /// `Unknown`. NO default body: every family writes its answer (a family without a way writes `Unknown`).
    fn running(&self, files: &crate::PackageFiles) -> Running;

    /// True when the family can start a service as this person.
    ///
    /// # Errors
    /// `Away` where it cannot (web, ios).
    fn can_start(&self) -> Answer<bool> {
        away(AwayReason::NotAnswered)
    }
}

/// The package systems of a family (`rpm`, `deb`, `pacman`, `msi`, `pkg`, own files).
pub trait PackageSystemPart: Send + Sync {
    /// The names of the package systems; empty is never returned: a family without one is `Away`.
    ///
    /// # Errors
    /// `Away` where the family or the distro has none (`UnknownDistro`).
    fn systems(&self) -> Answer<&'static [&'static str]> {
        away(AwayReason::NotAnswered)
    }
}

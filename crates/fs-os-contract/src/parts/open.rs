//! The replaceable parts: link, places, processes, package systems.
//!
//! Pattern: Template + Null Object - open traits with Away defaults. They carry no identity or trust fact, so a host or a test may
//! swap them; the surface of each grows when its first node answers.

use std::path::PathBuf;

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
pub trait LinkPart {
    /// The kind of link of this family.
    ///
    /// # Errors
    /// `Away` where the family has none (ios: local inter-program talk).
    fn kind(&self) -> Answer<LinkKind> {
        away(AwayReason::NotAnswered)
    }
}

/// The folders of a person.
pub trait PlacesPart {
    /// The data folder of this person. A security folder is never taken from an environment variable without the private-folder check.
    ///
    /// # Errors
    /// `Away` where the family has no such place.
    fn data_folder(&self) -> Answer<PathBuf> {
        away(AwayReason::NotAnswered)
    }
}

/// Starting and listing the module services of a person.
pub trait ProcessesPart {
    /// True when the family can start a service as this person.
    ///
    /// # Errors
    /// `Away` where it cannot (web, ios).
    fn can_start(&self) -> Answer<bool> {
        away(AwayReason::NotAnswered)
    }
}

/// The package systems of a family (`rpm`, `deb`, `pacman`, `msi`, `pkg`, own files).
pub trait PackageSystemPart {
    /// The names of the package systems; empty is never returned: a family without one is `Away`.
    ///
    /// # Errors
    /// `Away` where the family or the distro has none (`UnknownDistro`).
    fn systems(&self) -> Answer<&'static [&'static str]> {
        away(AwayReason::NotAnswered)
    }
}

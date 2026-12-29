//! The answer of a part: a value, or a refusal that names why.
//!
//! Pattern: Null Object with a reason - a part a family does not have answers `Away(reason)`, never a weaker substitute. `Away` is
//! an `Err`, so a caller meets it with `?` and cannot skip the check: on a security part Away IS a refusal by the caller. A part that
//! looked and found something wrong answers `Refused(reason)`. Every reason has a stable code for logs and rows.

/// Why a part is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AwayReason {
    /// The root node: no family has answered this part yet.
    NotAnswered,
    /// The family has no local peer (a web build).
    NoLocalPeer,
    /// The family cannot name the process id of a peer: no door seat.
    NoPeerPid,
    /// The family cannot ask the person for administrator rights.
    NoElevation,
    /// The clock of the family does not count suspend: it never feeds a grace, deadline or epoch.
    NoSuspendCount,
    /// The distro is unknown or its `os-release` is unreadable: no trusted program, no package system.
    UnknownDistro,
    /// The part belongs to another family.
    NotInThisFamily,
    /// The family has no secret random source.
    NoRandomSource,
    /// The family has no way to grab a window or a screen.
    NoScreen,
    /// The family has no way to start a program sealed.
    NoSealedStart,
}

impl AwayReason {
    /// The stable code of the reason.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotAnswered => "not-answered",
            Self::NoLocalPeer => "no-local-peer",
            Self::NoPeerPid => "no-peer-pid",
            Self::NoElevation => "no-elevation",
            Self::NoSuspendCount => "no-suspend-count",
            Self::UnknownDistro => "unknown-distro",
            Self::NotInThisFamily => "not-in-this-family",
            Self::NoRandomSource => "no-random-source",
            Self::NoScreen => "no-screen",
            Self::NoSealedStart => "no-sealed-start",
        }
    }
}

/// Why a part that is there refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RefusedReason {
    /// The folder or file is not private to this person.
    NotPrivate,
    /// The owner is not the one the rule names.
    NotOwner,
    /// Others can write the thing or a way to it.
    WritableByOthers,
    /// A symbolic link was met where none is allowed.
    SymbolicLink,
    /// The thing is not a regular file (or not a folder where one is needed).
    WrongKind,
    /// The file has more than one link.
    TooManyLinks,
    /// The thing is gone (a process, a file).
    Gone,
    /// The thing cannot be looked at.
    Unlookable,
    /// The thing is larger than the bound of the part (a key file).
    TooLarge,
    /// The thing is not on the trusted list.
    NotTrusted,
    /// The file is already there: a key is created, never overwritten.
    AlreadyThere,
    /// The consent proof is older than its bound or from another boot.
    Expired,
    /// The consent proof was made for another take.
    WrongTake,
    /// The window is minimized: it has no pixels.
    Minimized,
    /// Another window lies over it and the way cannot read its own buffer.
    Covered,
    /// Own-window consent names a window of another process.
    NotOurWindow,
    /// The consent kind does not fit the target (own-window consent on a whole screen).
    WrongTarget,
    /// The family cannot give every piece of confinement the start needs.
    NeedsNotMet,
    /// The executable of the recipe is not among the files the system's own record lists for the package.
    NotInPackage,
    /// The recipe or the order is not what the contract accepts.
    BadRecipe,
    /// The program already runs sealed: a second live run is refused, never replaced.
    Busy,
    /// The output folder already holds something (nothing is removed).
    NotEmpty,
    /// A relative path is not plain names (absolute, `.`, `..`, empty, a NUL, too long).
    NotAName,
    /// The relative path is deeper than the part allows.
    TooDeep,
    /// The folder or a file cannot be made.
    Unwritable,
}

impl RefusedReason {
    /// The stable code of the reason.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotPrivate => "not-private",
            Self::NotOwner => "not-owner",
            Self::WritableByOthers => "writable-by-others",
            Self::SymbolicLink => "symbolic-link",
            Self::WrongKind => "wrong-kind",
            Self::TooManyLinks => "too-many-links",
            Self::Gone => "gone",
            Self::Unlookable => "unlookable",
            Self::TooLarge => "too-large",
            Self::NotTrusted => "not-trusted",
            Self::AlreadyThere => "already-there",
            Self::Expired => "expired",
            Self::WrongTake => "wrong-take",
            Self::Minimized => "minimized",
            Self::Covered => "covered",
            Self::NotOurWindow => "not-our-window",
            Self::WrongTarget => "wrong-target",
            Self::NeedsNotMet => "needs-not-met",
            Self::NotInPackage => "not-in-package",
            Self::BadRecipe => "bad-recipe",
            Self::Busy => "busy",
            Self::NotEmpty => "not-empty",
            Self::NotAName => "not-a-name",
            Self::TooDeep => "too-deep",
            Self::Unwritable => "unwritable",
        }
    }
}

/// Why there is no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// The part is not there on this family.
    Away(AwayReason),
    /// The part looked and refused.
    Refused(RefusedReason),
}

impl Refusal {
    /// The stable code of the reason.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Away(reason) => reason.code(),
            Self::Refused(reason) => reason.code(),
        }
    }

    /// True when the part is not there (as opposed to having refused).
    #[must_use]
    pub const fn is_away(self) -> bool {
        matches!(self, Self::Away(_))
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Away(_) => write!(formatter, "away: {}", self.code()),
            Self::Refused(_) => write!(formatter, "refused: {}", self.code()),
        }
    }
}

impl std::error::Error for Refusal {}

/// The answer of a part.
pub type Answer<T> = Result<T, Refusal>;

/// The answer of a node that has no such part.
///
/// # Errors
/// Always: it is the `Away` refusal with the given reason.
pub const fn away<T>(reason: AwayReason) -> Answer<T> {
    Err(Refusal::Away(reason))
}

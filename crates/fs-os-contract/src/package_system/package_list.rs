//! What a system has installed, as the system itself lists it (the word `package.list`).
//!
//! Pattern: Value Object (`InstalledPackage`, `InstalledList`, built by constructors that check) + Strategy (the `reach` of the
//! system). The record holds OS facts only (M1): name, version, origin, groups. Whether a package is OURS and which actions are offered
//! is decided by `fs-module-packages` from the verified origin, never here. Every text of the OS is untrusted (L4): it is bounded and a
//! control or bidi character refuses the value, it is never cut or cleaned into another name.

use super::{Origin, OsRefusal, PackageName, Presence, SystemVersion};

/// The most records one list may hold (M4). A longer list is refused loudly, never cut.
pub const MAX_LISTED: usize = 50_000;

/// The most groups one record may name, and the longest group key in bytes.
pub const MAX_GROUPS: usize = 64;
/// See [`MAX_GROUPS`].
pub const GROUP_KEY_MAX: usize = 128;

/// Which grouping a [`PackageGroup`] belongs to; the key means something only inside its scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GroupScheme {
    /// A package group of the package manager (a dnf group).
    PackageManager,
    /// A freedesktop menu category (`Categories=` of a desktop entry).
    Freedesktop,
}

/// Pattern: Value Object - one group a package is in. A key the system wrote that [`PackageGroup::new`] refuses is dropped BY THE
/// BACKEND, one group at a time and never silently: the record stays, the dropped count is the backend's to report; a record whose
/// NAME or origin cannot be read is refused as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageGroup {
    scheme: GroupScheme,
    key: String,
}

impl PackageGroup {
    /// The group `key` of `scheme`; `None` when the key is empty, longer than [`GROUP_KEY_MAX`] bytes or holds a control, bidi or
    /// line-separator character.
    #[must_use]
    pub fn new(scheme: GroupScheme, key: &str) -> Option<Self> {
        let plain = (1..=GROUP_KEY_MAX).contains(&key.len())
            && !key.chars().any(|c| c.is_control() || is_bidi(c));
        plain.then(|| Self {
            scheme,
            key: key.to_owned(),
        })
    }

    /// The scheme.
    #[must_use]
    pub fn scheme(&self) -> GroupScheme {
        self.scheme
    }

    /// The key, as the system wrote it.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }
}

fn is_bidi(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{2028}' | '\u{2029}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Pattern: Value Object - one installed package as the OS facts say it (M1: no `ours`, no actions).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledPackage {
    name: PackageName,
    version: Option<SystemVersion>,
    origin: Origin,
    groups: Vec<PackageGroup>,
}

impl InstalledPackage {
    /// The record. `version` text that [`Presence::present`] refuses is no version (`None`); more than [`MAX_GROUPS`] groups are
    /// refused.
    ///
    /// # Errors
    /// `CannotProve`: too many groups.
    pub fn new(
        name: PackageName,
        version: &str,
        origin: Origin,
        groups: Vec<PackageGroup>,
    ) -> Result<Self, OsRefusal> {
        if groups.len() > MAX_GROUPS {
            return Err(OsRefusal::cannot_prove("a package names too many groups"));
        }
        let version = match Presence::present(version) {
            Presence::Present(version) => Some(version),
            _ => None,
        };
        Ok(Self {
            name,
            version,
            origin,
            groups,
        })
    }

    /// The package name.
    #[must_use]
    pub fn name(&self) -> &PackageName {
        &self.name
    }

    /// The version the system names; `None`: it cannot be named.
    #[must_use]
    pub fn version(&self) -> Option<&SystemVersion> {
        self.version.as_ref()
    }

    /// Where it came from, as the system's own database records it.
    #[must_use]
    pub fn origin(&self) -> &Origin {
        &self.origin
    }

    /// The groups.
    #[must_use]
    pub fn groups(&self) -> &[PackageGroup] {
        &self.groups
    }
}

/// Pattern: Value Object - the bounded list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InstalledList(Vec<InstalledPackage>);

impl InstalledList {
    /// The list of `records`.
    ///
    /// # Errors
    /// `CannotProve`: more than [`MAX_LISTED`] records (M4: refused loudly, never cut).
    pub fn new(records: Vec<InstalledPackage>) -> Result<Self, OsRefusal> {
        if records.len() > MAX_LISTED {
            return Err(OsRefusal::cannot_prove(
                "the list of installed packages is longer than the bound",
            ));
        }
        Ok(Self(records))
    }

    /// The records.
    #[must_use]
    pub fn records(&self) -> &[InstalledPackage] {
        &self.0
    }
}

/// How much of the installed packages this system lets a program see. Asked WITHOUT listing (like `together()`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reach {
    /// The system lists every installed package.
    All,
    /// The system shows only what a program may see of its own; `reason` is a closed word (L7).
    OursOnly(OursOnlyReason),
    /// No listing at all (the fail-closed default of a system that has not said, M2).
    #[default]
    Away,
}

/// Why a system shows only some packages; a closed set of words, never text of the OS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OursOnlyReason {
    /// The system hides packages of other makers from a program (package visibility rules).
    OsHidesOthers,
}

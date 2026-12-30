//! Whose private folder it must be: this node's user, or the one OS account of a module's service.
//!
//! Pattern: Value Object - an account is made by a family from what its OS calls an account (a unix user id, a Windows SID) and is checked when
//! it is made: the all-powerful accounts (root, the SYSTEM family) can never be the owner of a module's folder. Nobody outside the family reads
//! the account as anything but an opaque value.

use crate::away::RefusedReason;

/// An OS account as a family names it. Made only through the checked constructors.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OsAccount(Kind);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Kind {
    Unix(u32),
    Windows(String),
}

/// The accounts a module's folder may never belong to: SYSTEM, LOCAL SERVICE, NETWORK SERVICE and the built-in Administrators group.
const WINDOWS_POWERFUL: [&str; 4] = ["S-1-5-18", "S-1-5-19", "S-1-5-20", "S-1-5-32-544"];

impl OsAccount {
    /// A unix account by user id.
    ///
    /// # Errors
    /// `WrongKind` for user id 0 (root).
    pub const fn unix(uid: u32) -> Result<Self, RefusedReason> {
        if uid == 0 {
            return Err(RefusedReason::WrongKind);
        }
        Ok(Self(Kind::Unix(uid)))
    }

    /// A Windows account by SID text (`S-1-5-21-...`).
    ///
    /// # Errors
    /// `WrongKind` for text that is not a SID (`S-`, a revision, then dash-separated decimal numbers, at most 15 parts, 96 characters) and
    /// for the powerful accounts (SYSTEM, LOCAL SERVICE, NETWORK SERVICE, Administrators).
    pub fn windows_sid(sid: &str) -> Result<Self, RefusedReason> {
        let parts: Vec<&str> = sid.split('-').collect();
        let numbers_ok = parts.len() >= 3
            && parts.len() <= 17
            && parts[0] == "S"
            && parts[1..]
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
        if !numbers_ok || sid.len() > 96 || WINDOWS_POWERFUL.contains(&sid) {
            return Err(RefusedReason::WrongKind);
        }
        Ok(Self(Kind::Windows(sid.to_owned())))
    }

    /// The unix user id, when this is a unix account.
    #[must_use]
    pub const fn unix_uid(&self) -> Option<u32> {
        match self.0 {
            Kind::Unix(uid) => Some(uid),
            Kind::Windows(_) => None,
        }
    }

    /// The SID text, when this is a Windows account.
    #[must_use]
    pub fn windows_sid_text(&self) -> Option<&str> {
        match &self.0 {
            Kind::Windows(sid) => Some(sid),
            Kind::Unix(_) => None,
        }
    }
}

/// Whose a private folder must be.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FolderOwner {
    /// The user the node runs as.
    ThisUser,
    /// The one OS account of a module's own service (one OS account per service); other families map their own account.
    Account(OsAccount),
}

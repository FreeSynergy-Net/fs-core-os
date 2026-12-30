//! Whose private folder it must be: this node's user, or the one OS account of a module's service.
//!
//! Pattern: Value Object - an account is made by a family from what its OS calls an account (a unix user id, a Windows SID) and is checked when
//! it is made: only the shape of an ordinary account is allowed, so root and the built-in Windows accounts can never be the owner of a module's folder. Nobody outside the family reads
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

/// The lowest relative id of an ordinary person or service account of a Windows machine or domain (everything below is built in).
const FIRST_ORDINARY_RID: u32 = 1000;

/// The unix id that means "no user" in some calls (`-1`); never an account.
const UNIX_NO_USER: u32 = u32::MAX;

/// The unix user `nobody`, shared by many services: never the owner of one module's folder.
const UNIX_NOBODY: u32 = 65534;

/// A decimal number as the OS writes it: digits only, no leading zero (`0` itself is allowed), fitting 32 bits.
fn plain_u32(text: &str) -> Option<u32> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if digits && !leading_zero {
        text.parse().ok()
    } else {
        None
    }
}

impl OsAccount {
    /// A unix account by user id.
    ///
    /// # Errors
    /// `WrongKind` for user id 0 (root), 65534 (`nobody`, shared by many services) and `u32::MAX` (the "no user" value).
    pub const fn unix(uid: u32) -> Result<Self, RefusedReason> {
        if uid == 0 || uid == UNIX_NO_USER || uid == UNIX_NOBODY {
            return Err(RefusedReason::WrongKind);
        }
        Ok(Self(Kind::Unix(uid)))
    }

    /// A Windows account by SID text. ONLY the shape of an ordinary account is allowed: `S-1-5-21-<a>-<b>-<c>-<rid>` (a machine or domain
    /// authority, three numbers, then a relative id of 1000 or more), every number written plainly (no leading zero, at most 32 bits). Every
    /// built-in or service SID (SYSTEM, the services, `S-1-5-32-*` groups, `S-1-5-80-*`, Everyone, Authenticated Users, ...) has another shape and is
    /// refused by being outside this one, never by a list of names.
    ///
    /// # Errors
    /// `WrongKind` for any other text.
    pub fn windows_sid(sid: &str) -> Result<Self, RefusedReason> {
        let parts: Vec<&str> = sid.split('-').collect();
        let shaped = parts.len() == 8
            && parts[..4] == ["S", "1", "5", "21"]
            && parts[4..7].iter().all(|part| plain_u32(part).is_some())
            && plain_u32(parts[7]).is_some_and(|rid| rid >= FIRST_ORDINARY_RID);
        if !shaped {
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

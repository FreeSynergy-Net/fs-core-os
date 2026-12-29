//! The small typed values of a plan: the package system, the nonce and the staged file name.
//!
//! Pattern: Value Object (parse once at the edge, then only the typed value travels).

use std::fmt::Write as _;

/// The longest staged file name, in bytes.
pub const STAGED_NAME_MAX: usize = 128;

/// The package system a step is for. A closed set: the first tag knows `rpm` only (`deb` verifies no signature at root; it comes later
/// with its own rows).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PlanSystem {
    /// `rpm` with `dnf5`.
    Rpm,
}

impl PlanSystem {
    /// The word in the file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Rpm => "rpm",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        match text {
            "rpm" => Some(Self::Rpm),
            _ => None,
        }
    }
}

/// 128 random bits that make a plan unique: the helper writes a used nonce into its root-owned ledger BEFORE it runs anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlanNonce([u8; 16]);

impl PlanNonce {
    /// The nonce of these bytes (the plan writer takes them from the system's random source).
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// The bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 16] {
        &self.0
    }

    /// Exactly 32 lower-case hex characters; anything else is `None`.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        if text.len() != 32 {
            return None;
        }
        let mut out = [0_u8; 16];
        for (slot, pair) in out.iter_mut().zip(text.as_bytes().chunks(2)) {
            let nibble = |b: u8| match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                _ => None,
            };
            *slot = nibble(pair[0])? << 4 | nibble(pair[1])?;
        }
        Some(Self(out))
    }

    /// The 32 lower-case hex characters.
    #[must_use]
    pub fn to_hex(&self) -> String {
        self.0
            .iter()
            .fold(String::with_capacity(32), |mut text, byte| {
                let _ = write!(text, "{byte:02x}");
                text
            })
    }
}

/// The name of a file inside the private staging folder: a plain NAME, never a path. `A-Za-z0-9 . _ + -`, 1 to [`STAGED_NAME_MAX`] bytes,
/// not starting with `.` or `-`, no `..`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StagedName(String);

impl StagedName {
    /// Parses once at the edge.
    ///
    /// # Errors
    /// `None` for an empty, too long or otherwise not plain name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-');
        let ok = !text.is_empty()
            && text.len() <= STAGED_NAME_MAX
            && !text.starts_with(['.', '-'])
            && !text.contains("..")
            && text.bytes().all(plain);
        ok.then(|| Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

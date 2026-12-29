//! `PeerFacts`: what the kernel measured on a local link.
//!
//! Pattern: Value Object - the peer facts are what the kernel measured on that link. This crate only holds them; a family measures
//! and the connector compares. The user and the process start are OPAQUE values: a Unix user is a number, a Windows user is a security
//! identifier of several words, and a start time is a counter of the family's own kind. Core logic only compares them for equality; it
//! cannot read the number or the bytes.

use std::fmt::Write as _;

/// The user of a peer or of this process: a Unix user id or a Windows security identifier. Two users of different kinds are never equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UserId(Kind);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Kind {
    // made only by the constructors of its own family (and the fakes): the other family never sees the variant made
    #[cfg_attr(not(any(unix, fs_os_fake)), allow(dead_code))]
    Unix(u32),
    #[cfg_attr(not(any(windows, fs_os_fake)), allow(dead_code))]
    Sid(Vec<u8>),
}

/// The longest security identifier, in bytes (`SECURITY_MAX_SID_SIZE`), and in hex digits.
#[cfg(any(windows, fs_os_fake))]
const SID_MAX: usize = 68;
const SID_LEN_HEX_MAX: usize = 68 * 2;

impl UserId {
    /// The user of a Unix user id. Only the Unix family crates (and the fakes) make one.
    #[cfg(any(unix, fs_os_fake))]
    #[must_use]
    pub const fn from_unix_uid(uid: u32) -> Self {
        Self(Kind::Unix(uid))
    }

    /// The user of a Windows security identifier (its raw bytes, 8 to 68). Only the Windows family crate (and the fakes) makes one.
    ///
    /// # Errors
    /// `None` for fewer than 8 or more than 68 bytes: no identifier is that long or short.
    #[cfg(any(windows, fs_os_fake))]
    #[must_use]
    pub fn from_sid(sid: &[u8]) -> Option<Self> {
        (8..=SID_MAX)
            .contains(&sid.len())
            .then(|| Self(Kind::Sid(sid.to_vec())))
    }

    /// The user a [`to_text`](Self::to_text) names, for a signed record that carries the user as text (the canonical stamp). The text must be
    /// exactly what `to_text` writes: `unix:<decimal id>` or `sid:<lower-case hex>` of 8 to 68 bytes; anything else is `None`.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        if let Some(number) = text.strip_prefix("unix:") {
            let uid: u32 = number.parse().ok()?;
            return (uid.to_string() == number).then_some(Self(Kind::Unix(uid)));
        }
        let hex = text.strip_prefix("sid:")?;
        if hex.len() % 2 != 0 || !(16..=SID_LEN_HEX_MAX).contains(&hex.len()) {
            return None;
        }
        let nibble = |b: u8| match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            _ => None,
        };
        let bytes = hex
            .as_bytes()
            .chunks(2)
            .map(|pair| Some(nibble(pair[0])? << 4 | nibble(pair[1])?))
            .collect::<Option<Vec<u8>>>()?;
        Some(Self(Kind::Sid(bytes)))
    }

    /// A text for a log or a signed record: `unix:<id>` or `sid:<hex>`; [`from_text`](Self::from_text) reads it back.
    #[must_use]
    pub fn to_text(&self) -> String {
        match &self.0 {
            Kind::Unix(uid) => format!("unix:{uid}"),
            Kind::Sid(bytes) => bytes.iter().fold(String::from("sid:"), |mut text, byte| {
                let _ = write!(text, "{byte:02x}");
                text
            }),
        }
    }
}

/// When a process started, as the family counts it (Linux: the start time of `/proc/<pid>/stat` in clock ticks; Windows: the creation time of
/// the process). Opaque: equality only, no arithmetic, no order, and never comparable with another family's value. It exists for one proof:
/// that a process id still names the process it named before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProcessStart(u64);

impl ProcessStart {
    /// The start of these raw family counts. Only a family crate (and the fakes) calls it.
    #[must_use]
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The 8 bytes of this count, for a signed record (the canonical stamp) and nothing else: core logic compares starts, it never reads them.
    #[must_use]
    pub const fn to_be_bytes(self) -> [u8; 8] {
        self.0.to_be_bytes()
    }

    /// The start of the 8 bytes [`to_be_bytes`](Self::to_be_bytes) wrote.
    #[must_use]
    pub const fn from_be_bytes(bytes: [u8; 8]) -> Self {
        Self(u64::from_be_bytes(bytes))
    }
}

/// What the kernel measured on a link: the user, the process id and the start of that process, so that a reused process id does not match.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PeerFacts {
    /// The user of the peer.
    pub user: UserId,
    /// The process id of the peer.
    pub pid: u32,
    /// When that process started (family count, equality only).
    pub started: ProcessStart,
}

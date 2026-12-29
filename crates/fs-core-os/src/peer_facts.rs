//! `PeerFacts`: what the kernel measured on a local socket.
//!
//! Pattern: Value Object - the peer facts are what the kernel measured on that socket. This crate only holds them; a family measures
//! and the connector compares.

use fs_core_time::Ticks;

/// What the kernel measured on a socket: the user id, the process id and the start time of that process (boot ticks), so
/// that a reused process id does not match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PeerFacts {
    /// The user id of the peer.
    pub uid: u32,
    /// The process id of the peer.
    pub pid: u32,
    /// When that process started, in boot ticks.
    pub started: Ticks,
}

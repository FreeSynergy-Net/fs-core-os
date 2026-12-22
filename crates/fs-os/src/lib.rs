//! Pattern: Null Object (the root of the family tree) - the operating system as the program cannot know it: every part is away, nothing is
//! installed or elevated, and no host is fit. Every real family (`fs-os-unix`, `fs-os-windows`, ...) EXTENDS this one and overrides only
//! what differs; a host no family fits is therefore handled by the root, loudly, never by a guess (fail closed).
//!
//! The contract is `fs-kernel-os` (`OsFamily` and its parts, the kit). This crate holds no OS code: no `cfg`, no system crate.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod root;

pub use root::OsRoot;

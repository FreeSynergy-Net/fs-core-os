//! The seal of the security parts.
//!
//! Pattern: Sealed trait across the `fs-os-*` family - `Sealed` is the supertrait of every security part, so a caller cannot hand the door an
//! invented peer, path, program, key, clock or elevation. Rust cannot seal across two crates: the trait is `pub` and hidden, and the rule
//! that only the crates of the `fs-os-*` family implement it is a CHECK of the tool (an `impl` of this trait outside the family is red in
//! `check.yml`; the sealed-start ruling). The seal guards against mistakes; the wall against hostile code is one OS user per process.

/// Implemented by the node types of the `fs-os-*` family only (a tool check, not the compiler, keeps it so).
#[doc(hidden)]
pub trait Sealed {}

//! A stage entry for exactly the bytes of a test.
//!
//! Pattern: Test Double - a `Staged` (measured bytes with their digest) made without a real signature: the digest is the SHA-256 of
//! exactly these bytes, so the rows that compare it with the file a run was handed see the truth.

use sha2::{Digest as _, Sha256};

use crate::{Fingerprint, Staged};

/// A stage entry for exactly these bytes, vouched for by the test fingerprint of 40 zeros.
///
/// # Panics
/// Never for real bytes: the digest is the one of these very bytes.
#[must_use]
pub fn staged(bytes: &[u8]) -> Staged {
    let digest: [u8; 32] = Sha256::digest(bytes).into();
    Staged::new(
        bytes.to_vec(),
        &digest,
        Fingerprint::parse(&"0".repeat(40)).expect("a fingerprint"),
    )
    .expect("the digest of these very bytes")
}

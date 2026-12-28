//! The measured bytes of a package file an `Order` carries, and their withdrawal (the cancel).
//!
//! Pattern: Value Object with a checked constructor - the bytes that were read ONCE and the SHA-256 digest of exactly those bytes (a pair
//! that does not match is refused when it is made); a withdrawn flag the caller sets
//! to cancel a run that has not started. This crate does not verify anything: a `Staged` is made by the one who measured and verified the
//! bytes (the verify side of the signing crate), so no digest here comes from a second read.

use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest as _, Sha256};

use super::{Fingerprint, OsRefusal};

/// The measured bytes of a staged file with their digest, and the cancel flag.
#[derive(Debug)]
pub struct Staged {
    bytes: Vec<u8>,
    digest: [u8; 32],
    signer: Fingerprint,
    withdrawn: AtomicBool,
}

impl Staged {
    /// The bytes with the digest a verifying side (the door, which checked the package signature when it staged the file) named for them,
    /// and the fingerprint of the key that vouched. The signer is the verifying side's claim, like the digest: this type does not check a
    /// signature (the package tool does, as root, against its pinned keys).
    ///
    /// The SHA-256 of `bytes` is computed HERE and compared with `expected`; a pair that does not match is never a `Staged`, so the
    /// digest an [`Order`](super::Order) carries into a root run is always the digest of exactly those bytes.
    ///
    /// # Errors
    /// `Forbidden`: the bytes are not the bytes `expected` names.
    pub fn new(
        bytes: Vec<u8>,
        expected: &[u8; 32],
        signer: Fingerprint,
    ) -> Result<Self, OsRefusal> {
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        if digest != *expected {
            return Err(OsRefusal::forbidden(
                "the staged bytes are not the bytes the digest names",
            ));
        }
        Ok(Self {
            bytes,
            digest,
            signer,
            withdrawn: AtomicBool::new(false),
        })
    }

    /// The fingerprint of the key that vouched for the file (a fact the verifying side hands over with the digest; the install ledger of a
    /// kind keeps it, and `Origin::signed_by` reads it later).
    #[must_use]
    pub const fn signer(&self) -> &Fingerprint {
        &self.signer
    }

    /// The bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The SHA-256 digest of the bytes.
    #[must_use]
    pub const fn digest(&self) -> &[u8; 32] {
        &self.digest
    }

    /// Withdraws the file: a run that has not started ends as cancelled.
    pub fn withdraw(&self) {
        self.withdrawn.store(true, Ordering::SeqCst);
    }

    /// Was the file withdrawn?
    #[must_use]
    pub fn withdrawn(&self) -> bool {
        self.withdrawn.load(Ordering::SeqCst)
    }
}

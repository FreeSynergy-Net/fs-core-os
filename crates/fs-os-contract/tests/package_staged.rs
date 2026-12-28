//! A `Staged` is made only from bytes and the digest that names exactly those bytes: it computes the SHA-256 itself and refuses a pair that
//! does not match (the root run carries the digest, so it must be the digest of the bytes it carries). The signer is kept as handed over.
//!
//! Pattern: Table of cases with a mutant - the pair that matches is made, every other pair is refused and nothing is made.

use fs_os_contract::{Fingerprint, OsRefusalKind, Staged};
use sha2::{Digest as _, Sha256};

fn signer() -> Fingerprint {
    Fingerprint::parse(&"ab".repeat(20)).expect("a fingerprint")
}

fn digest_of(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn staged(bytes: &[u8], digest: &[u8; 32]) -> Result<Staged, fs_os_contract::OsRefusal> {
    Staged::new(bytes.to_vec(), digest, signer())
}

#[test]
fn bytes_and_the_digest_of_exactly_those_bytes_make_a_staged() {
    let made = staged(b"package bytes", &digest_of(b"package bytes")).expect("a match");
    assert_eq!(made.bytes(), b"package bytes");
    assert_eq!(made.digest(), &digest_of(b"package bytes"));
    assert_eq!(made.signer(), &signer());
    assert!(!made.withdrawn());
}

#[test]
fn another_digest_than_the_bytes_make_is_refused() {
    let refused = staged(b"package bytes", &digest_of(b"other bytes")).unwrap_err();
    assert_eq!(refused.kind(), OsRefusalKind::Forbidden);
}

#[test]
fn a_changed_byte_an_empty_file_and_an_all_zero_digest_are_refused() {
    let good = digest_of(b"package bytes");
    assert!(staged(b"package byteS", &good).is_err());
    assert!(staged(b"", &good).is_err());
    assert!(staged(b"package bytes", &[0_u8; 32]).is_err());
    // the empty file with ITS digest is a match, not a special case
    assert!(staged(b"", &digest_of(b"")).is_ok());
}

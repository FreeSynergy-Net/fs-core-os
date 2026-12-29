//! Rows: the bounds of a link (a silent peer ends a call at the bound; a bound changes between calls without cloning).
//!
//! Pattern: Table of rows; the cfg `fs_os_fake` is needed to build this file.

#![cfg(all(unix, fs_os_fake))]

use std::io::{ErrorKind, Read, Write};
use std::time::{Duration, Instant};

use fs_core_os::fake::link_pair;

#[test]
fn a_silent_peer_ends_a_read_at_the_bound() {
    let (mut mine, _silent) = link_pair().expect("pair");
    mine.set_read_bound(Some(Duration::from_millis(150)))
        .expect("bound");
    let started = Instant::now();
    let mut byte = [0_u8; 1];
    let error = mine.read(&mut byte).expect_err("nothing was sent");
    assert!(
        matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut),
        "{error:?}"
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the read must end near the bound"
    );
}

#[test]
fn a_bound_changes_between_calls_and_can_be_lifted() {
    let (mut mine, mut other) = link_pair().expect("pair");
    mine.set_read_bound(Some(Duration::from_millis(100)))
        .expect("short");
    mine.set_read_bound(Some(Duration::from_secs(5)))
        .expect("long");
    other.write_all(b"x").expect("send");
    let mut byte = [0_u8; 1];
    mine.read_exact(&mut byte)
        .expect("a sent byte is read within the longer bound");
    assert_eq!(&byte, b"x");
    mine.set_read_bound(None).expect("lifted");
}

#[test]
fn a_zero_bound_is_refused_not_silently_unbounded() {
    let (mut mine, _other) = link_pair().expect("pair");
    assert!(mine.set_read_bound(Some(Duration::ZERO)).is_err());
    assert!(mine.set_write_bound(Some(Duration::ZERO)).is_err());
}

#[test]
fn a_write_bound_can_be_set_and_lifted() {
    let (mut mine, _other) = link_pair().expect("pair");
    mine.set_write_bound(Some(Duration::from_millis(100)))
        .expect("set");
    mine.set_write_bound(None).expect("lifted");
}

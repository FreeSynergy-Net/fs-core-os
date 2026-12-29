//! The fakes of the peer and the boot clock, for the rows of the connector and the door.
//!
//! Pattern: Table of rows - each scripted answer a caller must meet; the cfg `fs_os_fake` is needed to build this file.

#![cfg(all(unix, fs_os_fake))]

use fs_core_os::fake::{FakeNode, link_pair};
use fs_core_os::{PeerPart as _, ProcessStart, Refusal, UserId};
use std::io::{Read as _, Write as _};

#[test]
fn a_scripted_peer_is_another_user_gone_unlookable_or_without_pid() {
    let (link, _other) = link_pair().expect("pair");
    let started = ProcessStart::from_raw(500);
    let other_user = FakeNode::new(
        FakeNode::peer_is(UserId::from_unix_uid(4242), 77, started),
        Err(Refusal::Away(fs_core_os::AwayReason::NoSuspendCount)),
    );
    let facts = other_user.peer_of(link.end()).expect("facts");
    assert_eq!(
        (facts.user.clone(), facts.pid),
        (UserId::from_unix_uid(4242), 77)
    );
    assert_eq!(facts.started, started);
    for (answer, code) in [
        (FakeNode::peer_gone(), "gone"),
        (FakeNode::peer_unlookable(), "unlookable"),
        (FakeNode::peer_without_pid(), "no-peer-pid"),
    ] {
        let node = FakeNode::new(
            answer,
            Err(Refusal::Away(fs_core_os::AwayReason::NoSuspendCount)),
        );
        assert_eq!(node.peer_of(link.end()).unwrap_err().code(), code);
    }
}

#[test]
fn a_fake_boot_clock_that_does_not_count_suspend_is_away() {
    use fs_core_os::BootClockPart as _;
    let node = FakeNode::new(
        FakeNode::peer_gone(),
        Err(Refusal::Away(fs_core_os::AwayReason::NoSuspendCount)),
    );
    assert_eq!(node.boot_ticks().unwrap_err().code(), "no-suspend-count");
}

#[test]
fn a_link_pair_carries_bytes_both_ways() {
    let (mut one, mut two) = link_pair().expect("pair");
    one.write_all(b"ping").expect("write");
    let mut buffer = [0_u8; 4];
    two.read_exact(&mut buffer).expect("read");
    assert_eq!(&buffer, b"ping");
}

#[test]
fn a_unix_user_and_a_security_identifier_are_never_the_same_user() {
    let sid = UserId::from_sid(&[1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0]).expect("a sid");
    assert_ne!(sid, UserId::from_unix_uid(0));
    assert_eq!(
        sid,
        UserId::from_sid(&[1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0]).expect("a sid")
    );
    assert!(
        UserId::from_sid(&[1, 2, 3]).is_none(),
        "too short for an identifier"
    );
    assert!(
        UserId::from_sid(&[0; 69]).is_none(),
        "too long for an identifier"
    );
    assert_eq!(UserId::from_unix_uid(1000).to_text(), "unix:1000");
    assert!(sid.to_text().starts_with("sid:010100"));
    // the fake's same-user rule says no across the kinds
    let (link, _other) = link_pair().expect("pair");
    let node = FakeNode::new(
        FakeNode::peer_is(sid, 5, ProcessStart::from_raw(1)),
        Err(Refusal::Away(fs_core_os::AwayReason::NoSuspendCount)),
    )
    .with_me(UserId::from_unix_uid(0));
    let facts = node.peer_of(link.end()).expect("facts");
    assert!(!node.is_same_user(&facts).expect("answer"));
}

#[test]
fn a_process_start_is_equal_only_to_the_same_count() {
    assert_eq!(ProcessStart::from_raw(7), ProcessStart::from_raw(7));
    assert_ne!(ProcessStart::from_raw(7), ProcessStart::from_raw(8));
}

#[test]
fn a_user_and_a_start_read_back_from_what_a_record_carries() {
    for user in [
        UserId::from_unix_uid(0),
        UserId::from_unix_uid(4_294_967_295),
        UserId::from_sid(&[1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0]).expect("a sid"),
    ] {
        assert_eq!(UserId::from_text(&user.to_text()), Some(user));
    }
    for bad in [
        "",
        "unix:",
        "unix:01",
        "unix:-1",
        "unix:4294967296",
        "sid:0",
        "sid:zz",
        "SID:0101",
        "root",
        "sid:010100000000000512000000FF",
    ] {
        assert_eq!(UserId::from_text(bad), None, "{bad:?}");
    }
    let start = ProcessStart::from_raw(0x0102_0304_0506_0708);
    assert_eq!(ProcessStart::from_be_bytes(start.to_be_bytes()), start);
}

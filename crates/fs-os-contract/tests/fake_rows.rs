//! The fakes of the peer and the boot clock, for the rows of the connector and the door.
//!
//! Pattern: Table of rows - each scripted answer a caller must meet; the cfg `fs_os_fake` is needed to build this file.

#![cfg(all(unix, fs_os_fake))]

use fs_core_time::Ticks;
use fs_os_contract::fake::{FakeNode, link_pair};
use fs_os_contract::{PeerPart as _, Refusal};
use std::io::{Read as _, Write as _};

#[test]
fn a_scripted_peer_is_another_user_gone_unlookable_or_without_pid() {
    let (link, _other) = link_pair().expect("pair");
    let started = Ticks::since_boot(std::time::Duration::from_secs(5));
    let other_user = FakeNode::new(
        FakeNode::peer_is(4242, 77, started),
        Err(Refusal::Away(fs_os_contract::AwayReason::NoSuspendCount)),
    );
    let facts = other_user.peer_of(link.end()).expect("facts");
    assert_eq!((facts.uid, facts.pid), (4242, 77));
    assert_eq!(facts.started, started);
    for (answer, code) in [
        (FakeNode::peer_gone(), "gone"),
        (FakeNode::peer_unlookable(), "unlookable"),
        (FakeNode::peer_without_pid(), "no-peer-pid"),
    ] {
        let node = FakeNode::new(
            answer,
            Err(Refusal::Away(fs_os_contract::AwayReason::NoSuspendCount)),
        );
        assert_eq!(node.peer_of(link.end()).unwrap_err().code(), code);
    }
}

#[test]
fn a_fake_boot_clock_that_does_not_count_suspend_is_away() {
    use fs_os_contract::BootClockPart as _;
    let node = FakeNode::new(
        FakeNode::peer_gone(),
        Err(Refusal::Away(fs_os_contract::AwayReason::NoSuspendCount)),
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

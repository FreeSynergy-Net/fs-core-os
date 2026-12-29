//! The web, windows and harmony stand-ins answer with their OWN reasons, never another family's answer. Each row names the code of the
//! reason; the node names are the data tree's (beside `unix`, below `os`). The control twin (the Linux node answers the same parts) is a
//! row of `fs-os-unix-peer`.
//!
//! Pattern: Table of rows - one row per part and node. Needs the cfg `fs_os_fake` (a made-up tool for the command).

#![cfg(all(unix, fs_os_fake))]

use std::os::fd::AsFd as _;
use std::path::Path;

use fs_core_os::{
    ElevatedCommand, HarmonyNode, OsNode, PeerFacts, PlanId, Refusal, TrustedTool, WebNode,
    WindowsNode,
};

fn code<T>(answer: Result<T, Refusal>) -> &'static str {
    answer.err().map_or("answered", Refusal::code)
}

fn facts() -> PeerFacts {
    PeerFacts {
        user: fs_core_os::UserId::from_unix_uid(0),
        pid: 1,
        started: fs_core_os::ProcessStart::from_raw(1),
    }
}

fn command() -> ElevatedCommand {
    let helper = TrustedTool::made_up_for_kit(Path::new("/dev/null"));
    ElevatedCommand::new(
        &helper,
        PlanId::from_digest(fs_core_value::Digest::from_bytes([7; 32])),
    )
}

#[test]
fn the_nodes_are_named_like_the_data_tree() {
    assert_eq!(WebNode.name(), "web");
    assert_eq!(WindowsNode.name(), "windows");
    assert_eq!(HarmonyNode.name(), "harmony");
}

#[test]
fn harmony_is_away_in_every_part() {
    let one = std::fs::File::open("/dev/null").expect("a file");
    assert_eq!(
        code(HarmonyNode.peer().peer_of(one.as_fd())),
        "not-answered"
    );
    assert_eq!(
        code(HarmonyNode.peer().is_same_user(&facts())),
        "not-answered"
    );
    assert_eq!(code(HarmonyNode.privilege().can_ask()), "no-elevation");
    assert_eq!(code(HarmonyNode.boot_clock().boot_ticks()), "not-answered");
    assert_eq!(code(HarmonyNode.package_system().systems()), "not-answered");
    let there = std::path::Path::new("/dev/null");
    assert_eq!(
        code(HarmonyNode.output_folder().open_output(there)),
        "not-answered"
    );
    assert_eq!(
        code(HarmonyNode.output_folder().read_passed_file(there, 10)),
        "not-answered"
    );
}

#[test]
fn web_has_no_local_peer() {
    let (one, _two) = std::os::unix::net::UnixStream::pair().expect("pair");
    assert_eq!(code(WebNode.peer().peer_of(one.as_fd())), "no-local-peer");
    assert_eq!(code(WebNode.peer().is_same_user(&facts())), "no-local-peer");
    assert_eq!(code(WebNode.peer().peer_process(&facts())), "no-local-peer");
}

#[test]
fn can_ask_says_whether_the_family_has_a_prompt_without_any_command() {
    assert_eq!(code(WebNode.privilege().can_ask()), "no-elevation");
    assert_eq!(code(WindowsNode.privilege().can_ask()), "not-answered");
}

#[test]
fn web_has_no_elevation_and_no_suspend_count() {
    assert_eq!(
        code(WebNode.privilege().argv_for(&command())),
        "no-elevation"
    );
    assert_eq!(code(WebNode.boot_clock().boot_ticks()), "no-suspend-count");
}

#[test]
fn windows_is_away_not_built() {
    let (one, _two) = std::os::unix::net::UnixStream::pair().expect("pair");
    assert_eq!(
        code(WindowsNode.peer().peer_of(one.as_fd())),
        "not-answered"
    );
    assert_eq!(
        code(WindowsNode.privilege().argv_for(&command())),
        "not-answered"
    );
    assert_eq!(code(WindowsNode.boot_clock().boot_ticks()), "not-answered");
}

#[test]
fn a_family_that_names_no_pid_is_away_so_a_door_seat_is_refused() {
    let one = std::fs::File::open("/dev/null").expect("a file");
    for node in [&WebNode as &dyn OsNode, &WindowsNode, &HarmonyNode] {
        let answer = node.peer().peer_of(one.as_fd());
        assert!(
            matches!(answer, Err(Refusal::Away(_))),
            "{} gives no peer facts, so no pid",
            node.name()
        );
    }
}

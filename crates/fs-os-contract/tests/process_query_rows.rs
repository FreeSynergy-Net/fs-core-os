//! The rows of the process query: every family without a way answers `Unknown` on purpose (never `No`), also for an empty list and for
//! a list of files that surely nobody runs. A caller that reads `Unknown` as `No` would let a package be replaced while it runs.
//!
//! Pattern: Table of rows over every node of the crate; no cfg is needed.

use std::path::PathBuf;

use fs_os_contract::{
    AndroidNode, HarmonyNode, InstallScope, OsNode as _, PackageFiles, RootNode, Running, WebNode,
    WindowsNode,
};

/// The paths of a list are absolute on every system (a folder of the test run joined with the name), never a Unix literal.
fn files(names: &[&str]) -> PackageFiles {
    let base = std::env::current_dir().unwrap();
    PackageFiles::new(
        names
            .iter()
            .map(|name| base.join(name))
            .collect::<Vec<PathBuf>>(),
        InstallScope::System,
    )
    .unwrap()
}

#[test]
fn a_family_without_a_way_says_unknown_never_no() {
    let some = files(&["demo"]);
    let none = files(&[]);
    let nodes: [&dyn fs_os_contract::OsNode; 5] = [
        &RootNode,
        &AndroidNode,
        &HarmonyNode,
        &WebNode,
        &WindowsNode,
    ];
    for node in nodes {
        assert_eq!(
            node.processes().running(&some),
            Running::Unknown,
            "{}",
            node.name()
        );
        assert_eq!(
            node.processes().running(&none),
            Running::Unknown,
            "{}",
            node.name()
        );
    }
}

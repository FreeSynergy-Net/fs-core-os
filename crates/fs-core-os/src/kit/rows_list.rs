//! The rows about the list of installed packages: L1 (away lists nothing), L2 (all lists every installed name), L3 (own-only lists only the
//! visible names), L4 (within the bound).
//!
//! Pattern: Conformance suite - one function over three systems a kind builds (one that reaches nothing, one that reaches all, one that shows
//! only what a program may see). The kind says which names are installed and which are visible.

use fs_core_value::CheckedName as _;

use crate::{MAX_LISTED, OsRefusalKind, PackageSystem, Reach};

/// The rows of `package.list`: a kind passes them with three systems over the same installed names.
#[must_use]
pub fn check_package_list(
    away: &dyn PackageSystem,
    all: &dyn PackageSystem,
    ours_only: &dyn PackageSystem,
    installed: &[&str],
    visible: &[&str],
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if away.reach() != Reach::Away {
        broken.push("L1 the system under test must reach nothing");
    }
    match away.list_installed() {
        Err(refusal) if refusal.kind() == OsRefusalKind::Unsupported => {}
        _ => broken.push("L1 a system that reaches nothing lists nothing: unsupported"),
    }
    let names = |system: &dyn PackageSystem| {
        system.list_installed().map(|list| {
            list.records()
                .iter()
                .map(|record| record.name().as_str().to_owned())
                .collect::<Vec<_>>()
        })
    };
    if all.reach() != Reach::All {
        broken.push("L2 the system under test must reach all");
    }
    match names(all) {
        Ok(listed)
            if installed
                .iter()
                .all(|name| listed.iter().any(|l| l == name)) =>
        {
            if listed.len() > MAX_LISTED {
                broken.push("L4 a list stays within the bound");
            }
        }
        _ => broken.push("L2 a system that reaches all lists every installed name"),
    }
    if !matches!(ours_only.reach(), Reach::OursOnly(_)) {
        broken.push("L3 the system under test must show only its own");
    }
    match names(ours_only) {
        Ok(listed) if listed.iter().all(|l| visible.contains(&l.as_str())) => {}
        _ => broken.push("L3 a system that shows only its own lists only the visible names"),
    }
    broken
}

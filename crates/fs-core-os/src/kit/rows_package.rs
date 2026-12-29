//! The rows about package systems: K8 (state), K11 (at work), K14 (a prepared file is removed), K16 (origin).
//!
//! Pattern: Conformance suite - one function per row. Moved from the kit of `fs-kernel-os` 0.10.0 with the fake package system.

use fs_core_value::{PackageName, Version};

use crate::{
    Origin, OsRefusal, OsRefusalKind, PackageSystem, PackageWork, Presence, Privilege, RootRun,
};

/// K8: a package system answers absent, present with its version, or an error; "cannot ask" is never absent.
#[must_use]
pub fn check_package_system(
    system: &dyn PackageSystem,
    absent: &PackageName,
    installed: (&PackageName, &str),
    unaskable: &dyn PackageSystem,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if system.state(absent) != Ok(Presence::Absent) {
        broken.push("K8 a name the system has nothing under is absent");
    }
    if system.state(installed.0) != Ok(Presence::present(installed.1)) {
        broken.push("K8 an installed name is present with exactly its version");
    }
    if unaskable.state(absent) == Ok(Presence::Absent) {
        broken.push("K8 a system that cannot be asked is never absent");
    }
    broken
}

/// K11: whether a package manager is at work is read, never guessed: a lock that is held says `Busy`, one that is free says `Idle`, one that cannot be read (and a system that
/// does not say how to read it) says `Unknown`, and only `Idle` settles.
#[must_use]
pub fn check_package_work(
    idle: &dyn PackageSystem,
    busy: &dyn PackageSystem,
    unreadable: &dyn PackageSystem,
    says_nothing: &dyn PackageSystem,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if idle.at_work() != PackageWork::Idle || !idle.at_work().settled() {
        broken.push("K11 a free lock reads as idle and settles");
    }
    if busy.at_work() != PackageWork::Busy || busy.at_work().settled() {
        broken.push("K11 a held lock reads as busy and does not settle");
    }
    if unreadable.at_work() != PackageWork::Unknown || unreadable.at_work().settled() {
        broken.push("K11 a lock that cannot be read reads as unknown and does not settle");
    }
    if says_nothing.at_work().settled() {
        broken.push("K11 a system that does not say how it is read never settles");
    }
    broken
}

/// K16: where a package came from is read from the system's own record, never guessed: a name nothing is recorded for is `Unknown`
/// (it matches no signer), a system that cannot be asked is an error and no `Unknown`-as-yes, and the batch question answers the same
/// as the singles, one entry per name, in order.
#[must_use]
pub fn check_package_origin(
    system: &dyn PackageSystem,
    recorded: (&PackageName, &Origin),
    unrecorded: &PackageName,
    unaskable: &dyn PackageSystem,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if system.origin(recorded.0).as_ref() != Ok(recorded.1) {
        broken.push("K16 a recorded origin is answered exactly as recorded");
    }
    if system.origin(unrecorded) != Ok(Origin::Unknown) {
        broken.push("K16 a name with no record has an unknown origin, never a signer");
    }
    if unaskable.origin(unrecorded).is_ok() {
        broken.push("K16 a system that cannot be asked gives no origin at all");
    }
    let names = [recorded.0.clone(), unrecorded.clone()];
    let batch = system.facts(&names);
    let same = batch.len() == names.len()
        && batch.iter().zip(&names).all(|((got, both), want)| {
            got == want && both.as_ref().ok().map(|(_, o)| o) == system.origin(want).ok().as_ref()
        });
    if !same {
        broken
            .push("K16 the batch question answers one entry per name, in order, as the singles do");
    }
    broken
}

/// K14: a file that waits is removed when the value is dropped (the row behind INST-S26): between `prepare` and the end of the
/// value something is on disk, afterwards nothing. `leftover` counts what the system keeps for waiting files (the fixture knows how).
#[must_use]
pub fn check_prepared_drop(
    system: &dyn PackageSystem,
    leftover: &dyn Fn() -> usize,
    name: &PackageName,
    bytes: &[u8],
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let before = leftover();
    match system.prepare(name, bytes) {
        Ok(waiting) => {
            if leftover() <= before {
                broken.push("K14 a prepared file waits somewhere until it is dropped");
            }
            drop(waiting);
        }
        Err(_) => broken.push("K14 the fixture's system prepares a file"),
    }
    if leftover() != before {
        broken.push("K14 a dropped prepared file leaves nothing behind");
    }
    broken
}

/// K15: what a package system does not override fails closed: it keeps no older version, a downgrade is `Unsupported`, and nothing is
/// tidied. A kind that keeps versions overrides all of them.
///
/// # Panics
/// Never: the version it asks for is a fixed text.
#[must_use]
pub fn check_switching_defaults(
    system: &dyn PackageSystem,
    name: &PackageName,
    privilege: &dyn Privilege,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if system.kept(name) != Ok(Vec::new()) {
        broken.push("K15 a system that keeps nothing says it keeps no version");
    }
    let to = Version::parse("0.0.1").expect("a version");
    let refused = system.downgrade(name, &to, RootRun::new(privilege));
    if refused.as_ref().err().map(OsRefusal::kind) != Some(OsRefusalKind::Unsupported) {
        broken.push("K15 a downgrade of a system that keeps nothing is unsupported, never done");
    }
    if system.settle(name, &to).is_err() {
        broken.push("K15 a system with nothing to tidy settles without error");
    }
    broken
}

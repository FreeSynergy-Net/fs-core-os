//! Floor rows of the rules around a package system, moved from `fs-lib-package-command` (tests/native.rs, tests/transaction.rs,
//! fake/rules.rs, 24.12.2026). The assertions are the old ones; the entry point is now `Native` over a `PackageSystem` and an
//! `Order` (the door that builds an order from a command text stays in `fs-module-packages` with its own tests).
//!
//! Pattern: Test (rows over `Native`) with the pretended package system of `native_world`.

#![cfg(all(unix, fs_os_fake))]

mod native_world;

use fs_os_contract::{Order, OsRefusalKind, Presence};
use native_world::*;

#[test]
fn a_file_that_is_not_what_was_asked_never_reaches_the_package_manager() {
    let (native, world) = bench();
    for file in ["other|2.0.0", "tasks|1.0.0", "tasks|new", "tasks"] {
        let told = place(&native, file, two()).unwrap_err();
        let why = if file.contains('|') {
            OsRefusalKind::NotAsked
        } else {
            OsRefusalKind::Failed
        };
        assert_eq!(told.kind(), why, "{file}");
    }
    let w = world.0.lock().unwrap();
    assert_eq!((w.installs, w.waiting), (0, 0));
    assert_eq!(native.replaced(&name("tasks")), None);
}

#[test]
fn a_run_that_says_ok_must_have_arrived_and_the_fact_stays() {
    for lands in [Lands::At(one()), Lands::Removed] {
        let (native, world) = bench();
        world
            .0
            .lock()
            .unwrap()
            .installed
            .insert("tasks".into(), one());
        world.0.lock().unwrap().lands = lands;
        let told = place(&native, "tasks|2.0.0", two());
        assert_eq!(told.unwrap_err().detail(), "not-as-asked");
        assert_eq!(native.replaced(&name("tasks")), Some(at(one())));
        assert_eq!(world.0.lock().unwrap().waiting, 0);
    }
}

#[test]
fn a_system_that_cannot_be_asked_or_a_cancel_starts_nothing() {
    let (native, world) = bench();
    world.0.lock().unwrap().mute = true;
    assert_eq!(
        place(&native, "tasks|1.0.0", one()).unwrap_err().detail(),
        "mute"
    );
    world.0.lock().unwrap().mute = false;
    let bytes = staged("tasks|1.0.0");
    bytes.withdraw();
    let tasks = name("tasks");
    let told = native
        .place(&Order::new(&tasks, one(), &bytes, ""), &agrees())
        .unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::Cancelled);
    let w = world.0.lock().unwrap();
    assert_eq!((w.installs, w.waiting), (0, 0));
    assert_eq!(native.replaced(&tasks), None);
}

#[test]
fn the_way_back_never_downgrades_and_a_half_run_may_be_taken_away() {
    let (native, world) = bench();
    let tasks = name("tasks");
    place(&native, "tasks|1.0.0", one()).unwrap();
    place(&native, "tasks|2.0.0", two()).unwrap();
    // a way back to an older version is the person's decision, never done here
    assert_eq!(
        native
            .go_back(&tasks, &at(one()), &agrees())
            .unwrap_err()
            .detail(),
        "not-restored"
    );
    assert_eq!(native.replaced(&tasks), Some(at(one())));
    // a failed run that changed nothing keeps the earlier fact
    world.0.lock().unwrap().fail = true;
    assert_eq!(
        place(&native, "tasks|3.0.0", v(3, 0, 0))
            .unwrap_err()
            .detail(),
        "boom"
    );
    assert_eq!(native.replaced(&tasks), Some(at(one())));
    assert_eq!(native.go_back(&tasks, &Presence::Absent, &agrees()), Ok(()));
    // a failed run that left something behind keeps what was there before it: nothing
    world.0.lock().unwrap().installed.clear();
    {
        let mut w = world.0.lock().unwrap();
        w.fail = true;
        w.half = Some(two());
    }
    assert!(place(&native, "tasks|2.0.0", two()).is_err());
    assert_eq!(native.replaced(&tasks), Some(Presence::Absent));
    // the removal does not go through: the fact stays and the answer says so
    world.0.lock().unwrap().fail = true;
    assert_eq!(
        native.remove(&tasks, &agrees()).unwrap_err().detail(),
        "boom"
    );
    assert_eq!(native.remove(&tasks, &agrees()), Ok(()));
    assert_eq!(world.0.lock().unwrap().installed.get("tasks"), None);
}

#[test]
fn a_removal_of_what_is_not_installed_is_not_found() {
    let (native, world) = bench();
    let told = native.remove(&name("tasks"), &agrees()).unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::NotFound);
    assert_eq!(world.0.lock().unwrap().removes, 0);
}

//! Floor rows of the rules around a package system, moved from `fs-lib-package-command` (tests/native.rs, tests/transaction.rs,
//! fake/rules.rs, 24.12.2026) and changed with the elevated run: the answer of `Native` is a list of typed plan steps, nothing runs.
//!
//! Pattern: Test (rows over `Native`) with the pretended package system of `native_world`.

#![cfg(all(unix, fs_os_fake))]

mod native_world;

use fs_core_os::{Order, OsRefusalKind, PlanStep, PlanSystem, Presence};
use native_world::*;

#[test]
fn a_file_that_is_not_what_was_asked_never_becomes_a_step() {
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
fn a_placed_order_is_one_install_step_of_exactly_the_staged_bytes() {
    let (native, world) = bench();
    let bytes = staged("tasks|2.0.0");
    let tasks = name("tasks");
    let steps = native
        .place(&Order::new(&tasks, two(), &bytes, ""))
        .unwrap();
    let [
        PlanStep::Install {
            system,
            name: step_name,
            version,
            digest,
            size,
            staged: file,
        },
    ] = steps.as_slice()
    else {
        panic!("one install step, got {steps:?}");
    };
    assert_eq!(*system, PlanSystem::Rpm);
    assert_eq!((step_name, version), (&tasks, &two()));
    assert_eq!(digest.as_bytes(), bytes.digest());
    assert_eq!(*size, 11);
    assert_eq!(file.as_str(), format!("{digest}.rpm"));
    // nothing ran: the pretended system still has nothing, and the way-back fact says what was there
    assert!(world.0.lock().unwrap().installed.is_empty());
    assert_eq!(native.replaced(&tasks), Some(Presence::Absent));
}

#[test]
fn a_system_that_cannot_be_asked_or_a_cancel_answers_no_step() {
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
        .place(&Order::new(&tasks, one(), &bytes, ""))
        .unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::Cancelled);
    let w = world.0.lock().unwrap();
    assert_eq!((w.installs, w.waiting), (0, 0));
    assert_eq!(native.replaced(&tasks), None);
}

#[test]
fn a_refused_order_keeps_the_earlier_fact_of_the_way_back() {
    let (native, world) = bench();
    let tasks = name("tasks");
    world
        .0
        .lock()
        .unwrap()
        .installed
        .insert("tasks".into(), one());
    place(&native, "tasks|2.0.0", two()).unwrap();
    assert_eq!(native.replaced(&tasks), Some(at(one())));
    world
        .0
        .lock()
        .unwrap()
        .installed
        .insert("tasks".into(), two());
    world.0.lock().unwrap().fail = true;
    assert_eq!(
        place(&native, "tasks|3.0.0", v(3, 0, 0))
            .unwrap_err()
            .detail(),
        "boom"
    );
    assert_eq!(native.replaced(&tasks), Some(at(one())));
}

#[test]
fn the_way_back_never_downgrades_and_a_first_install_goes_back_by_a_remove_step() {
    let (native, world) = bench();
    let tasks = name("tasks");
    world
        .0
        .lock()
        .unwrap()
        .installed
        .insert("tasks".into(), two());
    // a way back to an older version is the person's decision, never answered here
    assert_eq!(
        native.go_back(&tasks, &at(one())).unwrap_err().detail(),
        "not-restored"
    );
    // a way back to "absent" is ONE remove step, of an installed name only
    assert_eq!(
        native.go_back(&tasks, &Presence::Absent),
        Ok(vec![PlanStep::Remove {
            system: PlanSystem::Rpm,
            name: tasks.clone()
        }])
    );
    world.0.lock().unwrap().installed.clear();
    assert_eq!(native.go_back(&tasks, &Presence::Absent), Ok(Vec::new()));
}

#[test]
fn a_removal_is_one_remove_step_and_only_of_what_is_installed() {
    let (native, world) = bench();
    let tasks = name("tasks");
    let told = native.remove(&tasks).unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::NotFound);
    assert_eq!(world.0.lock().unwrap().removes, 0);
    world
        .0
        .lock()
        .unwrap()
        .installed
        .insert("tasks".into(), one());
    assert_eq!(
        native.remove(&tasks),
        Ok(PlanStep::Remove {
            system: PlanSystem::Rpm,
            name: tasks.clone()
        })
    );
    world.0.lock().unwrap().fail = true;
    assert_eq!(native.remove(&tasks).unwrap_err().detail(), "boom");
}

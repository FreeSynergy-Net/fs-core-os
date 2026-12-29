//! Floor rows of the rules around several packages (commit as several steps of one plan, kept versions), over the pretended package
//! system of `native_world`. Moved from `fs-lib-package-command` (24.12.2026) and changed with the elevated run: one dnf transaction
//! became several install steps, in order; the put-back of a half run is the helper's.
//!
//! Pattern: Test (rows over `Native`, and the kit rows K14 and K15 with their mutants) with the pretended package system of `native_world`.

#![cfg(all(unix, fs_os_fake))]

mod native_world;

use fs_core_os::{Order, OsRefusalKind, PackageSystemName, PlanStep};
use native_world::*;

#[test]
fn several_packages_are_several_install_steps_in_order() {
    let (native, world) = bench();
    let (tasks, sample) = (name("tasks"), name("sample"));
    let (a, b) = (staged("tasks|1.0.0"), staged("sample|2.0.0"));
    let orders = [
        Order::new(&tasks, one(), &a, ""),
        Order::new(&sample, two(), &b, ""),
    ];
    let steps = native.commit(&orders).unwrap();
    let names: Vec<_> = steps
        .iter()
        .map(|s| match s {
            PlanStep::Install { name, .. } => name.clone(),
            other => panic!("not an install step: {other:?}"),
        })
        .collect();
    assert_eq!(names, [tasks, sample]);
    let w = world.0.lock().unwrap();
    assert_eq!((w.installs, w.waiting), (2, 0));
}

#[test]
fn a_commit_with_a_refused_order_answers_no_step_and_restores_the_facts() {
    let (native, world) = bench();
    world.0.lock().unwrap().fail = true;
    let (tasks, sample) = (name("tasks"), name("sample"));
    let (a, b) = (staged("tasks|1.0.0"), staged("sample|2.0.0"));
    let orders = [
        Order::new(&tasks, one(), &a, ""),
        Order::new(&sample, two(), &b, ""),
    ];
    let told = native.commit(&orders).unwrap_err();
    assert_eq!(told.detail(), "boom");
    assert_eq!(native.replaced(&tasks), None);
    assert_eq!(native.replaced(&sample), None);
}

#[test]
fn a_commit_checks_every_order_before_it_builds_a_step() {
    let (native, world) = bench();
    let (tasks, sample) = (name("tasks"), name("sample"));
    let (a, b) = (staged("tasks|1.0.0"), staged("other|2.0.0"));
    let orders = [
        Order::new(&tasks, one(), &a, ""),
        Order::new(&sample, two(), &b, ""),
    ];
    let told = native.commit(&orders).unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::NotAsked);
    assert_eq!(world.0.lock().unwrap().installs, 0, "no step was asked for");
}

#[test]
fn a_withdrawal_before_the_commit_answers_no_step() {
    let (native, world) = bench();
    let tasks = name("tasks");
    let a = staged("tasks|1.0.0");
    a.withdraw();
    let told = native
        .commit(&[Order::new(&tasks, one(), &a, "")])
        .unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::Cancelled);
    assert_eq!(world.0.lock().unwrap().installs, 0);
}

#[test]
fn k14_a_dropped_prepared_file_leaves_nothing_behind() {
    use fs_core_os::kit::check_prepared_drop;
    let (_, system) = bench();
    let waiting = || system.0.lock().unwrap().waiting;
    assert_eq!(
        check_prepared_drop(&system, &waiting, &name("tasks"), b"tasks|1.0.0"),
        Vec::<&str>::new()
    );
    // a mutant that keeps the file after the drop is caught
    let (_, leaky) = bench();
    leaky.0.lock().unwrap().leaky = true;
    let kept = || leaky.0.lock().unwrap().waiting;
    assert_ne!(
        check_prepared_drop(&leaky, &kept, &name("tasks"), b"tasks|1.0.0"),
        Vec::<&str>::new()
    );
}

#[test]
fn k15_a_system_that_overrides_nothing_fails_closed() {
    use fs_core_os::kit::{FakePackageSystem, check_switching_defaults};
    let quiet = FakePackageSystem::new(PackageSystemName::parse("rpm").unwrap(), &[]);
    assert_eq!(
        check_switching_defaults(&quiet, &name("tasks")),
        Vec::<&str>::new()
    );
    // a kind that keeps versions answers differently, so the row is red for it (it must override the row's premise)
    let (_, keeps) = bench();
    keeps.0.lock().unwrap().kept = vec![one()];
    assert_ne!(
        check_switching_defaults(&keeps, &name("tasks")),
        Vec::<&str>::new()
    );
}

//! The conformance rows K8, K11 and K16 of a package system, run against the fake of the kit, and the mutants each row must catch.
//!
//! Pattern: Conformance suite + mutants - a row that no mutant can break proves nothing, so each `guessing_*` switch of the fake is run
//! through its row and the row must name the break.
#![cfg(fs_os_fake)]

use fs_core_value::{CheckedName as _, PackageName};
use fs_os_contract::kit::{
    FakePackageSystem, check_package_origin, check_package_system, check_package_work,
};
use fs_os_contract::{Origin, PackageSystemName, PackageWork, RepoId, SignatureClaim};

fn name(text: &str) -> PackageName {
    PackageName::parse(text).expect("a plain name")
}

fn system() -> FakePackageSystem {
    FakePackageSystem::new(
        PackageSystemName::parse("rpm").expect("a plain name"),
        &[("tasks", "1.2.3")],
    )
}

fn signed() -> Origin {
    Origin::Known {
        signatures: vec![SignatureClaim::KeyId(
            fs_os_contract::KeyId::parse("0123456789abcdef").expect("16 hex digits"),
        )],
        repo: RepoId::parse("fedora"),
    }
}

#[test]
fn k8_the_fake_passes_the_state_row() {
    let broken = check_package_system(
        &system(),
        &name("absent"),
        (&name("tasks"), "1.2.3"),
        &system().unaskable(),
    );
    assert!(broken.is_empty(), "{broken:?}");
}

#[test]
fn k8_mutant_a_system_that_cannot_be_asked_is_answered_absent() {
    let broken = check_package_system(
        &system(),
        &name("absent"),
        (&name("tasks"), "1.2.3"),
        &system().unaskable().guessing_absent(),
    );
    assert_eq!(broken, ["K8 a system that cannot be asked is never absent"]);
}

#[test]
fn k11_the_fake_passes_the_work_row() {
    let broken = check_package_work(
        &system().with_work(PackageWork::Idle),
        &system().with_work(PackageWork::Busy),
        &system().with_work(PackageWork::Unknown),
        &system(),
    );
    assert!(broken.is_empty(), "{broken:?}");
}

#[test]
fn k11_mutant_a_lock_that_cannot_be_read_is_answered_idle() {
    let broken = check_package_work(
        &system().with_work(PackageWork::Idle),
        &system().with_work(PackageWork::Busy),
        &system().with_work(PackageWork::Unknown).guessing_idle(),
        &system().guessing_idle(),
    );
    assert!(!broken.is_empty(), "the mutant went unseen");
    assert!(
        broken.iter().all(|row| row.starts_with("K11")),
        "{broken:?}"
    );
}

#[test]
fn k16_the_fake_passes_the_origin_row() {
    let recorded = signed();
    let broken = check_package_origin(
        &system().with_origin("tasks", recorded.clone()),
        (&name("tasks"), &recorded),
        &name("unrecorded"),
        &system().unaskable(),
    );
    assert!(broken.is_empty(), "{broken:?}");
}

#[test]
fn k16_mutant_a_name_nothing_is_recorded_for_reads_as_known() {
    let recorded = signed();
    let broken = check_package_origin(
        &system()
            .with_origin("tasks", recorded.clone())
            .guessing_known(),
        (&name("tasks"), &recorded),
        &name("unrecorded"),
        &system().unaskable(),
    );
    assert!(
        broken.contains(&"K16 a name with no record has an unknown origin, never a signer"),
        "{broken:?}"
    );
}

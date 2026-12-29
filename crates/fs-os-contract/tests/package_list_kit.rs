//! The rows of `package.list` over the fake package system, and the mutants they must catch.
//!
//! Pattern: Table of rows; the cfg `fs_os_fake` is needed to build this file.

#![cfg(fs_os_fake)]

use fs_os_contract::kit::{FakePackageSystem, check_package_list};
use fs_os_contract::{Origin, OursOnlyReason, PackageSystemName, Reach, RepoId};

const INSTALLED: [(&str, &str); 3] = [("alpha", "1.0"), ("beta", "2.0"), ("gamma", "3.0")];

fn system(reach: Reach) -> FakePackageSystem {
    let ours = Origin::Known {
        signatures: Vec::new(),
        repo: RepoId::parse("ours"),
    };
    FakePackageSystem::new(PackageSystemName::parse("rpm").unwrap(), &INSTALLED)
        .with_origin("alpha", ours.clone())
        .with_origin("beta", ours)
        .with_reach(reach)
}

fn rows(away: &FakePackageSystem) -> Vec<&'static str> {
    check_package_list(
        away,
        &system(Reach::All),
        &system(Reach::OursOnly(OursOnlyReason::OsHidesOthers)),
        &["alpha", "beta", "gamma"],
        &["alpha", "beta"],
    )
}

#[test]
fn a_well_behaved_system_passes_every_row() {
    assert_eq!(rows(&system(Reach::Away)), Vec::<&str>::new());
}

#[test]
fn a_system_that_says_away_and_lists_all_the_same_breaks_l1() {
    let broken = rows(&system(Reach::Away).listing_when_away());
    assert_eq!(
        broken,
        ["L1 a system that reaches nothing lists nothing: unsupported"]
    );
}

#[test]
fn an_own_only_system_that_lists_a_foreign_name_breaks_l3() {
    let leaking = check_package_list(
        &system(Reach::Away),
        &system(Reach::All),
        &system(Reach::OursOnly(OursOnlyReason::OsHidesOthers)),
        &["alpha", "beta", "gamma"],
        &["alpha"],
    );
    assert_eq!(
        leaking,
        ["L3 a system that shows only its own lists only the visible names"]
    );
}

#[test]
fn a_system_that_reaches_all_but_misses_a_name_breaks_l2() {
    let short = check_package_list(
        &system(Reach::Away),
        &system(Reach::All),
        &system(Reach::OursOnly(OursOnlyReason::OsHidesOthers)),
        &["alpha", "beta", "gamma", "delta"],
        &["alpha", "beta"],
    );
    assert_eq!(
        short,
        ["L2 a system that reaches all lists every installed name"]
    );
}

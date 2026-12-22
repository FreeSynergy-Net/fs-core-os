//! Pattern: Conformance suite (family repo) - the kit row K1 over the real root, and the mutants it must catch.

use fs_kernel_os::kit::{FakeFamily, check_root};
use fs_kernel_os::{FamilyName, Fit, OsFamily};
use fs_kernel_types::contract_name::CheckedName;
use fs_os_root::OsRoot;

#[test]
fn k1_the_root_answers_every_part_away_and_fits_no_host() {
    assert_eq!(check_root(&OsRoot::new()), Vec::<&str>::new());
}

#[test]
fn the_root_is_named_os_and_has_no_parent() {
    let root = OsRoot::new();
    assert_eq!(root.name().as_str(), "os");
    assert!(root.parents().is_empty());
    assert!(root.package_systems().is_empty());
}

#[test]
fn a_root_that_fits_a_host_is_caught() {
    let liar = FakeFamily::new(FamilyName::parse("os").unwrap(), Vec::new(), |_| Fit::Yes);
    assert_ne!(check_root(&liar), Vec::<&str>::new());
}

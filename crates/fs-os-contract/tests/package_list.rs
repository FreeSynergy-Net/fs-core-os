//! The list of installed packages: OS facts only, bounded, a system that says nothing lists nothing.

use fs_core_value::{CheckedName as _, PackageName};
use fs_os_contract::{
    GROUP_KEY_MAX, GroupScheme, InstalledList, InstalledPackage, MAX_GROUPS, MAX_LISTED, Origin,
    OsRefusal, OsRefusalKind, PackageGroup, PackageSystem, PackageSystemName, Prepared, Presence,
    Reach, RootRun,
};

fn name(text: &str) -> PackageName {
    PackageName::parse(text).unwrap()
}

fn record(text: &str) -> InstalledPackage {
    InstalledPackage::new(name(text), "1.2.3-1.fc45", Origin::Unknown, Vec::new()).unwrap()
}

#[test]
fn a_group_key_with_control_or_bidi_or_over_the_bound_is_no_group() {
    for bad in [
        "",
        "a\nb",
        "a\u{202E}b",
        "a\u{2066}b",
        "a\u{0}b",
        &"x".repeat(GROUP_KEY_MAX + 1),
    ] {
        assert!(
            PackageGroup::new(GroupScheme::Freedesktop, bad).is_none(),
            "{bad:?}"
        );
    }
    let group = PackageGroup::new(GroupScheme::PackageManager, "Development Tools").unwrap();
    assert_eq!(group.key(), "Development Tools");
    assert_eq!(group.scheme(), GroupScheme::PackageManager);
}

#[test]
fn a_version_the_system_cannot_name_is_none_and_too_many_groups_are_refused() {
    let none =
        InstalledPackage::new(name("tool"), "has space", Origin::Unknown, Vec::new()).unwrap();
    assert!(none.version().is_none());
    assert_eq!(record("tool").version().unwrap().as_str(), "1.2.3-1.fc45");
    let group = PackageGroup::new(GroupScheme::Freedesktop, "Utility").unwrap();
    let refused = InstalledPackage::new(
        name("tool"),
        "1",
        Origin::Unknown,
        vec![group; MAX_GROUPS + 1],
    );
    assert!(refused.is_err());
}

#[test]
fn a_list_over_the_bound_is_refused_loudly_never_cut() {
    let one = record("tool");
    assert_eq!(
        InstalledList::new(vec![one.clone(); MAX_LISTED])
            .unwrap()
            .records()
            .len(),
        MAX_LISTED
    );
    let error = InstalledList::new(vec![one; MAX_LISTED + 1]).unwrap_err();
    assert_eq!(error.kind(), OsRefusalKind::CannotProve);
}

#[test]
fn the_default_reach_is_away() {
    assert_eq!(Reach::default(), Reach::Away);
}

struct Silent;

impl PackageSystem for Silent {
    fn name(&self) -> &PackageSystemName {
        static NAME: std::sync::OnceLock<PackageSystemName> = std::sync::OnceLock::new();
        NAME.get_or_init(|| PackageSystemName::parse("silent").unwrap())
    }

    fn state(&self, _name: &PackageName) -> Result<Presence, OsRefusal> {
        Ok(Presence::Unknown)
    }

    fn prepare<'a>(
        &'a self,
        _name: &PackageName,
        _bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, OsRefusal> {
        Err(OsRefusal::unsupported("prepare", "silent"))
    }

    fn remove(&self, _name: &PackageName, _root: RootRun<'_>) -> Result<(), OsRefusal> {
        Err(OsRefusal::unsupported("remove", "silent"))
    }
}

#[test]
fn a_system_without_overrides_reaches_nothing_and_lists_nothing() {
    let system = Silent;
    assert_eq!(system.reach(), Reach::Away);
    let error = system.list_installed().unwrap_err();
    assert_eq!(error.kind(), OsRefusalKind::Unsupported);
}

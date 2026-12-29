//! The rows of the sealed start: no start without every piece of the floor, only an executable of the package, a private throwaway profile
//! seeded from the sample data only, a fixed environment, a leftover removed first, and a guard that cleans on every way out.
//!
//! Pattern: Table of rows over the fake family; the cfg `fs_os_fake` is needed to build this file.

#![cfg(all(fs_os_fake, unix))]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use fs_core_value::{CheckedName as _, PackageName};
use fs_os_contract::kit::{FakeSealed, bench_folder};
use fs_os_contract::{
    AwayReason, InstallScope, Network, OsNode as _, PackageFiles, Piece, Pieces, RecipeArg,
    Refusal, RefusedReason, RootNode, RunId, SampleFile, SealedOrder, StartRecipe, start_sealed,
};

const EXE: &str = "/usr/libexec/freesynergy/programs/demo/demo";

fn recipe() -> StartRecipe {
    StartRecipe::new(
        PathBuf::from(EXE),
        vec![
            RecipeArg::literal("--profile").unwrap(),
            RecipeArg::Profile,
            RecipeArg::SampleFolder,
        ],
        vec![SampleFile::new("people.toml", b"sample".to_vec()).unwrap()],
        Network::None,
        Pieces::NONE,
    )
    .unwrap()
}

fn order() -> SealedOrder {
    SealedOrder {
        program: PackageName::parse("demo").unwrap(),
        recipe: recipe(),
        run: RunId::parse("run-1").unwrap(),
    }
}

fn files() -> PackageFiles {
    PackageFiles::new(vec![PathBuf::from(EXE)], InstallScope::System).unwrap()
}

fn parent() -> (fs_os_contract::kit::Bench, PathBuf) {
    let bench = bench_folder("sealed");
    let parent = bench.files.clone();
    let mut builder = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&parent).unwrap();
    (bench, parent)
}

fn full() -> FakeSealed {
    FakeSealed::new(Ok(Pieces::FLOOR))
}

fn empty(path: &Path) -> bool {
    std::fs::read_dir(path).unwrap().next().is_none()
}

#[test]
fn a_family_without_a_way_is_away_and_a_family_missing_a_floor_piece_is_refused() {
    let (_bench, parent) = parent();
    let root = RootNode.sealed_start();
    let away = start_sealed(root, &order(), &files(), &parent)
        .err()
        .unwrap();
    assert_eq!(away, Refusal::Away(AwayReason::NoSealedStart));
    for missing in [
        Piece::NoNetwork,
        Piece::OwnMount,
        Piece::OwnRuntime,
        Piece::OwnProcesses,
        Piece::NoNewPrivileges,
        Piece::ResourceCeiling,
    ] {
        let all = [
            Piece::NoNetwork,
            Piece::OwnMount,
            Piece::OwnRuntime,
            Piece::OwnProcesses,
            Piece::NoNewPrivileges,
            Piece::ResourceCeiling,
        ];
        let some: Vec<Piece> = all.into_iter().filter(|piece| *piece != missing).collect();
        let family = FakeSealed::new(Ok(Pieces::of(&some)));
        let refused = start_sealed(&family, &order(), &files(), &parent)
            .err()
            .unwrap();
        assert_eq!(
            refused,
            Refusal::Refused(RefusedReason::NeedsNotMet),
            "{missing:?}"
        );
        assert!(family.plans().is_empty());
    }
    assert!(empty(&parent), "nothing is made for a refused start");
}

#[test]
fn a_recipe_that_needs_a_display_is_refused_by_a_family_that_has_none() {
    let (_bench, parent) = parent();
    let needs = Pieces::NONE.with(Piece::NestedDisplay);
    let recipe = StartRecipe::new(
        PathBuf::from(EXE),
        Vec::new(),
        Vec::new(),
        Network::None,
        needs,
    )
    .unwrap();
    let order = SealedOrder { recipe, ..order() };
    let refused = start_sealed(&full(), &order, &files(), &parent)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::NeedsNotMet));
    let with_display = FakeSealed::new(Ok(Pieces::FLOOR.with(Piece::NestedDisplay)));
    assert!(start_sealed(&with_display, &order, &files(), &parent).is_ok());
}

#[test]
fn only_an_executable_of_the_package_record_starts() {
    let (_bench, parent) = parent();
    let other =
        PackageFiles::new(vec![PathBuf::from("/usr/bin/sh")], InstallScope::System).unwrap();
    let refused = start_sealed(&full(), &order(), &other, &parent)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::NotInPackage));
    assert!(empty(&parent));
}

#[test]
fn the_profile_is_private_seeded_from_the_sample_only_and_the_environment_is_fixed() {
    use std::os::unix::fs::PermissionsExt as _;
    let (_bench, parent) = parent();
    let family = full();
    let run = start_sealed(&family, &order(), &files(), &parent).unwrap();
    let profile = run.profile().to_owned();
    assert_eq!(profile, parent.join("sealed-demo"));
    for folder in [&profile, &profile.join("home"), &profile.join("sample")] {
        let mode = std::fs::metadata(folder).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "{}", folder.display());
    }
    assert_eq!(
        std::fs::read(profile.join("sample/people.toml")).unwrap(),
        b"sample"
    );
    let plan = &family.plans()[0];
    assert_eq!(plan.executable(), Path::new(EXE));
    assert_eq!(
        plan.argv(),
        [
            OsString::from("--profile"),
            profile.clone().into_os_string(),
            profile.join("sample").into_os_string()
        ]
    );
    let names: Vec<&str> = plan
        .env()
        .iter()
        .map(|(name, _)| name.to_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "HOME",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
            "XDG_CACHE_HOME",
            "XDG_STATE_HOME",
            "LANG"
        ]
    );
    for (name, value) in plan.env() {
        if name != "LANG" {
            assert!(Path::new(value).starts_with(&profile), "{name:?}");
        }
    }
    assert!(plan.needs().covers(Pieces::FLOOR));
}

#[test]
fn a_leftover_profile_is_removed_first_and_a_link_in_its_place_is_unlinked_never_followed() {
    let (_bench, parent) = parent();
    let profile = parent.join("sealed-demo");
    std::fs::create_dir_all(profile.join("deep")).unwrap();
    std::fs::write(profile.join("deep/old"), b"old").unwrap();
    let run = start_sealed(&full(), &order(), &files(), &parent).unwrap();
    assert!(!profile.join("deep").exists(), "the leftover is gone");
    drop(run);
    assert!(!profile.exists());
    let target = parent.join("precious");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("keep"), b"keep").unwrap();
    std::os::unix::fs::symlink(&target, &profile).unwrap();
    let run = start_sealed(&full(), &order(), &files(), &parent).unwrap();
    assert!(
        target.join("keep").exists(),
        "the target of a link is never touched"
    );
    assert!(
        !std::fs::symlink_metadata(run.profile())
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn the_guard_stops_the_set_and_deletes_the_profile_on_stop_and_on_drop() {
    let (_bench, parent) = parent();
    let family = full();
    let mut run = start_sealed(&family, &order(), &files(), &parent).unwrap();
    assert!(run.running());
    let profile = run.profile().to_owned();
    run.stop().unwrap();
    assert_eq!(family.stops(), 1);
    assert!(!profile.exists());
    let run = start_sealed(&family, &order(), &files(), &parent).unwrap();
    drop(run);
    assert_eq!(family.stops(), 2);
    assert!(empty(&parent));
}

#[test]
fn a_family_that_refuses_to_start_leaves_no_profile_behind() {
    let (_bench, parent) = parent();
    let family = full().refusing_launch();
    let refused = start_sealed(&family, &order(), &files(), &parent)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::NotTrusted));
    assert_eq!(family.plans().len(), 1);
    assert!(empty(&parent));
}

#[test]
fn the_parent_must_be_a_private_folder_not_a_link() {
    let (_bench, parent) = parent();
    let open = parent.join("open");
    std::fs::create_dir(&open).unwrap();
    std::fs::set_permissions(&open, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let refused = start_sealed(&full(), &order(), &files(), &open)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::NotPrivate));
    let link = parent.join("link");
    std::os::unix::fs::symlink(&parent, &link).unwrap();
    let refused = start_sealed(&full(), &order(), &files(), &link)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::SymbolicLink));
}

#[test]
fn a_recipe_the_contract_cannot_read_is_refused_at_its_birth() {
    let build = |exe: &str, sample: Vec<SampleFile>| {
        StartRecipe::new(
            PathBuf::from(exe),
            Vec::new(),
            sample,
            Network::None,
            Pieces::NONE,
        )
    };
    for exe in [
        "relative/demo",
        "/usr/../bin/sh",
        "/usr/./bin/sh",
        "/usr/bin/a\nb",
        "",
    ] {
        assert_eq!(
            build(exe, Vec::new()).unwrap_err(),
            RefusedReason::BadRecipe,
            "{exe:?}"
        );
    }
    let one = || SampleFile::new("a.toml", Vec::new()).unwrap();
    assert_eq!(
        build(EXE, vec![one(), one()]).unwrap_err(),
        RefusedReason::BadRecipe
    );
    for name in ["", ".hidden", "a/b", "a b", "../x"] {
        assert!(SampleFile::new(name, Vec::new()).is_err(), "{name:?}");
    }
    assert!(SampleFile::new("big", vec![0; 1024 * 1024 + 1]).is_err());
    assert!(RecipeArg::literal("a\u{7}b").is_err());
    assert!(RunId::parse("Bad Id").is_err());
}

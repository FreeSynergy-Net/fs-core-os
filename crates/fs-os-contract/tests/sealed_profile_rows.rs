//! The rows of the sealed profile: a second live run is refused and never touches the first, a folder or link in the profile's place is
//! never reused or followed, and the sweep removes only profiles whose lock is free.
//!
//! Pattern: Table of rows over the fake family; the cfg `fs_os_fake` is needed to build this file.

#![cfg(all(fs_os_fake, unix))]

use std::path::{Path, PathBuf};

use fs_core_value::{CheckedName as _, PackageName};
use fs_os_contract::kit::{FakeSealed, bench_folder};
use fs_os_contract::{
    InstallScope, Network, PackageFiles, Pieces, RecipeArg, Refusal, RefusedReason, RunId,
    SampleFile, SealedOrder, StartRecipe, start_sealed, sweep_sealed,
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

/// No profile folder is left; the lock file of a program stays (it is never removed while a start may take it).
fn empty(path: &Path) -> bool {
    std::fs::read_dir(path)
        .unwrap()
        .flatten()
        .all(|entry| entry.file_name().to_string_lossy().ends_with(".lock"))
}

fn order_run(run: &str) -> SealedOrder {
    SealedOrder {
        run: RunId::parse(run).unwrap(),
        ..order()
    }
}

#[test]
fn a_second_live_run_is_refused_and_never_touches_the_first_runs_profile() {
    let (_bench, parent) = parent();
    let first = start_sealed(&full(), &order_run("run-1"), &files(), &parent).unwrap();
    std::fs::write(first.profile().join("home/live"), b"live").unwrap();
    let refused = start_sealed(&full(), &order_run("run-2"), &files(), &parent)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::Busy));
    assert!(first.profile().join("home/live").exists());
    assert!(!parent.join("sealed-demo-run-2").exists());
    let again = start_sealed(&full(), &order_run("run-1"), &files(), &parent)
        .err()
        .unwrap();
    assert_eq!(again, Refusal::Refused(RefusedReason::Busy));
    let profile = first.profile().to_owned();
    drop(first);
    assert!(!profile.exists());
    let second = start_sealed(&full(), &order_run("run-2"), &files(), &parent).unwrap();
    assert_ne!(second.profile(), profile);
}

#[test]
fn a_folder_or_a_link_in_the_place_of_the_profile_is_refused_and_never_followed() {
    let (_bench, parent) = parent();
    let profile = parent.join("sealed-demo-run-1");
    std::fs::create_dir(&profile).unwrap();
    std::fs::write(profile.join("old"), b"old").unwrap();
    let refused = start_sealed(&full(), &order(), &files(), &parent)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::AlreadyThere));
    assert!(
        profile.join("old").exists(),
        "a folder that is not ours stays"
    );
    std::fs::remove_dir_all(&profile).unwrap();
    let target = parent.join("precious");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("keep"), b"keep").unwrap();
    std::os::unix::fs::symlink(&target, &profile).unwrap();
    let refused = start_sealed(&full(), &order(), &files(), &parent)
        .err()
        .unwrap();
    assert_eq!(refused, Refusal::Refused(RefusedReason::AlreadyThere));
    assert!(target.join("keep").exists());
}

#[test]
fn the_sweep_removes_only_profiles_whose_lock_is_free_and_unlinks_links_never_following() {
    let (_bench, parent) = parent();
    let live = start_sealed(&full(), &order_run("run-1"), &files(), &parent).unwrap();
    // a dead run: a profile with a free lock and content
    let dead = parent.join("sealed-other-run-9");
    std::fs::create_dir_all(dead.join("deep")).unwrap();
    std::fs::write(dead.join("lock"), b"").unwrap();
    std::fs::write(dead.join("deep/old"), b"old").unwrap();
    // a start in progress: no lock file yet
    let starting = parent.join("sealed-new-run-2");
    std::fs::create_dir(&starting).unwrap();
    // a link in a profile place
    let target = parent.join("precious");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("keep"), b"keep").unwrap();
    std::os::unix::fs::symlink(&target, parent.join("sealed-link-run-3")).unwrap();
    assert_eq!(sweep_sealed(&parent), Ok(2));
    assert!(!dead.exists());
    assert!(!parent.join("sealed-link-run-3").exists());
    assert!(
        target.join("keep").exists(),
        "the target of a link is never touched"
    );
    assert!(starting.exists(), "a start in progress stays");
    assert!(live.profile().exists(), "a live run stays");
}

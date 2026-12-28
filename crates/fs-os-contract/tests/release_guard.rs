//! The release guard of the dev-only fakes, proved by a real build: the contract crate (which holds the fakes behind the fake cfg)
//! must NOT compile in a release build with `--cfg fs_os_fake`, and the refusal comes from the guard, not from
//! another error.
//!
//! Pattern: Build probe - runs `cargo check --release` on the workspace with the cfg in a scratch target folder (under
//! `CARGO_TARGET_TMPDIR`, the build folder of the test run, never `/tmp`) and reads the refusal.

use std::path::PathBuf;
use std::process::Command;

fn probe(package: &str) -> (bool, String) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    // the scratch target folder lies under CARGO_TARGET_TMPDIR (the build folder of this test run), never under /tmp, which is RAM
    let scratch = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("scratch target folder");
    let output = Command::new(env!("CARGO"))
        .current_dir(&root)
        .args([
            "check",
            "--release",
            "--lib",
            "--offline",
            "--locked",
            "-p",
            package,
        ])
        .env("RUSTFLAGS", "--cfg fs_os_fake")
        .env("CARGO_TARGET_DIR", scratch.path())
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .output()
        .expect("cargo runs");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

const GUARD: &str = "a release build must never hold the fakes of the sealed parts";

#[test]
fn a_release_build_of_the_os_crate_with_the_fake_cfg_is_refused_by_the_guard() {
    let (ok, stderr) = probe("fs-os-contract");
    assert!(!ok, "the build with the fake cfg in release compiled");
    assert!(
        stderr.contains(GUARD),
        "refused, but not by the guard: {stderr}"
    );
}

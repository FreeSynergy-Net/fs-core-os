//! The guard of the dev-only fakes: they are a rustc cfg (`fs_os_fake`), not a cargo feature, so no dependent `Cargo.toml` can switch
//! them on; the cfg refuses to compile in a release build; and nothing in this workspace sets the cfg outside a test run.
//!
//! Pattern: Architecture row - reads the manifests, the cargo config files and the source of the fakes as text.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files_named(folder: &Path, names: &[&str], found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "target" && name != ".git" {
                files_named(&path, names, found);
            }
        } else if names.contains(&name.as_str()) {
            found.push(path);
        }
    }
}

#[test]
fn fs_os_contract_has_no_feature_called_fake() {
    let own = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("own manifest");
    let mut section = String::new();
    for line in own.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            section = line.to_owned();
        } else if section == "[features]" {
            assert!(
                !line.starts_with("fake"),
                "a cargo feature `fake` exists again: {line}"
            );
        }
    }
}

#[test]
fn no_manifest_or_cargo_config_of_the_workspace_sets_the_fake_cfg_or_names_a_fake_feature() {
    let mut found = Vec::new();
    files_named(
        &root(),
        &["Cargo.toml", "config.toml", "config"],
        &mut found,
    );
    assert!(found.len() >= 3, "the workspace files were found");
    for path in found {
        let text = fs::read_to_string(&path).unwrap_or_default();
        let own_manifest = path.ends_with("crates/fs-os-contract/Cargo.toml");
        for line in text.lines() {
            if line.contains("fs_os_fake")
                && !line.contains("check-cfg")
                && !line.trim_start().starts_with('#')
            {
                assert!(
                    own_manifest,
                    "{}: sets or names the fake cfg: {line}",
                    path.display()
                );
            }
            if line.trim_start().starts_with("fs-os-contract") {
                assert!(
                    !line.contains("fake"),
                    "{}: names a fake feature: {line}",
                    path.display()
                );
            }
        }
    }
}

#[test]
fn a_release_build_with_the_fake_cfg_does_not_compile() {
    let text = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/fake.rs"))
        .expect("fake source")
        .replace("\r\n", "\n");
    assert!(
        text.contains("#[cfg(not(debug_assertions))]\ncompile_error!"),
        "the fakes must carry a compile_error for builds without debug assertions"
    );
}

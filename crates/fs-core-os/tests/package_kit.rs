//! Rows of the kit of the package kinds (cfg `fs_os_fake`): the stage entry and the scratch folder.

#![cfg(all(unix, fs_os_fake))]

use fs_core_os::kit::{bench_folder, staged};

#[test]
fn a_stage_entry_holds_exactly_the_bytes_it_was_made_of() {
    let entry = staged(b"tasks|1.0.0");
    assert_eq!(entry.bytes(), b"tasks|1.0.0");
}

#[test]
fn a_bench_is_a_fresh_folder_below_the_test_binary_and_never_below_tmp() {
    let bench = bench_folder("fs-kit-");
    let exe = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    assert!(
        bench
            .files
            .starts_with(std::fs::canonicalize(&exe).unwrap())
    );
    assert!(!bench.files.starts_with("/tmp"));
    assert!(bench.clean(), "a folder that is not there holds nothing");
    std::fs::create_dir_all(&bench.files).unwrap();
    std::fs::write(bench.files.join("left-over"), b"x").unwrap();
    assert!(!bench.clean());
    let other = bench_folder("fs-kit-");
    assert_ne!(bench.files, other.files);
}

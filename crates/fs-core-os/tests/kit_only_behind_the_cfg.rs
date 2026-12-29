//! No kit item and no made-up value is reachable without the cfg `fs_os_fake`: every place that defines one carries the cfg.
//!
//! Pattern: Source guard - the grep of the rule, as a row. Rule: the module `kit` and `made_up_for_kit` appear in no file of `src/` but
//! the ones named here, and each of these carries the cfg on the line that declares it. (The release build with the cfg does not
//! compile at all: `release_guard.rs`.)

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn src() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")
}

#[test]
fn the_module_kit_is_declared_once_and_behind_the_cfg() {
    let lib = fs::read_to_string(src().join("lib.rs")).expect("lib.rs");
    let lines: Vec<&str> = lib.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.trim() == "pub mod kit;")
        .expect("the declaration of the kit");
    assert_eq!(lines[at - 1].trim(), "#[cfg(fs_os_fake)]");
    assert_eq!(
        lines.iter().filter(|l| l.contains("mod kit")).count(),
        1,
        "the kit is declared once"
    );
}

#[test]
fn made_up_for_kit_is_defined_once_behind_the_cfg_and_named_nowhere_else_in_src() {
    let mut files = Vec::new();
    rust_files(&src(), &mut files);
    let mut hits = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("a source file");
        let lines: Vec<&str> = text.lines().collect();
        for (n, line) in lines.iter().enumerate() {
            if line.contains("fn made_up_for_kit") {
                hits.push((file.clone(), n));
            }
        }
        // a mention in a file that is not the programs part would be a second route
        if !text.contains("fn made_up_for_kit") {
            assert!(
                !text.contains("made_up_for_kit") || file.starts_with(src().join("kit")),
                "{} names made_up_for_kit",
                file.display()
            );
        }
    }
    assert_eq!(hits.len(), 1, "exactly one definition: {hits:?}");
    let (file, line) = &hits[0];
    assert!(file.ends_with("parts/programs.rs"));
    let text = fs::read_to_string(file).expect("the programs part");
    let lines: Vec<&str> = text.lines().collect();
    // the attributes right above the fn (docs and attributes are contiguous)
    let above: Vec<&&str> = lines[..*line]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("///") || l.trim_start().starts_with("#["))
        .collect();
    assert!(
        above
            .iter()
            .any(|l| l.contains("cfg(all(fs_os_fake, unix))")),
        "made_up_for_kit must carry the cfg: {above:?}"
    );
}

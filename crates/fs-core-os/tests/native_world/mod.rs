//! Pattern: Test double - a pretended package system (`Pretend`, in `pretend`) over a shared `World`, with the privilege of the kit
//! that always agrees, for the rows of `Native`.
#![allow(dead_code)]

mod pretend;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use fs_core_os::Staged;
use fs_core_os::kit::Agreeing;
use fs_core_os::{Native, Order, OsRefusal, Presence};
use fs_core_value::{CheckedName as _, PackageName, Version};
pub use pretend::Pretend;

/// The host's privilege: the person always agrees; nothing runs (the pretended kinds never use their handle).
pub fn agrees() -> Agreeing {
    Agreeing::new(|_| {})
}

/// The bytes of a pretended package are `name|version`; the proof is for exactly these bytes.
pub fn staged(text: &str) -> Staged {
    fs_core_os::kit::staged(text.as_bytes())
}

pub fn name(text: &str) -> PackageName {
    PackageName::parse(text).expect("a name")
}

/// Where an install that says it went well lands.
#[derive(Clone, Default)]
pub enum Lands {
    /// At what the file holds.
    #[default]
    AsFile,
    /// Removed again.
    Removed,
    /// At this version, whatever the file holds.
    At(Version),
}

/// What the pretended system has and does.
// each flag is one switch of a test double, independent of the others
#[allow(clippy::struct_excessive_bools)]
#[derive(Default)]
pub struct World {
    pub installed: BTreeMap<String, Version>,
    /// This many installs go well, the one after fails.
    pub fail_after: Option<usize>,
    /// The system installs several files in one run.
    pub at_once: bool,
    pub together_runs: usize,
    /// The next install fails and changes nothing.
    pub fail: bool,
    /// A failing install leaves this behind.
    pub half: Option<Version>,
    /// Where an install that says it went well lands.
    pub lands: Lands,
    pub mute: bool,
    pub installs: usize,
    pub removes: usize,
    pub waiting: usize,
    /// The older versions the pretended system keeps beside the active one.
    pub kept: Vec<Version>,
    pub downgrades: usize,
    /// The MUTANT: a prepared file stays after the drop.
    pub leaky: bool,
}

impl World {
    pub fn switch(&mut self, name: &str, version: Option<Version>) -> Result<(), OsRefusal> {
        if let Some(left) = self.fail_after {
            self.fail_after = left.checked_sub(1);
            if left == 0 {
                return Err(OsRefusal::failed("boom"));
            }
        }
        if std::mem::take(&mut self.fail) {
            if let Some(half) = self.half.clone() {
                self.installed.insert(name.to_owned(), half);
            }
            return Err(OsRefusal::failed("boom"));
        }
        let landed = match &self.lands {
            Lands::AsFile => version,
            Lands::Removed => None,
            Lands::At(v) => Some(v.clone()),
        };
        match landed {
            Some(v) => self.installed.insert(name.to_owned(), v),
            None => self.installed.remove(name),
        };
        Ok(())
    }
}

pub fn bench() -> (Native<Pretend>, Pretend) {
    let system = Pretend(Arc::new(Mutex::new(World::default())));
    (Native::new(system.clone()), system)
}

#[allow(clippy::needless_pass_by_value)] // every row writes `at(one())`: the value is made at the call
pub fn at(version: Version) -> Presence {
    Presence::present(&version.to_string())
}

pub fn place(native: &Native<Pretend>, file: &str, version: Version) -> Result<(), OsRefusal> {
    let bytes = staged(file);
    let tasks = name("tasks");
    native.place(&Order::new(&tasks, version, &bytes, ""), &agrees())
}

/// A version of three numbers.
pub fn v(major: u64, minor: u64, patch: u64) -> Version {
    Version::parse(&format!("{major}.{minor}.{patch}")).expect("a version")
}

pub fn one() -> Version {
    v(1, 0, 0)
}

pub fn two() -> Version {
    v(2, 0, 0)
}

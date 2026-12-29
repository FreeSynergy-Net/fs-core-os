//! Pattern: Test double - a pretended package system (`Pretend`, in `pretend`) over a shared `World`, for the rows of `Native`.
#![allow(dead_code)]

mod pretend;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use fs_core_os::Staged;
use fs_core_os::{Native, Order, OsRefusal, PlanStep, Presence};
use fs_core_value::{CheckedName as _, PackageName, Version};
pub use pretend::Pretend;

/// The bytes of a pretended package are `name|version`; the proof is for exactly these bytes.
pub fn staged(text: &str) -> Staged {
    fs_core_os::kit::staged(text.as_bytes())
}

pub fn name(text: &str) -> PackageName {
    PackageName::parse(text).expect("a name")
}

/// What the pretended system has and does.
#[derive(Default)]
pub struct World {
    pub installed: BTreeMap<String, Version>,
    /// The next install or remove step is refused.
    pub fail: bool,
    pub mute: bool,
    pub installs: usize,
    pub removes: usize,
    pub waiting: usize,
    /// The older versions the pretended system keeps beside the active one.
    pub kept: Vec<Version>,
    /// The MUTANT: a prepared file stays after the drop.
    pub leaky: bool,
}

pub fn bench() -> (Native<Pretend>, Pretend) {
    let system = Pretend(Arc::new(Mutex::new(World::default())));
    (Native::new(system.clone()), system)
}

#[allow(clippy::needless_pass_by_value)] // every row writes `at(one())`: the value is made at the call
pub fn at(version: Version) -> Presence {
    Presence::present(&version.to_string())
}

pub fn place(
    native: &Native<Pretend>,
    file: &str,
    version: Version,
) -> Result<Vec<PlanStep>, OsRefusal> {
    let bytes = staged(file);
    let tasks = name("tasks");
    native.place(&Order::new(&tasks, version, &bytes, ""))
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

//! Pattern: Null Object (the root of the family tree) - see the crate header.

use std::sync::Arc;

use fs_kernel_interfaces::object::Host;
use fs_kernel_os::{FamilyName, Fit, OsFamily};
use fs_kernel_types::contract_name::CheckedName;

/// Pattern: Null Object - the root family. It has no parent and fits no host; every part it is asked for is `Away` with a reason.
#[derive(Debug)]
pub struct OsRoot {
    name: FamilyName,
}

impl OsRoot {
    /// The root family, named `os`.
    ///
    /// # Panics
    /// Never: `os` is a valid family name (checked by the tests).
    #[must_use]
    pub fn new() -> Self {
        Self {
            name: FamilyName::parse("os").expect("`os` is a valid family name"),
        }
    }

    /// The root as the parent other families extend.
    #[must_use]
    pub fn shared() -> Arc<dyn OsFamily> {
        Arc::new(Self::new())
    }
}

impl Default for OsRoot {
    fn default() -> Self {
        Self::new()
    }
}

impl OsFamily for OsRoot {
    fn name(&self) -> &FamilyName {
        &self.name
    }

    fn parents(&self) -> &[Arc<dyn OsFamily>] {
        &[]
    }

    fn fits(&self, _: &Host) -> Fit {
        Fit::No
    }
}

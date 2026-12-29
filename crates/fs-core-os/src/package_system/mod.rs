//! The package system as a part of the OS: the trait a package tool implements, the typed values it works on and the native strategy
//! that turns an order into typed plan steps. Nothing here runs a command as root: the run lives only in the helper that reads a signed plan.
//!
//! Pattern: Strategy (one `PackageSystem` per native package tool) + Template Method (`Native::place`). Moved from `fs-module-packages-system`
//! (a port of the package parts of the frozen kernel os crate); the trusted program is the `trusted_program` part of this crate, never a copy.

mod anchor;
mod install_plan;
mod names;
mod os_refusal;
mod package_files;
mod package_launch;
mod package_list;
mod package_native;
mod package_order;
mod package_origin;
mod package_work;
mod place_refusal;
pub(crate) mod plain_name;
mod presence;
mod staged;
mod start_env;
mod system;
mod windows_name;

pub use anchor::Anchor;
pub(crate) use fs_core_value::{PackageName, Version};
pub use install_plan::{
    InstallPlan, MAX_PLAN_BYTES, MAX_STEPS, PLAN_FORMAT, PlanNonce, PlanRefusal, PlanStep,
    PlanSystem, STAGED_NAME_MAX, StagedName,
};
pub use names::PackageSystemName;
pub use os_refusal::{OsRefusal, OsRefusalKind};
pub use package_files::{InstallScope, MAX_FILES, PackageFiles};
pub use package_launch::Launch;
pub use package_list::{
    GROUP_KEY_MAX, GroupScheme, InstalledList, InstalledPackage, MAX_GROUPS, MAX_LISTED,
    OursOnlyReason, PackageGroup, Reach,
};
pub use package_native::Native;
pub use package_order::Order;
pub use package_origin::{Fingerprint, KeyId, Origin, RepoId, SignatureClaim};
pub use package_work::PackageWork;
pub use place_refusal::PlaceRefusal;
pub use plain_name::{NAME_MAX, NameProblem};
pub use presence::{PACKAGE_STATE, Presence, SystemVersion};
pub use staged::Staged;
pub use start_env::START_ENV;
pub use system::{Fact, PackageSystem, Prepared};
pub use windows_name::parts_are_plain;

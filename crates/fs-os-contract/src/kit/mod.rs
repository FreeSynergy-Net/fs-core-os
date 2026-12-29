//! The kit of the package kinds: TEST DOUBLES ONLY, behind the rustc cfg `fs_os_fake` (never a cargo feature: no `Cargo.toml` of a
//! dependent can switch it on, and a build with the cfg and without `debug_assertions` does not compile, see `fake.rs`).
//!
//! Pattern: Test Double - [`staged`] makes a stage entry for exactly the bytes of a test, [`Agreeing`] is a pretended privilege (the
//! person always agrees; what the pretended tool changes is the kind's closure) that records every elevated run as a [`Ran`], and
//! [`bench_folder`] makes a fresh folder below the test binary (inside the build's target folder, never below /tmp). The pretended
//! SYSTEM (what is installed, what a query answers) stays with the kind, because only the kind knows its tool; [`FakePackageSystem`] is
//! the small generic one. The rows `check_package_*` are the conformance rows every package system must pass. Moved from the kit of
//! `fs-module-packages-system`. Written with AI help (Claude Sonnet 5.5).

mod elevation;
mod fake_package;
mod fake_screen;
mod fake_sealed;
mod folder;
mod rows_list;
mod rows_package;
mod staged;

pub use elevation::{Agreeing, Ran};
pub use fake_package::FakePackageSystem;
pub use fake_screen::{FakeScreen, Window};
pub use fake_sealed::FakeSealed;
pub use folder::{Bench, bench_folder};
pub use rows_list::check_package_list;
pub use rows_package::{
    check_package_origin, check_package_system, check_package_work, check_prepared_drop,
    check_switching_defaults,
};
pub use staged::staged;

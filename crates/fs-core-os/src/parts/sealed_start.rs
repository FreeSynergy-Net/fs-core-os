//! The sealed start: a program of the person started in a throwaway profile, confined, with nothing of the person's own.
//!
//! Pattern: Template Method + Null Object + RAII guard - [`start_sealed`] is the fixed procedure (order checked, leftover profile
//! made new, locked, made private, seeded from the sample data only, family asked to confine and start, guard returned); a family writes
//! only `ways` and `launch`. Every default answers `Away`, so a family without a way is refused, never started with less. The part is
//! SEALED: no other crate can hand the door a pretended sealed start. The door decides WHO may ask (a person in person, never an AI,
//! a run or a bot); this part decides only that what is started is what the recipe and the package say.

use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use super::sealed_order::{SealedOrder, SealedPlan};
use super::sealed_profile::{
    PROFILE_PREFIX, RUN_LOCK, environment, make_home, make_private_folder, private_parent,
    remove_profile, take_lock,
};
use super::sealed_values::{Pieces, RecipeArg};
use crate::away::{Answer, AwayReason, Refusal, RefusedReason, away};
use crate::package_system::PackageFiles;
use crate::sealed::Sealed;
use fs_core_value::CheckedName as _;

/// The process set of one sealed run, as a family holds it.
pub trait SealedProcess {
    /// Stops the whole process set (everything inside the sandbox); stopping a set that has ended is not an error.
    ///
    /// # Errors
    /// The set could not be stopped: the guard then keeps the profile and the next start refuses until it is removed.
    fn stop(&mut self) -> Answer<()>;

    /// Whether the set still runs.
    fn running(&mut self) -> bool;
}

/// Sealed starts of a family.
pub trait SealedStartPart: Sealed + Send + Sync {
    /// The pieces of confinement this family gives; `Away` means there is no sealed start here.
    ///
    /// # Errors
    /// `Away(no-sealed-start)` where the family has no way.
    fn ways(&self) -> Answer<Pieces> {
        away(AwayReason::NoSealedStart)
    }

    /// Confines and starts exactly `plan`: it proves the executable (a handle that does not follow links, the owner, the digest the
    /// package record holds) and starts FROM that handle, gives the pieces of `plan.needs()` and nothing of the person's home, runtime
    /// folder, bus, clipboard or keyring. Called by [`start_sealed`] only.
    ///
    /// # Errors
    /// `Away` without a way, a refusal the way names.
    fn launch(&self, _plan: &SealedPlan) -> Answer<Box<dyn SealedProcess>> {
        away(AwayReason::NoSealedStart)
    }
}

/// Pattern: RAII guard - one sealed run. Dropping it, or [`SealedRun::stop`], stops the process set and deletes the profile. It cannot
/// be made outside this crate.
pub struct SealedRun {
    process: Option<Box<dyn SealedProcess>>,
    profile: PathBuf,
    // held until the guard is gone (a killed process frees them): the lock of the run, which the sweep reads, and the lock of the program,
    // which keeps a second run of the same program out. Fields drop after `end`, so the profile is deleted while both are still held.
    _run_lock: File,
    _program_lock: File,
}

impl SealedRun {
    /// The profile folder of this run.
    #[must_use]
    pub fn profile(&self) -> &Path {
        &self.profile
    }

    /// Whether the process set still runs.
    pub fn running(&mut self) -> bool {
        self.process
            .as_mut()
            .is_some_and(|process| process.running())
    }

    /// Stops the run and deletes the profile.
    ///
    /// # Errors
    /// The set could not be stopped (the profile stays, the next start refuses until it can be removed).
    pub fn stop(mut self) -> Answer<()> {
        self.end()
    }

    fn end(&mut self) -> Answer<()> {
        if let Some(mut process) = self.process.take() {
            process.stop()?;
        }
        remove_profile(&self.profile)
    }
}

impl Drop for SealedRun {
    fn drop(&mut self) {
        // every way out (also a panic and a killed workflow): the next start removes what this could not
        let _ = self.end();
    }
}

fn seed(order: &SealedOrder, sample: &Path) -> std::io::Result<()> {
    make_private_folder(sample)?;
    for file in order.recipe.sample() {
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(sample.join(file.name()))?;
        std::io::Write::write_all(&mut out, file.bytes())?;
    }
    Ok(())
}

/// Starts the program of `order` sealed: the procedure the family cannot skip. `files` is the list the system's own record gives for the
/// package (`package.files`, never from the caller); the executable must be one of them. `parent` is a folder private to the person (a folder, not a link, closed to group and others).
/// The profile is `sealed-<program>-<run>`, so a second start never touches the first run's profile; a second LIVE run of the same program
/// is refused (`Refused(busy)`) through a lock the guard holds. Leftovers of dead runs are removed by [`sweep_sealed`].
///
/// # Errors
/// `Away` without a way, `Refused(bad-recipe)`, `Refused(not-in-package)`, `Refused(needs-not-met)` when the family cannot give every
/// piece the start needs, `Refused(busy)` while the program runs sealed, `Refused(already-there)` for a profile that cannot be made, or the refusal of the family; after any
/// refusal nothing of the profile is left.
pub fn start_sealed(
    part: &(impl SealedStartPart + ?Sized),
    order: &SealedOrder,
    files: &PackageFiles,
    parent: &Path,
) -> Answer<SealedRun> {
    let needs = order.recipe.needed();
    if !part.ways()?.covers(needs) {
        return Err(Refusal::Refused(RefusedReason::NeedsNotMet));
    }
    if !files
        .paths()
        .iter()
        .any(|path| path == order.recipe.executable())
    {
        return Err(Refusal::Refused(RefusedReason::NotInPackage));
    }
    private_parent(parent)?;
    let program_lock =
        take_lock(&parent.join(format!("{PROFILE_PREFIX}{}.lock", order.program.as_str())))?;
    let profile = parent.join(format!(
        "{PROFILE_PREFIX}{}-{}",
        order.program.as_str(),
        order.run.as_str()
    ));
    // the name is new (the run id is new); a folder already there is not ours to reuse or delete here
    if make_private_folder(&profile).is_err() {
        return Err(Refusal::Refused(RefusedReason::AlreadyThere));
    }
    let run_lock = match take_lock(&profile.join(RUN_LOCK)) {
        Ok(file) => file,
        Err(refusal) => {
            let _ = remove_profile(&profile);
            return Err(refusal);
        }
    };
    let made = make_home(&profile).and_then(|()| seed(order, &profile.join("sample")));
    if made.is_err() {
        let _ = remove_profile(&profile);
        return Err(Refusal::Refused(RefusedReason::AlreadyThere));
    }
    let plan = SealedPlan {
        argv: order
            .recipe
            .args()
            .iter()
            .map(|arg| match arg {
                RecipeArg::Literal(text) => OsString::from(text),
                RecipeArg::Profile => profile.clone().into_os_string(),
                RecipeArg::SampleFolder => profile.join("sample").into_os_string(),
            })
            .collect(),
        env: environment(&profile),
        executable: order.recipe.executable().to_owned(),
        profile: profile.clone(),
        needs,
    };
    match part.launch(&plan) {
        Ok(process) => Ok(SealedRun {
            process: Some(process),
            profile,
            _run_lock: run_lock,
            _program_lock: program_lock,
        }),
        Err(refusal) => {
            let _ = remove_profile(&profile);
            Err(refusal)
        }
    }
}

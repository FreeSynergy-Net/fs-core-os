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
pub trait SealedStartPart: Sealed {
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

/// Removes the profile folder without following a link: a link in its place is unlinked, never entered.
fn remove_profile(profile: &Path) -> Answer<()> {
    let Ok(meta) = fs::symlink_metadata(profile) else {
        return Ok(());
    };
    let done = if meta.is_dir() {
        fs::remove_dir_all(profile)
    } else {
        fs::remove_file(profile)
    };
    done.map_err(|_| Refusal::Refused(RefusedReason::AlreadyThere))
}

fn make_private_folder(path: &Path) -> std::io::Result<()> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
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

/// The whole environment of the process: a fresh HOME, the four XDG folders and an own runtime folder inside the profile, a fixed PATH
/// and language, nothing else.
fn environment(profile: &Path) -> Vec<(OsString, OsString)> {
    let at = |name: &str| profile.join(name).into_os_string();
    vec![
        ("HOME".into(), at("home")),
        ("XDG_CONFIG_HOME".into(), at("home/config")),
        ("XDG_DATA_HOME".into(), at("home/data")),
        ("XDG_CACHE_HOME".into(), at("home/cache")),
        ("XDG_STATE_HOME".into(), at("home/state")),
        ("XDG_RUNTIME_DIR".into(), at("run")),
        ("PATH".into(), "/usr/bin:/bin".into()),
        ("LANG".into(), "C".into()),
    ]
}

fn make_home(profile: &Path) -> std::io::Result<()> {
    for name in [
        "home",
        "home/config",
        "home/data",
        "home/cache",
        "home/state",
        "run",
    ] {
        make_private_folder(&profile.join(name))?;
    }
    Ok(())
}

/// The folder the profile is made in must be a folder (not a link), and on Unix closed to group and others. Whether it is the person's own
/// is the caller's proof (it gets the folder from the private folder part); the family runs as the person.
fn private_parent(parent: &Path) -> Answer<()> {
    let meta = fs::symlink_metadata(parent).map_err(|_| Refusal::Refused(RefusedReason::Gone))?;
    if meta.file_type().is_symlink() {
        return Err(Refusal::Refused(RefusedReason::SymbolicLink));
    }
    if !meta.is_dir() {
        return Err(Refusal::Refused(RefusedReason::WrongKind));
    }
    #[cfg(unix)]
    if std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o077 != 0 {
        return Err(Refusal::Refused(RefusedReason::NotPrivate));
    }
    Ok(())
}

/// The name every sealed profile folder starts with.
const PROFILE_PREFIX: &str = "sealed-";
/// The file in a profile that its run holds locked; a profile whose lock is free belongs to no live run.
const RUN_LOCK: &str = "lock";

/// Opens (makes, if needed) a lock file and takes the exclusive lock without waiting. A link in the place of the file is refused.
fn take_lock(path: &Path) -> Answer<File> {
    if fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(Refusal::Refused(RefusedReason::SymbolicLink));
    }
    let file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(fs::TryLockError::WouldBlock) => Err(Refusal::Refused(RefusedReason::Busy)),
        Err(fs::TryLockError::Error(_)) => Err(Refusal::Refused(RefusedReason::Unlookable)),
    }
}

/// Removes the profiles that no live run holds: every `sealed-*` entry of `parent` whose run lock is free (a run that was killed, a stop
/// that failed). Run it when the door starts. A profile whose lock is held, or that has no lock file yet (a start in progress), stays.
/// Returns how many it removed.
///
/// # Errors
/// `parent` is not a private folder; a profile that cannot be removed refuses with `AlreadyThere` after the others were handled.
pub fn sweep_sealed(parent: &Path) -> Answer<u32> {
    private_parent(parent)?;
    let entries = fs::read_dir(parent).map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
    let (mut removed, mut stuck) = (0_u32, false);
    for entry in entries.flatten() {
        let name = entry.file_name();
        let path = entry.path();
        if !name.to_string_lossy().starts_with(PROFILE_PREFIX)
            || name.to_string_lossy().ends_with(".lock")
        {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            let Ok(lock) = fs::File::open(path.join(RUN_LOCK)) else {
                continue;
            };
            if lock.try_lock().is_err() {
                continue;
            }
        }
        if remove_profile(&path).is_ok() {
            removed += 1;
        } else {
            stuck = true;
        }
    }
    if stuck {
        return Err(Refusal::Refused(RefusedReason::AlreadyThere));
    }
    Ok(removed)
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

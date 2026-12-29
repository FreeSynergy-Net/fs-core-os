//! The profile folder of a sealed run: made private, named by the run, locked by the run, swept when no run holds it.
//!
//! Pattern: Guard helpers of the sealed start - the folder and lock rules live here so the procedure (`sealed_start`) stays the one fixed
//! sequence; nothing here follows a link.

use std::ffi::OsString;
use std::fs::{self, File};
use std::path::Path;

use crate::away::{Answer, Refusal, RefusedReason};

/// Removes the profile folder without following a link: a link in its place is unlinked, never entered.
pub(super) fn remove_profile(profile: &Path) -> Answer<()> {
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

pub(super) fn make_private_folder(path: &Path) -> std::io::Result<()> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

/// The whole environment of the process: a fresh HOME, the four XDG folders and an own runtime folder inside the profile, a fixed PATH
/// and language, nothing else.
pub(super) fn environment(profile: &Path) -> Vec<(OsString, OsString)> {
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

pub(super) fn make_home(profile: &Path) -> std::io::Result<()> {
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
pub(super) fn private_parent(parent: &Path) -> Answer<()> {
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
pub(super) const PROFILE_PREFIX: &str = "sealed-";
/// The file in a profile that its run holds locked; a profile whose lock is free belongs to no live run.
pub(super) const RUN_LOCK: &str = "lock";

/// Opens (makes, if needed) a lock file and takes the exclusive lock without waiting. A link in the place of the file is refused.
pub(super) fn take_lock(path: &Path) -> Answer<File> {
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

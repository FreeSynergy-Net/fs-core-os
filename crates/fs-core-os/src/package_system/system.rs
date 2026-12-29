//! One way a system keeps packages.
//!
//! Pattern: Strategy - `rpm`, `deb`, `msi`, `own-files`. Lifted from `SystemFormat`, `Together` and `Prepared` of
//! `fs-lib-package-command` (dissolved in the kernel wave, decision 24.12.2026): the facts a system gives are here (state,
//! origin, launchable, the batch question), the rules around them (`Native`, commit) come to this crate next, the command
//! door and transactions go to `fs-module-packages`. Deviation: the three-valued state is `Presence` of the door (same values).

use super::OsRefusal;
use super::PackageFiles;
use super::Presence;
use super::{InstalledList, Launch, Order, Origin, PackageName, PlanStep, Reach, Version};

use super::{PackageSystemName, PackageWork};

/// What the batch question answers for one name: its state and its origin, or why the system could not be asked.
pub type Fact = Result<(Presence, Origin), OsRefusal>;

/// The file of `order`, ready and proven to hold what the command names (M14): another package or version never reaches the system.
pub(crate) fn ready<'a, S: PackageSystem + ?Sized>(
    system: &'a S,
    order: &Order<'_>,
) -> Result<Box<dyn Prepared + 'a>, OsRefusal> {
    let file = system.prepare(order.name(), order.staged().bytes())?;
    let (held, held_version) = file.holds()?;
    if held != *order.name() || held_version != Some(order.version()) {
        return Err(OsRefusal::not_asked("not-the-named-package"));
    }
    Ok(file)
}

/// Pattern: Strategy - one system's packages.
pub trait PackageSystem: Send + Sync {
    /// The name of this system.
    fn name(&self) -> &PackageSystemName;

    /// What the system has under exactly this name.
    ///
    /// # Errors
    /// The system cannot be asked: never answered as `Absent`.
    fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal>;

    /// Makes `bytes` ready to be installed. Nothing of the system changes.
    ///
    /// # Errors
    /// That could not be done.
    fn prepare<'a>(
        &'a self,
        name: &PackageName,
        bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, OsRefusal>;

    /// The step that takes the installed package `name` away. It builds no command and runs nothing: the helper that reads the signed plan
    /// does the run, from compiled words.
    ///
    /// # Errors
    /// The system keeps no such step (a system the plan grammar does not know).
    fn remove(&self, name: &PackageName) -> Result<PlanStep, OsRefusal>;

    /// Whether a package manager of this system is at work now (its lock held, its transaction open). A host that replaces or restarts what a
    /// package manager is replacing waits for [`PackageWork::settled`]. Fail closed: the default is [`PackageWork::Unknown`], which counts as at work, so a
    /// system that has not said how it is read never reads as free. Never blocks: it looks, it does not wait.
    fn at_work(&self) -> PackageWork {
        PackageWork::Unknown
    }

    /// The files of `name` as the system's own record lists them, with the install scope (the record says it, never a guess). The
    /// name goes to the system tool as ONE argument after `--`, run through the proof of a `TrustedProgram`, never a shell. The host
    /// composes "is it running" from this and `Processes::running`. Fail closed: the default is `Unsupported`, and a record that
    /// cannot be listed or is over the bound is `CannotProve`, which counts as running.
    ///
    /// # Errors
    /// `Unsupported` (the default), or `CannotProve`.
    fn files(&self, _name: &PackageName) -> Result<PackageFiles, OsRefusal> {
        Err(OsRefusal::unsupported(
            "package.files",
            "this system lists no files",
        ))
    }

    /// Looks at the ordered file without changing anything: it holds what the command names. The default is the manager path
    /// (prepare, read what the file holds); a kind that does not hand a file to a manager overrides it.
    ///
    /// # Errors
    /// It is not what was ordered, or cannot be read.
    fn look(&self, order: &Order<'_>) -> Result<(), OsRefusal> {
        ready(self, order).map(drop)
    }

    /// The step that switches to the ordered version. The default is the manager path: prepare the file, check it holds what the
    /// command names, stop if the offer was withdrawn, answer the install step of the staged file. A kind that keeps versions side by
    /// side (tar.gz) overrides it. The rules around it (the fact of the way back) are `Native`'s.
    ///
    /// # Errors
    /// The refusal of the system; `Cancelled` when the staged file was withdrawn.
    fn apply(&self, order: &Order<'_>) -> Result<PlanStep, OsRefusal> {
        let file = ready(self, order)?;
        if order.staged().withdrawn() {
            return Err(OsRefusal::cancelled());
        }
        file.install(order)
    }

    /// The versions of `name` the system still keeps beside the active one, which a downgrade may choose. The default keeps none.
    ///
    /// # Errors
    /// The record of what is kept cannot be read or is damaged: never guessed.
    fn kept(&self, _name: &PackageName) -> Result<Vec<Version>, OsRefusal> {
        Ok(Vec::new())
    }

    /// Tidies what a finished switch leaves beside the active version `version`. It removes only what the kind's own record names,
    /// below the kind's own tree (no link followed, never the active version). The default has nothing to tidy.
    ///
    /// # Errors
    /// The record is damaged: it refuses and never guesses.
    fn settle(&self, _name: &PackageName, _version: &Version) -> Result<(), OsRefusal> {
        Ok(())
    }

    /// Where the installed package `name` came from, as the package database the system itself checked records it (key id or
    /// fingerprint, repository hint). Never read from a file inside the package, argv or env. Fail closed: the default says
    /// [`Origin::Unknown`], which matches nothing, so a system that says nothing is never read as "ours".
    ///
    /// # Errors
    /// The system cannot be asked: that is no answer of [`Origin::Unknown`] either.
    fn origin(&self, _name: &PackageName) -> Result<Origin, OsRefusal> {
        Ok(Origin::Unknown)
    }

    /// The program of the installed package `name` a person may start, named from the package's own file list. Starts
    /// nothing. The default finds none.
    ///
    /// # Errors
    /// The system cannot be asked.
    fn launchable(&self, _name: &PackageName) -> Result<Option<Launch>, OsRefusal> {
        Ok(None)
    }

    /// The state and the origin of every name in ONE question (the batch question of the names asked for). The default asks the
    /// singles in order; a kind that can answer with one call of its package manager overrides it. One entry per name, in order.
    fn facts(&self, names: &[PackageName]) -> Vec<(PackageName, Fact)> {
        names
            .iter()
            .map(|name| {
                let both = self.state(name).and_then(|s| Ok((s, self.origin(name)?)));
                (name.clone(), both)
            })
            .collect()
    }

    /// How much of the installed packages this system lets a program see. Asked without listing. Fail closed: the default is
    /// [`Reach::Away`] (M2), so a system that has not said never reads as listing anything.
    fn reach(&self) -> Reach {
        Reach::Away
    }

    /// Every package the system has installed, within [`Reach`] (the word `package.list`). Read-only, runs unprivileged and never
    /// through the helper; the list is bounded and a longer one is refused. A system that answers [`Reach::Away`] answers `Unsupported` here. A
    /// serving backend bounds the BYTES it reads from the OS before it parses (not only the records), stops reading at
    /// `MAX_LISTED + 1` records, and puts a time cap on the query, because the output of the OS is untrusted. The default is `Unsupported`.
    ///
    /// # Errors
    /// `Unsupported` (the default), or the system cannot be asked or the list is over the bound.
    fn list_installed(&self) -> Result<InstalledList, OsRefusal> {
        Err(OsRefusal::unsupported(
            "package.list",
            "this system lists no installed packages",
        ))
    }
}

/// Pattern: RAII guard - a file that waits; dropping the value removes it.
pub trait Prepared {
    /// Name and version INSIDE the file; `None`: the version cannot be named.
    ///
    /// # Errors
    /// The file cannot be read.
    fn holds(&self) -> Result<(PackageName, Option<Version>), OsRefusal>;

    /// The install step of the file `order` carries (see [`Order::install_step`]). It runs nothing.
    ///
    /// # Errors
    /// The system keeps no such step.
    fn install(&self, order: &Order<'_>) -> Result<PlanStep, OsRefusal>;
}

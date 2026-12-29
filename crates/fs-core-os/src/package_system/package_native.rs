//! Pattern: Template Method - the rules around ONE [`PackageSystem`]: the file is what the command names BEFORE a plan names it, a way
//! back only to what the last switch replaced, and several packages as several steps of one plan. Nothing here runs a package manager:
//! every answer is a list of typed [`PlanStep`]s; the run, the check that the package arrived and the put-back of a failed plan live in
//! the helper that reads the signed plan.
//!
//! Moved from `fs-lib-package-command` (`Native`, `commit`), which dissolved in the kernel wave (decision 24.12.2026). Pure rules:
//! this file touches no file and starts no program, the package system does. The door of a command (text is not believed,
//! arguments, transactions of a connection) stays in `fs-module-packages`.
//!
//! The fact of the way back is kept in memory only: a way back belongs to the same run, and without the fact nothing is ever taken
//! away. Going back to an older version is the person's decision and never done here.

use std::collections::BTreeMap;
use std::sync::Mutex;

use super::{Order, OsRefusal, PackageName, PackageSystem, PlanStep, Presence};

/// The rules of a package system, around any [`PackageSystem`].
pub struct Native<S: PackageSystem> {
    system: S,
    replaced: Mutex<BTreeMap<String, Presence>>,
}

impl<S: PackageSystem + std::fmt::Debug> std::fmt::Debug for Native<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Native")
            .field("system", &self.system)
            .finish_non_exhaustive()
    }
}

impl<S: PackageSystem> Native<S> {
    /// The rules around `system`.
    #[must_use]
    pub fn new(system: S) -> Self {
        Self {
            system,
            replaced: Mutex::default(),
        }
    }

    /// The package system, for what it can do beside the commands.
    #[must_use]
    pub fn system(&self) -> &S {
        &self.system
    }

    /// What is there under `name`.
    ///
    /// # Errors
    /// The system cannot be asked: that is never answered as [`Presence::Absent`].
    pub fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal> {
        self.system.state(name)
    }

    /// Looks at the ordered file without changing anything: it holds what the command names.
    ///
    /// # Errors
    /// It is not what was ordered, or cannot be read.
    pub fn look(&self, order: &Order<'_>) -> Result<(), OsRefusal> {
        self.system.look(order)
    }

    /// The steps that switch to the ordered version AND keeps what it replaces as the fact of the way back. When the fact cannot be
    /// kept, nothing is answered; an order the system refuses leaves the earlier fact.
    ///
    /// # Errors
    /// The refusal of the system; `cancelled` when the staged file was withdrawn.
    pub fn place(&self, order: &Order<'_>) -> Result<Vec<PlanStep>, OsRefusal> {
        // a system that cannot be asked is not changed: nothing would say what the way back may do
        let before = self.system.state(order.name())?;
        let earlier = self.replaced(order.name());
        self.keep(order.name(), Some(before));
        match self.system.apply(order) {
            Ok(step) => Ok(vec![step]),
            Err(refused) => {
                self.keep(order.name(), earlier);
                Err(refused)
            }
        }
    }

    /// The versions of `name` the system keeps beside the active one.
    ///
    /// # Errors
    /// The record cannot be read.
    pub fn kept(&self, name: &PackageName) -> Result<Vec<super::Version>, OsRefusal> {
        self.system.kept(name)
    }
}

mod together;

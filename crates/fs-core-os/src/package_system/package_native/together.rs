//! The rules around SEVERAL packages of one [`Native`]: the steps of many orders, the way back and the removal.
//!
//! Pattern: Unit of Work - `commit` checks every order again and answers the steps of all of them, in order, for ONE plan; the plan
//! is all-or-nothing in the helper. Part of the rules of `package_native.rs` (child module: it sees the private state of [`Native`]).

use std::collections::BTreeMap;
use std::sync::{MutexGuard, PoisonError};

use fs_core_value::CheckedName as _;

use super::Native;
use super::{Order, OsRefusal, PackageName, PackageSystem, PlanStep, Presence};

impl<S: PackageSystem> Native<S> {
    /// The step that makes the system `to`. Only the commands behind their rules call this: the way back goes only to what the last
    /// switch replaced.
    ///
    /// # Errors
    /// The system cannot go there.
    pub fn go_back(&self, name: &PackageName, to: &Presence) -> Result<Vec<PlanStep>, OsRefusal> {
        match to {
            Presence::Absent if self.system.state(name)? == Presence::Absent => Ok(Vec::new()),
            Presence::Absent => Ok(vec![self.system.remove(name)?]),
            Presence::Present(_) | Presence::Unknown => Err(OsRefusal::forbidden("not-restored")),
        }
    }

    /// The step that takes the package away; only a name that is installed exactly so reaches a plan. The person's data is never touched.
    ///
    /// # Errors
    /// `not-found`, or the refusal of the system.
    pub fn remove(&self, name: &PackageName) -> Result<PlanStep, OsRefusal> {
        if self.system.state(name)? == Presence::Absent {
            return Err(OsRefusal::not_found("not-installed"));
        }
        self.system.remove(name)
    }

    /// The fact of the way back: what the last switch replaced; `None`: nothing is known, so there is no way back.
    #[must_use]
    pub fn replaced(&self, name: &PackageName) -> Option<Presence> {
        self.facts().get(name.as_str()).cloned()
    }

    /// Keeps the fact; `None` drops it.
    pub fn keep(&self, name: &PackageName, fact: Option<Presence>) {
        match fact {
            Some(state) => self.facts().insert(name.as_str().to_owned(), state),
            None => self.facts().remove(name.as_str()),
        };
    }

    pub(super) fn facts(&self) -> MutexGuard<'_, BTreeMap<String, Presence>> {
        self.replaced.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Pattern: Unit of Work - the steps of `orders` for one plan: every item is checked again BEFORE any step is built, the offers are
    /// still standing, and the first refusal answers nothing. The facts of the way back are kept as [`Native::place`] keeps them and are
    /// restored when a later order refuses.
    ///
    /// # Errors
    /// `cancelled` when any offer was withdrawn; the refusal of the first failing order.
    pub fn commit(&self, orders: &[Order<'_>]) -> Result<Vec<PlanStep>, OsRefusal> {
        let withdrawn = || orders.iter().any(|o| o.staged().withdrawn());
        if withdrawn() {
            return Err(OsRefusal::cancelled());
        }
        // nothing is answered before every item passed again
        for order in orders {
            self.look(order)?;
        }
        let earlier: Vec<Option<Presence>> =
            orders.iter().map(|o| self.replaced(o.name())).collect();
        let mut steps = Vec::with_capacity(orders.len());
        for order in orders {
            if withdrawn() {
                self.restore(orders, &earlier);
                return Err(OsRefusal::cancelled());
            }
            match self.place(order) {
                Ok(mut one) => steps.append(&mut one),
                Err(refused) => {
                    self.restore(orders, &earlier);
                    return Err(refused);
                }
            }
        }
        Ok(steps)
    }

    /// The facts of the way back as they were before a commit that answered nothing.
    fn restore(&self, orders: &[Order<'_>], earlier: &[Option<Presence>]) {
        for (order, fact) in orders.iter().zip(earlier) {
            self.keep(order.name(), fact.clone());
        }
    }
}

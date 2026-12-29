//! The pretended sealed start: a family that gives a scripted set of pieces and starts nothing.
//!
//! Pattern: Test Double - a node's sealed-start part with no operating-system call; the rows of the part (`tests/sealed_rows.rs`) run against
//! the real procedure `start_sealed`. It records the plan it was given and counts the stops of its process sets.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::away::{Answer, Refusal, RefusedReason};
use crate::parts::{Pieces, SealedPlan, SealedProcess, SealedStartPart};
use crate::sealed::Sealed;

/// A sealed-start part that answers from a script.
#[derive(Debug)]
pub struct FakeSealed {
    ways: Answer<Pieces>,
    refuses_launch: bool,
    plans: RefCell<Vec<SealedPlan>>,
    stops: Rc<Cell<u32>>,
}

impl FakeSealed {
    /// A family with the given ways that starts a process set for every plan.
    #[must_use]
    pub fn new(ways: Answer<Pieces>) -> Self {
        Self {
            ways,
            refuses_launch: false,
            plans: RefCell::new(Vec::new()),
            stops: Rc::new(Cell::new(0)),
        }
    }

    /// The family refuses to start (after the profile was made).
    #[must_use]
    pub const fn refusing_launch(mut self) -> Self {
        self.refuses_launch = true;
        self
    }

    /// The plans the family was given, in order.
    #[must_use]
    pub fn plans(&self) -> Vec<SealedPlan> {
        self.plans.borrow().clone()
    }

    /// How many process sets were stopped.
    #[must_use]
    pub fn stops(&self) -> u32 {
        self.stops.get()
    }
}

struct FakeProcess {
    ended: bool,
    stops: Rc<Cell<u32>>,
}

impl SealedProcess for FakeProcess {
    fn stop(&mut self) -> Answer<()> {
        if !self.ended {
            self.ended = true;
            self.stops.set(self.stops.get() + 1);
        }
        Ok(())
    }

    fn running(&mut self) -> bool {
        !self.ended
    }
}

impl Sealed for FakeSealed {}

impl SealedStartPart for FakeSealed {
    fn ways(&self) -> Answer<Pieces> {
        self.ways
    }

    fn launch(&self, plan: &SealedPlan) -> Answer<Box<dyn SealedProcess>> {
        self.plans.borrow_mut().push(plan.clone());
        if self.refuses_launch {
            return Err(Refusal::Refused(RefusedReason::NotTrusted));
        }
        Ok(Box::new(FakeProcess {
            ended: false,
            stops: Rc::clone(&self.stops),
        }))
    }
}

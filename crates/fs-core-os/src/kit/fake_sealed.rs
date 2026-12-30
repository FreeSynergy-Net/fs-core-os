//! The pretended sealed start: a family that gives a scripted set of pieces and starts nothing.
//!
//! Pattern: Test Double - a node's sealed-start part with no operating-system call; the rows of the part (`tests/sealed_rows.rs`) run against
//! the real procedure `start_sealed`. It records the plan it was given and counts the stops of its process sets.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crate::away::{Answer, Refusal, RefusedReason};
use crate::parts::{Pieces, SealedPlan, SealedProcess, SealedStartPart};
use crate::sealed::Sealed;

/// A sealed-start part that answers from a script.
#[derive(Debug)]
pub struct FakeSealed {
    ways: Answer<Pieces>,
    refuses_launch: bool,
    plans: Mutex<Vec<SealedPlan>>,
    stops: Arc<AtomicU32>,
}

impl FakeSealed {
    /// A family with the given ways that starts a process set for every plan.
    #[must_use]
    pub fn new(ways: Answer<Pieces>) -> Self {
        Self {
            ways,
            refuses_launch: false,
            plans: Mutex::new(Vec::new()),
            stops: Arc::new(AtomicU32::new(0)),
        }
    }

    /// The family refuses to start (after the profile was made).
    #[must_use]
    pub const fn refusing_launch(mut self) -> Self {
        self.refuses_launch = true;
        self
    }

    /// The plans the family was given, in order.
    ///
    /// # Panics
    /// When another thread panicked while it held the list (a poisoned lock).
    #[must_use]
    pub fn plans(&self) -> Vec<SealedPlan> {
        self.plans.lock().expect("the fake plans lock").clone()
    }

    /// How many process sets were stopped.
    #[must_use]
    pub fn stops(&self) -> u32 {
        self.stops.load(Ordering::SeqCst)
    }
}

struct FakeProcess {
    ended: bool,
    stops: Arc<AtomicU32>,
}

impl SealedProcess for FakeProcess {
    fn stop(&mut self) -> Answer<()> {
        if !self.ended {
            self.ended = true;
            self.stops.fetch_add(1, Ordering::SeqCst);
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
        self.plans
            .lock()
            .expect("the fake plans lock")
            .push(plan.clone());
        if self.refuses_launch {
            return Err(Refusal::Refused(RefusedReason::NotTrusted));
        }
        Ok(Box::new(FakeProcess {
            ended: false,
            stops: Arc::clone(&self.stops),
        }))
    }
}

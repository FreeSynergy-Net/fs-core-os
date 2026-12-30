//! The pretended screen: scripted windows and screens, a scripted person and a scripted clock.
//!
//! Pattern: Test Double - a family node's screen part with no operating-system call; it makes proofs exactly like a family does (through
//! the hidden constructor), so the rows of the part (`tests/screen_rows.rs`) and of its callers run against the real procedure `grab`.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use fs_core_time::{BootId, Ticks};

use crate::away::{Answer, Refusal, RefusedReason};
use crate::parts::{
    ConsentKind, ConsentRequest, Pixels, ProgramName, ScreenPart, ScreenTarget, ScreenWays, Spent,
    WindowFacts, WindowId, WindowOwner,
};
use crate::sealed::Sealed;

/// One pretended window: what the OS says about it and its pixels (a flat colour of a size).
#[derive(Clone, Debug)]
pub struct Window {
    /// What the OS knows about it.
    pub facts: WindowFacts,
    /// The grey value of every pixel.
    pub grey: u8,
}

/// A node's screen part that answers from a script.
#[derive(Debug)]
pub struct FakeScreen {
    ways: Answer<ScreenWays>,
    windows: BTreeMap<u64, Window>,
    person_agrees: bool,
    kind: ConsentKind,
    boot: BootId,
    clock: Mutex<Ticks>,
    asked: AtomicU32,
}

impl FakeScreen {
    /// A screen with the given ways, no window, an agreeing person and consent by our prompt.
    ///
    /// # Panics
    /// Never: the boot id is a fixed valid text.
    #[must_use]
    pub fn new(ways: Answer<ScreenWays>) -> Self {
        Self {
            ways,
            windows: BTreeMap::new(),
            person_agrees: true,
            kind: ConsentKind::OurPrompt,
            boot: BootId::parse("00000000000000000000000000000001").expect("boot id"),
            clock: Mutex::new(Ticks::since_boot(std::time::Duration::from_secs(100))),
            asked: AtomicU32::new(0),
        }
    }

    /// Adds a window with the OS id `id`.
    #[must_use]
    pub fn with_window(mut self, id: u64, window: Window) -> Self {
        self.windows.insert(id, window);
        self
    }

    /// The person says no.
    #[must_use]
    pub const fn person_refuses(mut self) -> Self {
        self.person_agrees = false;
        self
    }

    /// The consent kind the proofs carry.
    #[must_use]
    pub const fn with_kind(mut self, kind: ConsentKind) -> Self {
        self.kind = kind;
        self
    }

    /// Lets time pass.
    ///
    /// # Panics
    /// When another thread panicked while it held the clock (a poisoned lock).
    pub fn advance(&self, by: std::time::Duration) {
        let mut clock = self.clock.lock().expect("the fake clock lock");
        *clock = clock.checked_add(by).unwrap_or(*clock);
    }

    /// How many times the person was asked.
    #[must_use]
    pub fn asked(&self) -> u32 {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Sealed for FakeScreen {}

impl ScreenPart for FakeScreen {
    fn ways(&self) -> Answer<ScreenWays> {
        self.ways
    }

    fn now(&self) -> Answer<(BootId, Ticks)> {
        Ok((
            self.boot.clone(),
            *self.clock.lock().expect("the fake clock lock"),
        ))
    }

    fn consent_of(&self, _request: &ConsentRequest) -> Answer<ConsentKind> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if self.person_agrees {
            Ok(self.kind)
        } else {
            Err(Refusal::Refused(RefusedReason::NotTrusted))
        }
    }

    fn window_of(&self, program: &ProgramName) -> Answer<WindowId> {
        self.windows
            .iter()
            .rev()
            .find(|(_, found)| {
                found.facts.owner == WindowOwner::Ours
                    && found.facts.program.as_ref() == Some(program)
            })
            .map(|(id, _)| WindowId(*id))
            .ok_or(Refusal::Refused(RefusedReason::Gone))
    }

    fn window_facts(&self, window: WindowId) -> Answer<WindowFacts> {
        self.windows
            .get(&window.0)
            .map(|found| found.facts.clone())
            .ok_or(Refusal::Refused(RefusedReason::Gone))
    }

    fn pixels_of(&self, spent: &Spent) -> Answer<Pixels> {
        let grey = match spent.target() {
            ScreenTarget::Window(window) => self
                .windows
                .get(&window.0)
                .map(|found| found.grey)
                .ok_or(Refusal::Refused(RefusedReason::Gone))?,
            ScreenTarget::Screen(_) => 128,
        };
        Pixels::new(2, 2, vec![grey; 16]).map_err(Refusal::Refused)
    }
}

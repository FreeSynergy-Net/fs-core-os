//! Rows of the program -> window lookup and the window facts that name a program and a size.
//!
//! Pattern: Test Double over the contract - the pretended screen answers from a script; the procedure `grab` is the real one.

#![cfg(fs_os_fake)]

use fs_core_os::kit::{FakeScreen, Window};
use fs_core_os::{
    AwayReason, ConsentRequest, ProgramName, Refusal, RefusedReason, ScreenPart, ScreenTarget,
    ScreenWays, TakeId, WindowFacts, WindowGrab, WindowId, WindowOwner, WindowSize, WindowView,
    ask_consent, grab,
};

const TAKE: TakeId = TakeId([1; 16]);

fn name(text: &str) -> ProgramName {
    ProgramName::try_new(text).expect("a program name")
}

fn window(owner: WindowOwner, program: Option<&str>, width: u32) -> Window {
    Window {
        facts: WindowFacts::new(
            owner,
            WindowView::Clear,
            WindowGrab::OwnBuffer,
            program.map(name),
            WindowSize::new(width, 2).expect("size"),
        ),
        grey: 7,
    }
}

fn screen() -> FakeScreen {
    FakeScreen::new(Ok(ScreenWays::new(true, true)))
        .with_window(1, window(WindowOwner::Ours, Some("fs-people"), 2))
        .with_window(2, window(WindowOwner::Foreign, Some("fs-people"), 2))
        .with_window(3, window(WindowOwner::Ours, Some("fs-people"), 2))
        .with_window(4, window(WindowOwner::Ours, Some("fs-tasks"), 2))
}

#[test]
fn the_lookup_answers_our_newest_window_of_the_program() {
    assert_eq!(screen().window_of(&name("fs-people")), Ok(WindowId(3)));
    assert_eq!(screen().window_of(&name("fs-tasks")), Ok(WindowId(4)));
}

#[test]
fn an_unknown_program_has_no_window_yet() {
    let answer = screen().window_of(&name("fs-calendar"));
    assert_eq!(answer, Err(Refusal::Refused(RefusedReason::Gone)));
}

#[test]
fn a_foreign_window_is_never_found_and_never_carries_a_name() {
    let only_foreign = FakeScreen::new(Ok(ScreenWays::new(true, true)))
        .with_window(2, window(WindowOwner::Foreign, Some("fs-people"), 2));
    assert_eq!(
        only_foreign.window_of(&name("fs-people")),
        Err(Refusal::Refused(RefusedReason::Gone))
    );
    let facts = only_foreign.window_facts(WindowId(2)).expect("facts");
    assert_eq!(facts.program(), None);
}

#[test]
fn a_family_without_a_way_answers_away() {
    let none = FakeScreen::new(Err(Refusal::Away(AwayReason::NoScreen)));
    assert!(matches!(
        none.window_of(&name("fs-people")),
        Err(Refusal::Away(_))
    ));
}

#[test]
fn consent_for_one_window_grabs_only_that_window() {
    let part = screen();
    let found = part.window_of(&name("fs-people")).expect("window");
    let request = ConsentRequest {
        target: ScreenTarget::Window(found),
        take: TAKE,
    };
    let proof = ask_consent(&part, &request).expect("proof");
    let picture = grab(&part, proof, &TAKE).expect("picture");
    assert_eq!(picture.target(), ScreenTarget::Window(WindowId(3)));
}

#[test]
fn a_window_that_changed_size_during_the_grab_is_gone() {
    use std::sync::atomic::{AtomicU32, Ordering};
    struct Shifty {
        inner: FakeScreen,
        looks: AtomicU32,
    }
    impl fs_core_os::sealed::Sealed for Shifty {}
    impl ScreenPart for Shifty {
        fn ways(&self) -> Result<ScreenWays, Refusal> {
            self.inner.ways()
        }
        fn now(&self) -> Result<(fs_core_time::BootId, fs_core_time::Ticks), Refusal> {
            self.inner.now()
        }
        fn consent_of(&self, request: &ConsentRequest) -> Result<fs_core_os::ConsentKind, Refusal> {
            self.inner.consent_of(request)
        }
        fn window_facts(&self, window: WindowId) -> Result<WindowFacts, Refusal> {
            let mut facts = self.inner.window_facts(window)?;
            if self.looks.fetch_add(1, Ordering::SeqCst) >= 1 {
                facts = WindowFacts::new(
                    facts.owner(),
                    facts.view(),
                    facts.grab(),
                    facts.program().cloned(),
                    WindowSize::new(9, 9).expect("size"),
                );
            }
            Ok(facts)
        }
        fn pixels_of(&self, spent: &fs_core_os::Spent) -> Result<fs_core_os::Pixels, Refusal> {
            self.inner.pixels_of(spent)
        }
    }
    let part = Shifty {
        inner: screen(),
        looks: AtomicU32::new(0),
    };
    let request = ConsentRequest {
        target: ScreenTarget::Window(WindowId(1)),
        take: TAKE,
    };
    let proof = ask_consent(&part, &request).expect("proof");
    let answer = grab(&part, proof, &TAKE);
    assert_eq!(answer.err(), Some(Refusal::Refused(RefusedReason::Gone)));
}

#[test]
fn a_window_that_changed_owner_during_the_grab_is_gone() {
    use std::sync::atomic::{AtomicU32, Ordering};
    struct Swapped {
        inner: FakeScreen,
        looks: AtomicU32,
    }
    impl fs_core_os::sealed::Sealed for Swapped {}
    impl ScreenPart for Swapped {
        fn ways(&self) -> Result<ScreenWays, Refusal> {
            self.inner.ways()
        }
        fn now(&self) -> Result<(fs_core_time::BootId, fs_core_time::Ticks), Refusal> {
            self.inner.now()
        }
        fn consent_of(&self, request: &ConsentRequest) -> Result<fs_core_os::ConsentKind, Refusal> {
            self.inner.consent_of(request)
        }
        fn window_facts(&self, window: WindowId) -> Result<WindowFacts, Refusal> {
            let facts = self.inner.window_facts(window)?;
            if self.looks.fetch_add(1, Ordering::SeqCst) >= 1 {
                return Ok(WindowFacts::new(
                    WindowOwner::Foreign,
                    facts.view(),
                    facts.grab(),
                    None,
                    facts.size(),
                ));
            }
            Ok(facts)
        }
        fn pixels_of(&self, spent: &fs_core_os::Spent) -> Result<fs_core_os::Pixels, Refusal> {
            self.inner.pixels_of(spent)
        }
    }
    let part = Swapped {
        inner: screen(),
        looks: AtomicU32::new(0),
    };
    let request = ConsentRequest {
        target: ScreenTarget::Window(WindowId(1)),
        take: TAKE,
    };
    let proof = ask_consent(&part, &request).expect("proof");
    assert_eq!(
        grab(&part, proof, &TAKE).err(),
        Some(Refusal::Refused(RefusedReason::Gone))
    );
}

#[test]
fn names_and_sizes_are_checked() {
    for bad in ["", "people", "fs-", "fs--x", "fs-People", "fs-a b", "fs-x-"] {
        assert!(ProgramName::try_new(bad).is_err(), "{bad}");
    }
    assert!(ProgramName::try_new(&format!("fs-{}", "a".repeat(62))).is_err());
    assert!(ProgramName::try_new("fs-people-2").is_ok());
    assert!(WindowSize::new(0, 5).is_err());
    assert_eq!(
        WindowSize::new(40_000, 40_000),
        Err(RefusedReason::TooLarge)
    );
    assert_eq!(
        WindowSize::new(3, 4).map(|size| (size.width(), size.height())),
        Ok((3, 4))
    );
}

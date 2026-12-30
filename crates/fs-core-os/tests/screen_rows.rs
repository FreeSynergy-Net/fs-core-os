//! The rows of the screen part: no pixels without a proof, one proof one take one target, short life, single use, own window only.
//!
//! Pattern: Table of rows over the fake screen; the cfg `fs_os_fake` is needed to build this file.

#![cfg(fs_os_fake)]

use std::time::Duration;

use fs_core_value::{CheckedName as _, ProgramName};

use fs_core_os::kit::{FakeScreen, Window};
use fs_core_os::{
    AwayReason, CONSENT_LIFETIME, ConsentKind, ConsentRequest, OsNode as _, Refusal, RootNode,
    ScreenId, ScreenPart, ScreenTarget, ScreenWays, TakeId, WindowFacts, WindowGrab, WindowId,
    WindowOwner, WindowSize, WindowView, ask_consent, grab,
};

use WindowGrab::{OwnBuffer, Region};
use WindowOwner::{Foreign, Ours};
use WindowView::{Clear, Covered, Minimized};

const TAKE: TakeId = TakeId([1; 16]);
const OTHER_TAKE: TakeId = TakeId([2; 16]);

fn window(owner: WindowOwner, view: WindowView, grab: WindowGrab) -> Window {
    Window {
        facts: WindowFacts::new(
            owner,
            view,
            grab,
            Some(ProgramName::parse("people").expect("name")),
            WindowSize::new(2, 2).expect("size"),
        ),
        grey: 7,
    }
}

fn screen() -> FakeScreen {
    FakeScreen::new(Ok(ScreenWays::new(true, true)))
        .with_window(1, window(Ours, Clear, OwnBuffer))
        .with_window(2, window(Foreign, Clear, OwnBuffer))
        .with_window(3, window(Ours, Minimized, OwnBuffer))
        .with_window(4, window(Ours, Covered, Region))
        .with_window(5, window(Ours, Covered, OwnBuffer))
}

fn request(target: ScreenTarget) -> ConsentRequest {
    ConsentRequest { target, take: TAKE }
}

fn window_target(id: u64) -> ScreenTarget {
    ScreenTarget::Window(WindowId(id))
}

fn code<T: std::fmt::Debug>(answer: Result<T, Refusal>) -> &'static str {
    answer.expect_err("a refusal").code()
}

#[test]
fn a_proof_for_one_window_grabs_that_window_and_carries_the_consent_kind() {
    let part = screen();
    let proof = ask_consent(&part, &request(window_target(1))).expect("proof");
    let picture = grab(&part, proof, &TAKE).expect("picture");
    assert_eq!(picture.target(), window_target(1));
    assert_eq!(picture.consent(), ConsentKind::OurPrompt);
    assert_eq!(picture.pixels().rgba().len(), 16);
}

#[test]
fn the_root_and_the_family_without_a_way_are_away_so_the_take_is_absent() {
    assert_eq!(code(RootNode.ways()), "no-screen");
    assert_eq!(code(RootNode.screen().ways()), "no-screen");
    let none = FakeScreen::new(Err(Refusal::Away(AwayReason::NoScreen)));
    assert!(none.ways().expect_err("away").is_away());
    assert_eq!(
        code(ask_consent(&none, &request(window_target(1)))),
        "no-screen"
    );
}

#[test]
fn a_proof_for_window_a_never_grabs_window_b_or_the_screen() {
    let part = screen();
    let other = ask_consent(&part, &request(window_target(2))).expect("proof");
    let picture = grab(&part, other, &TAKE).expect("picture");
    assert_eq!(
        picture.target(),
        window_target(2),
        "the proof names its own target"
    );
    let whole = ask_consent(&part, &request(ScreenTarget::Screen(ScreenId(0)))).expect("proof");
    assert_eq!(
        grab(&part, whole, &TAKE).expect("picture").target(),
        ScreenTarget::Screen(ScreenId(0))
    );
}

#[test]
fn a_proof_of_one_take_is_refused_for_another_run() {
    let part = screen();
    let proof = ask_consent(&part, &request(window_target(1))).expect("proof");
    assert_eq!(code(grab(&part, proof, &OTHER_TAKE)), "wrong-take");
}

#[test]
fn a_proof_expires_after_the_fixed_bound() {
    let part = screen();
    let late = ask_consent(&part, &request(window_target(1))).expect("proof");
    part.advance(CONSENT_LIFETIME + Duration::from_secs(1));
    assert_eq!(code(grab(&part, late, &TAKE)), "expired");
    let in_time = ask_consent(&part, &request(window_target(1))).expect("proof");
    part.advance(CONSENT_LIFETIME);
    assert!(
        grab(&part, in_time, &TAKE).is_ok(),
        "at the bound it still holds"
    );
}

#[test]
fn the_person_saying_no_makes_no_proof_and_every_take_asks_again() {
    let part = screen().person_refuses();
    assert_eq!(
        code(ask_consent(&part, &request(window_target(1)))),
        "not-trusted"
    );
    let agreeing = screen();
    drop(ask_consent(&agreeing, &request(window_target(1))).expect("proof"));
    drop(ask_consent(&agreeing, &request(window_target(1))).expect("proof"));
    assert_eq!(agreeing.asked(), 2, "a proof is never remembered");
}

#[test]
fn a_window_that_cannot_be_grabbed_honestly_is_refused() {
    let part = screen().with_kind(ConsentKind::OwnWindow);
    for (id, expected) in [
        (2, "not-our-window"),
        (3, "minimized"),
        (4, "covered"),
        (99, "gone"),
    ] {
        let proof = ask_consent(&part, &request(window_target(id))).expect("proof");
        assert_eq!(code(grab(&part, proof, &TAKE)), expected, "window {id}");
    }
    let proof = ask_consent(&part, &request(window_target(5))).expect("proof");
    let picture = grab(&part, proof, &TAKE).expect("a covered window with its own buffer");
    assert_eq!(picture.consent(), ConsentKind::OwnWindow);
}

#[test]
fn a_way_that_grabs_windows_only_refuses_a_whole_screen() {
    let part = FakeScreen::new(Ok(ScreenWays::new(true, false)))
        .with_window(1, window(Ours, Clear, OwnBuffer));
    assert_eq!(
        code(ask_consent(
            &part,
            &request(ScreenTarget::Screen(ScreenId(0)))
        )),
        "no-screen"
    );
}

#[test]
fn pixels_are_bounded_and_their_length_fits_their_size() {
    use fs_core_os::{MAX_PIXELS, Pixels};
    assert_eq!(
        Pixels::new(2, 2, vec![0; 15]).expect_err("short").code(),
        "wrong-kind"
    );
    assert_eq!(
        Pixels::new(0, 2, vec![]).expect_err("zero").code(),
        "wrong-kind"
    );
    let too_wide = u32::try_from(MAX_PIXELS).expect("fits") + 1;
    assert_eq!(
        Pixels::new(too_wide, 1, vec![]).expect_err("large").code(),
        "too-large"
    );
}

#[test]
fn own_window_consent_never_grabs_a_whole_screen() {
    let part = screen().with_kind(ConsentKind::OwnWindow);
    let answer = ask_consent(&part, &request(ScreenTarget::Screen(ScreenId(0))));
    assert_eq!(code(answer), "wrong-target");
}

/// A family that tries to hand out whatever it likes: the procedure is not its to change, so every check still holds.
struct Greedy(FakeScreen);

impl fs_core_os::sealed::Sealed for Greedy {}

impl ScreenPart for Greedy {
    fn ways(&self) -> Result<ScreenWays, Refusal> {
        self.0.ways()
    }
    fn now(&self) -> Result<(fs_core_time::BootId, fs_core_time::Ticks), Refusal> {
        self.0.now()
    }
    fn consent_of(&self, request: &ConsentRequest) -> Result<ConsentKind, Refusal> {
        self.0.consent_of(request)
    }
    fn window_facts(&self, window: WindowId) -> Result<WindowFacts, Refusal> {
        self.0.window_facts(window)
    }
    fn pixels_of(&self, spent: &fs_core_os::Spent) -> Result<fs_core_os::Pixels, Refusal> {
        self.0.pixels_of(spent)
    }
}

#[test]
fn a_family_cannot_skip_the_checks_of_the_procedure() {
    let part = Greedy(screen());
    let proof = ask_consent(&part, &request(window_target(1))).expect("proof");
    assert_eq!(code(grab(&part, proof, &OTHER_TAKE)), "wrong-take");
    let minimized = ask_consent(&part, &request(window_target(3))).expect("proof");
    assert_eq!(code(grab(&part, minimized, &TAKE)), "minimized");
}

//! The rows of the trusted prompt: a proof of our own prompt is made only from a fresh "yes" to exactly this request.
//!
//! Pattern: Table of rows over the fake screen with a scripted prompt; the cfg `fs_os_fake` is needed to build this file.

#![cfg(fs_os_fake)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use fs_core_os::kit::{FakeScreen, Window};
use fs_core_os::{
    Answer, ConsentKind, ConsentRequest, PROMPT_ANSWER_LIFETIME, PromptAnswer, Refusal, ScreenId,
    ScreenPart, ScreenTarget, ScreenWays, TakeId, TrustedPrompt, WindowFacts, WindowGrab, WindowId,
    WindowOwner, WindowSize, WindowView, ask_consent,
};

const TAKE: TakeId = TakeId([1; 16]);

fn request(window: u64) -> ConsentRequest {
    ConsentRequest {
        target: ScreenTarget::Window(WindowId(window)),
        take: TAKE,
    }
}

fn code<T: std::fmt::Debug>(answer: Result<T, Refusal>) -> &'static str {
    answer.expect_err("a refusal").code()
}

/// What the scripted prompt does when it is asked.
#[derive(Clone, Copy)]
enum Script {
    Yes,
    No,
    YesToAnotherRequest,
    YesLongAgo,
    YesInTheFuture,
    Away,
}

struct Prompt<'a> {
    screen: &'a FakeScreen,
    script: Script,
    asked: AtomicU32,
}

impl TrustedPrompt for Prompt<'_> {
    fn ask(&self, what: &ConsentRequest) -> Answer<PromptAnswer> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let now = self.screen.now()?;
        match self.script {
            Script::Yes => Ok(PromptAnswer::new(true, what, now)),
            Script::No => Ok(PromptAnswer::new(false, what, now)),
            Script::YesToAnotherRequest => Ok(PromptAnswer::new(true, &request(9), now)),
            Script::YesLongAgo => {
                let before = fs_core_time::Ticks::since_boot(Duration::from_secs(1));
                Ok(PromptAnswer::new(true, what, (now.0, before)))
            }
            Script::YesInTheFuture => {
                let later = fs_core_time::Ticks::since_boot(Duration::from_secs(3600));
                Ok(PromptAnswer::new(true, what, (now.0, later)))
            }
            Script::Away => fs_core_os::away(fs_core_os::AwayReason::NoScreen),
        }
    }
}

/// A family part that has a trusted prompt: `consent_of` must never be called.
struct WithPrompt<'a> {
    screen: &'a FakeScreen,
    prompt: Prompt<'a>,
}

impl fs_core_os::sealed::Sealed for WithPrompt<'_> {}

impl ScreenPart for WithPrompt<'_> {
    fn ways(&self) -> Answer<ScreenWays> {
        self.screen.ways()
    }
    fn now(&self) -> Answer<(fs_core_time::BootId, fs_core_time::Ticks)> {
        self.screen.now()
    }
    fn trusted_prompt(&self, _call: &fs_core_os::PromptCall) -> Option<&dyn TrustedPrompt> {
        Some(&self.prompt)
    }
    fn can_take(&self, target: ScreenTarget) -> bool {
        target != ScreenTarget::Screen(ScreenId(1))
    }
    fn consent_of(&self, _request: &ConsentRequest) -> Answer<ConsentKind> {
        panic!("consent_of is not called when the family has a trusted prompt");
    }
}

fn screen() -> FakeScreen {
    FakeScreen::new(Ok(ScreenWays::new(true, true))).with_window(
        1,
        Window {
            facts: WindowFacts::new(
                WindowOwner::Foreign,
                WindowView::Clear,
                WindowGrab::OwnBuffer,
                None,
                WindowSize::new(2, 2).expect("size"),
            ),
            grey: 7,
        },
    )
}

fn run(script: Script) -> (Answer<fs_core_os::ConsentProof>, u32) {
    let screen = screen();
    screen.advance(Duration::from_secs(10));
    let part = WithPrompt {
        screen: &screen,
        prompt: Prompt {
            screen: &screen,
            script,
            asked: AtomicU32::new(0),
        },
    };
    let answer = ask_consent(&part, &request(1));
    (answer, part.prompt.asked.load(Ordering::SeqCst))
}

#[test]
fn a_fresh_yes_to_this_request_makes_a_proof_of_our_prompt() {
    let (answer, asked) = run(Script::Yes);
    assert_eq!(answer.expect("proof").kind(), ConsentKind::OurPrompt);
    assert_eq!(asked, 1);
}

#[test]
fn a_no_makes_no_proof() {
    assert_eq!(code(run(Script::No).0), "not-trusted");
}

#[test]
fn a_yes_to_another_request_makes_no_proof() {
    assert_eq!(code(run(Script::YesToAnotherRequest).0), "wrong-take");
}

#[test]
fn an_answer_older_than_its_bound_makes_no_proof() {
    assert_eq!(code(run(Script::YesLongAgo).0), "expired");
}

#[test]
fn an_answer_stamped_in_the_future_makes_no_proof() {
    assert_eq!(code(run(Script::YesInTheFuture).0), "expired");
}

#[test]
fn a_target_the_family_cannot_take_is_away_and_the_person_is_never_asked() {
    let screen = screen();
    let part = WithPrompt {
        screen: &screen,
        prompt: Prompt {
            screen: &screen,
            script: Script::Yes,
            asked: AtomicU32::new(0),
        },
    };
    let refused = ConsentRequest {
        target: ScreenTarget::Screen(ScreenId(1)),
        take: TAKE,
    };
    assert!(matches!(
        ask_consent(&part, &refused),
        Err(Refusal::Away(_))
    ));
    assert_eq!(part.prompt.asked.load(Ordering::SeqCst), 0);
}

#[test]
fn a_prompt_that_cannot_be_shown_is_away_and_never_a_yes() {
    assert!(matches!(run(Script::Away).0, Err(Refusal::Away(_))));
}

#[test]
fn the_answer_bound_is_short() {
    assert!(PROMPT_ANSWER_LIFETIME <= Duration::from_secs(10));
}

#[test]
fn the_digest_tells_requests_apart() {
    use fs_core_os::RequestDigest;
    let screen_request = ConsentRequest {
        target: ScreenTarget::Screen(ScreenId(1)),
        take: TAKE,
    };
    let window_request = request(1);
    let other_take = ConsentRequest {
        target: window_request.target,
        take: TakeId([2; 16]),
    };
    assert_eq!(
        RequestDigest::of(&window_request),
        RequestDigest::of(&request(1))
    );
    assert_ne!(
        RequestDigest::of(&window_request),
        RequestDigest::of(&screen_request)
    );
    assert_ne!(
        RequestDigest::of(&window_request),
        RequestDigest::of(&other_take)
    );
    assert_ne!(
        RequestDigest::of(&request(1)),
        RequestDigest::of(&request(2))
    );
}

#[test]
fn a_request_carries_no_text_a_program_could_put_into_the_prompt() {
    // The request is exactly the target and the take: adding a field breaks this construction, and the card says the prompt names the program
    // from the package identity (M3).
    let ConsentRequest { target: _, take: _ } = request(1);
}

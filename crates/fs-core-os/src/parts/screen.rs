//! The screen part: pixels of one window or one screen, only against a consent proof.
//!
//! Pattern: Template Method + Null Object - `grab` is the fixed procedure (ways, proof, window facts, pixels, picture); a family writes only
//! `ways`, `ask_consent`, `window_facts` and `pixels_of`. Every default answers `Away`, so a family without a screen way (android, ios, web)
//! is absent from the capability list. The part is SEALED: no other crate can hand the door a pretended screen.

use fs_core_time::{BootId, Ticks};

use super::screen_prompt::{PromptCall, TrustedPrompt, agreed_to};
use super::screen_proof::{ConsentProof, Spent};
use super::screen_values::{
    ConsentKind, Pixels, ScreenTarget, ScreenWays, TakeId, WindowFacts, WindowGrab, WindowId,
    WindowOwner, WindowView,
};
use super::screen_window::ProgramName;
use crate::away::{Answer, AwayReason, Refusal, RefusedReason, away};
use crate::sealed::Sealed;

/// What the person is asked to allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConsentRequest {
    /// The one target.
    pub target: ScreenTarget,
    /// The one take.
    pub take: TakeId,
}

/// The picture of one grab and the consent that allowed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenPicture {
    pixels: Pixels,
    target: ScreenTarget,
    consent: ConsentKind,
}

impl ScreenPicture {
    /// The pixels.
    #[must_use]
    pub const fn pixels(&self) -> &Pixels {
        &self.pixels
    }

    /// What was grabbed.
    #[must_use]
    pub const fn target(&self) -> ScreenTarget {
        self.target
    }

    /// The consent kind that allowed the grab (stored on the Screenshot).
    #[must_use]
    pub const fn consent(&self) -> ConsentKind {
        self.consent
    }
}

/// Screen grabs of a family.
pub trait ScreenPart: Sealed + Send + Sync {
    /// The ways this family offers; `Away` means the take command is absent.
    ///
    /// # Errors
    /// `Away(no-screen)` where the family has no way.
    fn ways(&self) -> Answer<ScreenWays> {
        away(AwayReason::NoScreen)
    }

    /// The boot clock the proof's expiry is read against.
    ///
    /// # Errors
    /// `Away` where the family has no screen way.
    fn now(&self) -> Answer<(BootId, Ticks)> {
        away(AwayReason::NoScreen)
    }

    /// Can this family take THIS target at all (a window or a screen it can name)? Asked by [`ask_consent`] right after the ways and BEFORE
    /// any prompt, so the person is never asked for a target the family then refuses. `false` answers `Away(no-screen)`.
    fn can_take(&self, _target: ScreenTarget) -> bool {
        true
    }

    /// The trusted prompt of this family, if it has one (Windows: our prompt). When it is `Some`, [`ask_consent`] asks it itself, checks that the
    /// answer is a fresh "yes" to exactly this request and makes the proof of kind `OurPrompt`; `consent_of` is then not called. The host's
    /// composition root hands the prompt to the family part; only this crate can make the [`PromptCall`] token, so only `ask_consent` can take the prompt out again.
    fn trusted_prompt(&self, _call: &PromptCall) -> Option<&dyn TrustedPrompt> {
        None
    }

    /// Asks the person (our prompt or the system's dialog) and answers only WHICH consent was given; the contract makes the proof from it
    /// (see [`ask_consent`]), so a family never holds a way to make a proof by itself.
    ///
    /// # Errors
    /// `Away` without a way, `Refused(not-trusted)` when the person says no.
    fn consent_of(&self, _request: &ConsentRequest) -> Answer<ConsentKind> {
        away(AwayReason::NoScreen)
    }

    /// The OUR window of one program (the newest if several are open): the lookup `take.window` waits on. It never answers a foreign
    /// window. The part does not wait: the caller polls, and asks the person only after a window was found.
    ///
    /// # Errors
    /// `Away` without a way, `Refused(gone)` while no window of that program is open.
    fn window_of(&self, _program: &ProgramName) -> Answer<WindowId> {
        away(AwayReason::NoScreen)
    }

    /// What the OS knows about one window (never a title).
    ///
    /// # Errors
    /// `Away` without a way, `Refused(gone)` for an unknown window.
    fn window_facts(&self, _window: WindowId) -> Answer<WindowFacts> {
        away(AwayReason::NoScreen)
    }

    /// The pixels of the one target a spent proof names. Called by [`grab`] only. The family re-reads the window right here (the id may be
    /// reused, a new cover may have come between the two looks of `grab`) and refuses what no longer holds.
    ///
    /// # Errors
    /// `Away` without a way, a refusal the way names.
    fn pixels_of(&self, _spent: &Spent) -> Answer<Pixels> {
        away(AwayReason::NoScreen)
    }
}

/// Asks the person through the family and makes the proof: the only place a proof is made, so no family and no other crate can mint one.
///
/// # Errors
/// `Away` without a way, `Refused(not-trusted)` when the person says no, `Refused(wrong-target)` for an own-window consent on a screen.
pub fn ask_consent(
    part: &(impl ScreenPart + ?Sized),
    request: &ConsentRequest,
) -> Answer<ConsentProof> {
    offered(part.ways()?, request.target)?;
    if !part.can_take(request.target) {
        return away(AwayReason::NoScreen);
    }
    let kind = if let Some(prompt) = part.trusted_prompt(&PromptCall::new()) {
        agreed_to(prompt, request, &part.now()?)?;
        ConsentKind::OurPrompt
    } else {
        part.consent_of(request)?
    };
    if kind == ConsentKind::OwnWindow && matches!(request.target, ScreenTarget::Screen(_)) {
        return Err(Refusal::Refused(RefusedReason::WrongTarget));
    }
    Ok(ConsentProof::new(
        request.target,
        kind,
        request.take,
        part.now()?,
    ))
}

fn offered(ways: ScreenWays, target: ScreenTarget) -> Answer<()> {
    let yes = match target {
        ScreenTarget::Window(_) => ways.window,
        ScreenTarget::Screen(_) => ways.screen,
    };
    if yes {
        Ok(())
    } else {
        away(AwayReason::NoScreen)
    }
}

fn window_holds(part: &(impl ScreenPart + ?Sized), spent: &Spent) -> Answer<Option<WindowFacts>> {
    let ScreenTarget::Window(window) = spent.target() else {
        return Ok(None);
    };
    let facts = part.window_facts(window)?;
    if spent.kind() == ConsentKind::OwnWindow && facts.owner() != WindowOwner::Ours {
        return Err(Refusal::Refused(RefusedReason::NotOurWindow));
    }
    if facts.view() == WindowView::Minimized {
        return Err(Refusal::Refused(RefusedReason::Minimized));
    }
    if facts.view() == WindowView::Covered && facts.grab() != WindowGrab::OwnBuffer {
        return Err(Refusal::Refused(RefusedReason::Covered));
    }
    Ok(Some(facts))
}

/// The id may be reused between the two looks: the owner, the program and the size must be the same, else the window is gone.
fn same_window(before: Option<WindowFacts>, after: Option<WindowFacts>) -> Answer<()> {
    match (before, after) {
        (Some(first), Some(second))
            if first.owner() != second.owner()
                || first.program() != second.program()
                || first.size() != second.size() =>
        {
            Err(Refusal::Refused(RefusedReason::Gone))
        }
        _ => Ok(()),
    }
}

/// Spends the proof and grabs: no pixels without a proof, none for another take, none after the bound (read on the family's own clock),
/// none of a window that is not ours under own-window consent, minimized, or covered where the way cannot read the window's own buffer.
/// The window is looked at before and again after the pixels. This is a function of the contract, not a method: a family cannot override it.
///
/// # Errors
/// The refusal of the first failing check, `Away` without a way.
pub fn grab(
    part: &(impl ScreenPart + ?Sized),
    proof: ConsentProof,
    take: &TakeId,
) -> Answer<ScreenPicture> {
    offered(part.ways()?, proof.target())?;
    let spent = proof.spend(take, &part.now()?).map_err(Refusal::Refused)?;
    if spent.kind() == ConsentKind::OwnWindow && matches!(spent.target(), ScreenTarget::Screen(_)) {
        return Err(Refusal::Refused(RefusedReason::WrongTarget));
    }
    let before = window_holds(part, &spent)?;
    let pixels = part.pixels_of(&spent)?;
    same_window(before, window_holds(part, &spent)?)?;
    Ok(ScreenPicture {
        pixels,
        target: spent.target(),
        consent: spent.kind(),
    })
}

//! The screen part: pixels of one window or one screen, only against a consent proof.
//!
//! Pattern: Template Method + Null Object - `grab` is the fixed procedure (ways, proof, window facts, pixels, picture); a family writes only
//! `ways`, `ask_consent`, `window_facts` and `pixels_of`. Every default answers `Away`, so a family without a screen way (android, ios, web)
//! is absent from the capability list. The part is SEALED: no other crate can hand the door a pretended screen.

use fs_core_time::{BootId, Ticks};

use super::screen_proof::{ConsentProof, Spent};
use super::screen_values::{
    ConsentKind, Pixels, ScreenTarget, ScreenWays, TakeId, WindowFacts, WindowGrab, WindowId,
    WindowOwner, WindowView,
};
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
pub trait ScreenPart: Sealed {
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

    /// Asks the person (our prompt or the system's dialog) and makes the proof; the only place a proof is made.
    ///
    /// # Errors
    /// `Away` without a way, `Refused(not-trusted)` when the person says no.
    fn ask_consent(&self, _request: ConsentRequest) -> Answer<ConsentProof> {
        away(AwayReason::NoScreen)
    }

    /// What the OS knows about one window (never a title).
    ///
    /// # Errors
    /// `Away` without a way, `Refused(gone)` for an unknown window.
    fn window_facts(&self, _window: WindowId) -> Answer<WindowFacts> {
        away(AwayReason::NoScreen)
    }

    /// The pixels of the one target a spent proof names. Called by `grab` only.
    ///
    /// # Errors
    /// `Away` without a way, a refusal the way names.
    fn pixels_of(&self, _spent: &Spent) -> Answer<Pixels> {
        away(AwayReason::NoScreen)
    }

    /// Spends the proof and grabs: no pixels without a proof, none for another take, none after the bound, none of a window that is not
    /// ours under own-window consent, minimized, or covered where the way cannot read the window's own buffer.
    ///
    /// # Errors
    /// The refusal of the first failing check, `Away` without a way.
    fn grab(&self, proof: ConsentProof, take: &TakeId) -> Answer<ScreenPicture> {
        let ways = self.ways()?;
        let target = proof.target();
        let offered = match target {
            ScreenTarget::Window(_) => ways.window,
            ScreenTarget::Screen(_) => ways.screen,
        };
        if !offered {
            return away(AwayReason::NoScreen);
        }
        let spent = proof.spend(take, &self.now()?).map_err(Refusal::Refused)?;
        if let ScreenTarget::Window(window) = target {
            let facts = self.window_facts(window)?;
            if spent.kind() == ConsentKind::OwnWindow && facts.owner != WindowOwner::Ours {
                return Err(Refusal::Refused(RefusedReason::NotOurWindow));
            }
            if facts.view == WindowView::Minimized {
                return Err(Refusal::Refused(RefusedReason::Minimized));
            }
            if facts.view == WindowView::Covered && facts.grab != WindowGrab::OwnBuffer {
                return Err(Refusal::Refused(RefusedReason::Covered));
            }
        }
        let pixels = self.pixels_of(&spent)?;
        Ok(ScreenPicture {
            pixels,
            target: spent.target(),
            consent: spent.kind(),
        })
    }
}

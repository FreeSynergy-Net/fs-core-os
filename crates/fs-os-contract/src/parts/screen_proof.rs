//! The consent proof: the only way to pixels.
//!
//! Pattern: Capability token (typestate) - made only by `ask_consent` of the contract (`ConsentProof::new` is crate-private: a `compile_fail` row proves it), names ONE target, ONE take and the consent kind, expires after a fixed short bound, is not `Clone`, not `Copy`, not
//! serializable and is CONSUMED by the grab, so a replay or a hand-over to another run cannot happen.

use std::time::Duration;

use fs_core_time::{BootId, Ticks};

use super::screen_values::{ConsentKind, ScreenTarget, TakeId};
use crate::away::RefusedReason;

/// How long a proof lives after it was made; fixed, never chosen by the caller.
pub const CONSENT_LIFETIME: Duration = Duration::from_secs(30);

/// The permission to grab ONE target in ONE take.
#[must_use = "a proof is made to be spent by one grab"]
pub struct ConsentProof {
    target: ScreenTarget,
    kind: ConsentKind,
    take: TakeId,
    boot: BootId,
    until: Ticks,
}

impl std::fmt::Debug for ConsentProof {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "ConsentProof({}, spent once)", self.kind.code())
    }
}

/// A proof that was checked and used up: the only thing a family's `pixels_of` receives.
#[derive(Debug)]
pub struct Spent {
    target: ScreenTarget,
    kind: ConsentKind,
}

impl Spent {
    /// The one target the proof named.
    #[must_use]
    pub const fn target(&self) -> ScreenTarget {
        self.target
    }

    /// The consent kind the proof carried.
    #[must_use]
    pub const fn kind(&self) -> ConsentKind {
        self.kind
    }
}

impl ConsentProof {
    /// Made by [`ask_consent`](super::ask_consent) only; a crate outside this one cannot make a proof:
    /// ```compile_fail,E0624
    /// fn forge(now: (fs_core_time::BootId, fs_core_time::Ticks)) -> fs_os_contract::ConsentProof {
    ///     fs_os_contract::ConsentProof::new(
    ///         fs_os_contract::ScreenTarget::Screen(fs_os_contract::ScreenId(0)),
    ///         fs_os_contract::ConsentKind::OurPrompt,
    ///         fs_os_contract::TakeId([0; 16]),
    ///         now,
    ///     )
    /// }
    /// ```
    pub(crate) fn new(
        target: ScreenTarget,
        kind: ConsentKind,
        take: TakeId,
        now: (BootId, Ticks),
    ) -> Self {
        let until = now.1.checked_add(CONSENT_LIFETIME).unwrap_or(now.1);
        Self {
            target,
            kind,
            take,
            boot: now.0,
            until,
        }
    }

    /// The target the proof names.
    #[must_use]
    pub const fn target(&self) -> ScreenTarget {
        self.target
    }

    /// The consent kind.
    #[must_use]
    pub const fn kind(&self) -> ConsentKind {
        self.kind
    }

    /// Checks the take, the boot and the expiry, and uses the proof up.
    ///
    /// # Errors
    /// `WrongTake` for another run, `Expired` after the bound or when the boot differs.
    pub fn spend(self, take: &TakeId, now: &(BootId, Ticks)) -> Result<Spent, RefusedReason> {
        if self.take != *take {
            return Err(RefusedReason::WrongTake);
        }
        if self.boot != now.0 || now.1 > self.until {
            return Err(RefusedReason::Expired);
        }
        Ok(Spent {
            target: self.target,
            kind: self.kind,
        })
    }
}

//! The trusted prompt: the one port through which a person says yes or no to a take.
//!
//! Pattern: Port (Hexagonal) + Capability by wiring - the port is NOT sealed (the compositor of the host implements it from outside); the
//! trust sits in the WIRING: only the host's composition root hands an implementation to a family's screen part, and no node method gives
//! it out again, so no program has a path to the prompt. `ask_consent` asks it, checks that the answer belongs to THIS request and is fresh,
//! and only then makes the proof.
//!
//! The text of the prompt is the port's business and it holds a rule: the program's name in it is resolved by the trusted layer from the
//! package identity of the asker, never taken from text the program gives (a [`ConsentRequest`] carries none, a row proves it).

use std::time::Duration;

use fs_core_time::{BootId, Ticks};
use sha2::{Digest as _, Sha256};

use super::screen::ConsentRequest;
use super::screen_values::ScreenTarget;
use crate::away::Answer;

/// How old an answer may be when `ask_consent` reads it: an answer that waited longer is a "no". Fixed, never chosen by the caller.
pub const PROMPT_ANSWER_LIFETIME: Duration = Duration::from_secs(5);

/// The SHA-256 of the canonical bytes of one request: it ties an answer to the one request it answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestDigest([u8; 32]);

impl RequestDigest {
    /// The digest of a request: a tag and the id of the target, then the 16 bytes of the take.
    #[must_use]
    pub fn of(request: &ConsentRequest) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(b"fs-core-os/consent-request/1");
        match request.target {
            ScreenTarget::Window(window) => {
                hasher.update([1]);
                hasher.update(window.0.to_be_bytes());
            }
            ScreenTarget::Screen(screen) => {
                hasher.update([2]);
                hasher.update(screen.0.to_be_bytes());
            }
        }
        hasher.update(request.take.0);
        Self(hasher.finalize().into())
    }
}

/// The token `ScreenPart::trusted_prompt` asks for: only this crate can make one, so only `ask_consent` can take the prompt out of a screen
/// part. A family implements the method (it receives the token and ignores it); no other code that holds a screen part can call it.
/// The wall against a screen part that WRAPS a real one and hands the token on to it is the check of the tool that only the `fs-os-*`
/// families implement `ScreenPart` (the trait is sealed):
/// ```compile_fail,E0624
/// fn take(part: &impl fs_core_os::ScreenPart) {
///     let _ = part.trusted_prompt(&fs_core_os::PromptCall::new());
/// }
/// ```
#[derive(Debug)]
pub struct PromptCall(());

impl PromptCall {
    pub(crate) const fn new() -> Self {
        Self(())
    }
}

/// What the person said to ONE request: yes or no, which request it was, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptAnswer {
    agreed: bool,
    request: RequestDigest,
    answered_at: (BootId, Ticks),
}

impl PromptAnswer {
    /// An answer to `request`, given at `answered_at` on the family's own clock. Public on purpose and harmless: an answer alone makes no proof;
    /// `ask_consent` reads it only from the prompt the host wired, checks its digest and age, and a program has no path to that prompt.
    #[must_use]
    pub fn new(agreed: bool, request: &ConsentRequest, answered_at: (BootId, Ticks)) -> Self {
        Self {
            agreed,
            request: RequestDigest::of(request),
            answered_at,
        }
    }
}

/// The prompt the person answers. The implementation lives in the trusted layer of the host (the compositor, the shell), never in a program.
pub trait TrustedPrompt: Send + Sync {
    /// Shows `what` to the person and waits for the answer. The text names the asking program as the trusted layer resolves it from the
    /// package identity, never a name the program gives.
    ///
    /// # Errors
    /// `Away` where no prompt can be shown; no answer in time is `Ok` with `agreed = false` or an error, never a "yes".
    fn ask(&self, what: &ConsentRequest) -> Answer<PromptAnswer>;
}

/// Asks the prompt and reads the answer: `Ok(())` only for a fresh "yes" to exactly this request.
///
/// # Errors
/// `Refused(not-trusted)` for a "no", `Refused(wrong-take)` when the answer belongs to another request, `Refused(expired)` when it is older
/// than [`PROMPT_ANSWER_LIFETIME`], from another boot or from the future.
pub(super) fn agreed_to(
    prompt: &(impl TrustedPrompt + ?Sized),
    request: &ConsentRequest,
    now: &(BootId, Ticks),
) -> Answer<()> {
    use crate::away::{Refusal, RefusedReason};
    let answer = prompt.ask(request)?;
    if answer.request != RequestDigest::of(request) {
        return Err(Refusal::Refused(RefusedReason::WrongTake));
    }
    let until = answer
        .answered_at
        .1
        .checked_add(PROMPT_ANSWER_LIFETIME)
        .unwrap_or(answer.answered_at.1);
    if answer.answered_at.0 != now.0 || answer.answered_at.1 > now.1 || now.1 > until {
        return Err(Refusal::Refused(RefusedReason::Expired));
    }
    if answer.agreed {
        Ok(())
    } else {
        Err(Refusal::Refused(RefusedReason::NotTrusted))
    }
}

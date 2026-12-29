//! Why a plan file is refused.
//!
//! Pattern: Value Object (a closed list of reasons; the helper answers outward with one equal refusal, this is for its own log).

/// Why a plan file is refused. The helper answers outward with ONE equal refusal; this is for its own log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlanRefusal {
    /// More than [`MAX_PLAN_BYTES`](super::plan::MAX_PLAN_BYTES).
    TooBig,
    /// Not UTF-8 text.
    NotText,
    /// Not TOML (a duplicate key is also this).
    NotToml,
    /// The `format` key is missing or not [`PLAN_FORMAT`](super::plan::PLAN_FORMAT).
    Format,
    /// A key that the grammar does not name (at the top or inside a step).
    UnknownKey,
    /// A key the plan or its kind needs is missing (names the key).
    Missing(&'static str),
    /// A key has the wrong type or a value its typed parse refuses (names the key).
    Bad(&'static str),
    /// A field that does not belong to the kind of its step (`version` on a remove, for example).
    NotForKind,
    /// A `kind` or `system` word outside the closed lists.
    UnknownWord,
    /// No step at all.
    NoSteps,
    /// More than [`MAX_STEPS`](super::plan::MAX_STEPS).
    TooManySteps,
}

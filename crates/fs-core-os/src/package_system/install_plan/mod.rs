//! The install plan: what the person approved for ONE elevation, as a file of typed steps. The privilege boundary carries only the
//! [`PlanId`](crate::PlanId) of its signed bytes; the install helper (the only root code) loads the plan by that id, parses it HERE, and builds
//! every root command itself from compiled words. There is no argument list and no free text in a plan: every field is a typed value.
//!
//! Pattern: Value Object (the plan and its steps) + Specification (the closed grammar of the file: unknown key, unknown kind, a field that
//! does not belong to its kind, a duplicate, a size over the limit - the whole plan is refused, nothing is half read).
//!
//! The id is NOT in the file (a hash cannot contain itself): it is `PlanId::of_plan` over the exact signed bytes. The `nonce` makes two
//! plans of the same content two plans; the `boot` id and the `expires` ticks bind it to one boot and a short time.

mod plan;
mod refusal;
#[cfg(test)]
mod tests;
mod values;

pub use plan::{InstallPlan, MAX_PLAN_BYTES, MAX_STEPS, PLAN_FORMAT, PlanStep};
pub use refusal::PlanRefusal;
pub use values::{PlanNonce, PlanSystem, STAGED_NAME_MAX, StagedName};

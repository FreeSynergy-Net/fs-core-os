//! The plan itself: its steps, the parse of the verified bytes and the canonical bytes.
//!
//! Pattern: Specification (the closed grammar of the file: the first fault refuses the whole plan).

use std::fmt::Write as _;
use std::time::Duration;

use fs_core_time::{BootId, Ticks};

use crate::peer_facts::UserId;
use fs_core_value::{CheckedName as _, Digest, PackageName, Version};

use super::refusal::PlanRefusal;
use super::values::{PlanNonce, PlanSystem, StagedName};

/// The `format` word of the file; any other value is refused.
pub const PLAN_FORMAT: &str = "fs-install-plan/2";
/// The most bytes of one plan file.
pub const MAX_PLAN_BYTES: usize = 64 * 1024;
/// The most steps of one plan.
pub const MAX_STEPS: usize = 32;

/// ONE step of a plan. Every field is a typed value; the helper builds the root command of the step from compiled words.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlanStep {
    /// Install the staged file: its digest is the one the person approved, measured again through an open handle by the helper.
    Install {
        /// The package system.
        system: PlanSystem,
        /// The package the file must be (read from its own header and compared).
        name: PackageName,
        /// The version the file must be.
        version: Version,
        /// The SHA-256 of the staged file.
        digest: Digest,
        /// The size of the staged file in bytes: the helper checks it on the open handle and with a free-space check before it copies.
        size: u64,
        /// The file inside the private staging folder.
        staged: StagedName,
    },
    /// Remove an installed package.
    Remove {
        /// The package system.
        system: PlanSystem,
        /// The package.
        name: PackageName,
    },
}

/// One install plan: a nonce, the boot it is for, the time it holds until, and its steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallPlan {
    nonce: PlanNonce,
    user: UserId,
    boot: BootId,
    expires: Ticks,
    steps: Vec<PlanStep>,
}

impl InstallPlan {
    /// The plan of `steps`.
    ///
    /// # Errors
    /// `NoSteps` or `TooManySteps`.
    pub fn new(
        nonce: PlanNonce,
        user: UserId,
        boot: BootId,
        expires: Ticks,
        steps: Vec<PlanStep>,
    ) -> Result<Self, PlanRefusal> {
        if steps.is_empty() {
            return Err(PlanRefusal::NoSteps);
        }
        if steps.len() > MAX_STEPS {
            return Err(PlanRefusal::TooManySteps);
        }
        Ok(Self {
            nonce,
            user,
            boot,
            expires,
            steps,
        })
    }

    /// The user the plan is for: the helper refuses a plan whose user is not the person the prompt names.
    #[must_use]
    pub const fn user(&self) -> &UserId {
        &self.user
    }

    /// The nonce.
    #[must_use]
    pub const fn nonce(&self) -> &PlanNonce {
        &self.nonce
    }

    /// The boot this plan is for: the helper refuses a plan of another boot.
    #[must_use]
    pub const fn boot(&self) -> &BootId {
        &self.boot
    }

    /// The boot-clock ticks the plan holds until.
    #[must_use]
    pub const fn expires(&self) -> Ticks {
        self.expires
    }

    /// The steps, in order.
    #[must_use]
    pub fn steps(&self) -> &[PlanStep] {
        &self.steps
    }

    /// The canonical bytes of this plan (fixed key order); the person's UI signs these and the id is `PlanId::of_plan` over them.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut text = String::new();
        let _ = writeln!(text, "format = \"{PLAN_FORMAT}\"");
        let _ = writeln!(text, "nonce = \"{}\"", self.nonce.to_hex());
        let _ = writeln!(text, "user = \"{}\"", self.user.to_text());
        let _ = writeln!(text, "boot = \"{}\"", self.boot.as_str());
        let _ = writeln!(text, "expires = {}", self.expires.elapsed().as_secs());
        for step in &self.steps {
            text.push_str("\n[[step]]\n");
            match step {
                PlanStep::Install {
                    system,
                    name,
                    version,
                    digest,
                    size,
                    staged,
                } => {
                    let _ = writeln!(text, "kind = \"install\"");
                    let _ = writeln!(text, "system = \"{}\"", system.word());
                    let _ = writeln!(text, "name = \"{name}\"");
                    let _ = writeln!(text, "version = \"{version}\"");
                    let _ = writeln!(text, "digest = \"{digest}\"");
                    let _ = writeln!(text, "size = {size}");
                    let _ = writeln!(text, "staged = \"{}\"", staged.as_str());
                }
                PlanStep::Remove { system, name } => {
                    let _ = writeln!(text, "kind = \"remove\"");
                    let _ = writeln!(text, "system = \"{}\"", system.word());
                    let _ = writeln!(text, "name = \"{name}\"");
                }
            }
        }
        text.into_bytes()
    }

    /// Reads a plan from the VERIFIED bytes of a signed plan file. The bytes need not be canonical, but every key, kind, system and value is
    /// checked against the closed grammar; the first fault refuses the whole plan.
    ///
    /// # Errors
    /// A [`PlanRefusal`] naming the first fault.
    pub fn parse(bytes: &[u8]) -> Result<Self, PlanRefusal> {
        if bytes.len() > MAX_PLAN_BYTES {
            return Err(PlanRefusal::TooBig);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| PlanRefusal::NotText)?;
        let table: toml::Table = text.parse().map_err(|_| PlanRefusal::NotToml)?;
        if table.keys().any(|key| {
            !matches!(
                key.as_str(),
                "format" | "nonce" | "user" | "boot" | "expires" | "step"
            )
        }) {
            return Err(PlanRefusal::UnknownKey);
        }
        if text_of(&table, "format") != Ok(PLAN_FORMAT) {
            return Err(PlanRefusal::Format);
        }
        let nonce =
            PlanNonce::from_hex(text_of(&table, "nonce")?).ok_or(PlanRefusal::Bad("nonce"))?;
        let user = UserId::from_text(text_of(&table, "user")?).ok_or(PlanRefusal::Bad("user"))?;
        let boot = BootId::parse(text_of(&table, "boot")?).map_err(|_| PlanRefusal::Bad("boot"))?;
        let seconds = table
            .get("expires")
            .ok_or(PlanRefusal::Missing("expires"))?
            .as_integer()
            .and_then(|n| u64::try_from(n).ok())
            .ok_or(PlanRefusal::Bad("expires"))?;
        let expires = Ticks::since_boot(Duration::from_secs(seconds));
        let list = table
            .get("step")
            .ok_or(PlanRefusal::NoSteps)?
            .as_array()
            .ok_or(PlanRefusal::Bad("step"))?;
        if list.len() > MAX_STEPS {
            return Err(PlanRefusal::TooManySteps);
        }
        let steps = list
            .iter()
            .map(|entry| {
                entry
                    .as_table()
                    .ok_or(PlanRefusal::Bad("step"))
                    .and_then(parse_step)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(nonce, user, boot, expires, steps)
    }
}

/// The text value of `key` of `table`.
fn text_of<'a>(table: &'a toml::Table, key: &'static str) -> Result<&'a str, PlanRefusal> {
    table
        .get(key)
        .ok_or(PlanRefusal::Missing(key))?
        .as_str()
        .ok_or(PlanRefusal::Bad(key))
}

/// One `[[step]]`: the keys of its kind and no other.
fn parse_step(step: &toml::Table) -> Result<PlanStep, PlanRefusal> {
    const ALL: [&str; 7] = [
        "kind", "system", "name", "version", "digest", "size", "staged",
    ];
    if step.keys().any(|key| !ALL.contains(&key.as_str())) {
        return Err(PlanRefusal::UnknownKey);
    }
    let system = PlanSystem::parse(text_of(step, "system")?).ok_or(PlanRefusal::UnknownWord)?;
    let name = PackageName::parse(text_of(step, "name")?).map_err(|_| PlanRefusal::Bad("name"))?;
    match text_of(step, "kind")? {
        "install" => Ok(PlanStep::Install {
            system,
            name,
            version: Version::parse(text_of(step, "version")?)
                .map_err(|_| PlanRefusal::Bad("version"))?,
            digest: Digest::parse(text_of(step, "digest")?)
                .map_err(|_| PlanRefusal::Bad("digest"))?,
            size: step
                .get("size")
                .ok_or(PlanRefusal::Missing("size"))?
                .as_integer()
                .and_then(|n| u64::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or(PlanRefusal::Bad("size"))?,
            staged: StagedName::parse(text_of(step, "staged")?)
                .ok_or(PlanRefusal::Bad("staged"))?,
        }),
        "remove" => {
            if ["version", "digest", "size", "staged"]
                .iter()
                .any(|key| step.contains_key(*key))
            {
                return Err(PlanRefusal::NotForKind);
            }
            Ok(PlanStep::Remove { system, name })
        }
        _ => Err(PlanRefusal::UnknownWord),
    }
}

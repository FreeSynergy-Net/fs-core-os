//! The install plan: what the person approved for ONE elevation, as a file of typed steps. The privilege boundary carries only the
//! [`PlanId`](crate::PlanId) of its signed bytes; the install helper (the only root code) loads the plan by that id, parses it HERE, and builds
//! every root command itself from compiled words. There is no argument list and no free text in a plan: every field is a typed value.
//!
//! Pattern: Value Object (the plan and its steps) + Specification (the closed grammar of the file: unknown key, unknown kind, a field that
//! does not belong to its kind, a duplicate, a size over the limit - the whole plan is refused, nothing is half read).
//!
//! The id is NOT in the file (a hash cannot contain itself): it is `PlanId::of_plan` over the exact signed bytes. The `nonce` makes two
//! plans of the same content two plans; the `boot` id and the `expires` ticks bind it to one boot and a short time.

use std::fmt::Write as _;
use std::time::Duration;

use fs_core_time::{BootId, Ticks};
use fs_core_value::{CheckedName as _, Digest, PackageName, Version};

/// The `format` word of the file; any other value is refused.
pub const PLAN_FORMAT: &str = "fs-install-plan/1";
/// The most bytes of one plan file.
pub const MAX_PLAN_BYTES: usize = 64 * 1024;
/// The most steps of one plan.
pub const MAX_STEPS: usize = 32;
/// The longest staged file name, in bytes.
pub const STAGED_NAME_MAX: usize = 128;

/// Why a plan file is refused. The helper answers outward with ONE equal refusal; this is for its own log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlanRefusal {
    /// More than [`MAX_PLAN_BYTES`].
    TooBig,
    /// Not UTF-8 text.
    NotText,
    /// Not TOML (a duplicate key is also this).
    NotToml,
    /// The `format` key is missing or not [`PLAN_FORMAT`].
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
    /// More than [`MAX_STEPS`].
    TooManySteps,
}

/// The package system a step is for. A closed set: the first tag knows `rpm` only (`deb` verifies no signature at root; it comes later
/// with its own rows).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PlanSystem {
    /// `rpm` with `dnf5`.
    Rpm,
}

impl PlanSystem {
    /// The word in the file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Rpm => "rpm",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "rpm" => Some(Self::Rpm),
            _ => None,
        }
    }
}

/// 128 random bits that make a plan unique: the helper writes a used nonce into its root-owned ledger BEFORE it runs anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlanNonce([u8; 16]);

impl PlanNonce {
    /// The nonce of these bytes (the plan writer takes them from the system's random source).
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// The bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 16] {
        &self.0
    }

    /// Exactly 32 lower-case hex characters; anything else is `None`.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        if text.len() != 32 {
            return None;
        }
        let mut out = [0_u8; 16];
        for (slot, pair) in out.iter_mut().zip(text.as_bytes().chunks(2)) {
            let nibble = |b: u8| match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                _ => None,
            };
            *slot = nibble(pair[0])? << 4 | nibble(pair[1])?;
        }
        Some(Self(out))
    }

    /// The 32 lower-case hex characters.
    #[must_use]
    pub fn to_hex(&self) -> String {
        self.0.iter().fold(String::with_capacity(32), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
    }
}

/// The name of a file inside the private staging folder: a plain NAME, never a path. `A-Za-z0-9 . _ + -`, 1 to [`STAGED_NAME_MAX`] bytes,
/// not starting with `.` or `-`, no `..`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StagedName(String);

impl StagedName {
    /// Parses once at the edge.
    ///
    /// # Errors
    /// `None` for an empty, too long or otherwise not plain name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-');
        let ok = !text.is_empty()
            && text.len() <= STAGED_NAME_MAX
            && !text.starts_with(['.', '-'])
            && !text.contains("..")
            && text.bytes().all(plain);
        ok.then(|| Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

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
            boot,
            expires,
            steps,
        })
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
                    staged,
                } => {
                    let _ = writeln!(text, "kind = \"install\"");
                    let _ = writeln!(text, "system = \"{}\"", system.word());
                    let _ = writeln!(text, "name = \"{name}\"");
                    let _ = writeln!(text, "version = \"{version}\"");
                    let _ = writeln!(text, "digest = \"{digest}\"");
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
        if table
            .keys()
            .any(|key| !matches!(key.as_str(), "format" | "nonce" | "boot" | "expires" | "step"))
        {
            return Err(PlanRefusal::UnknownKey);
        }
        if text_of(&table, "format") != Ok(PLAN_FORMAT) {
            return Err(PlanRefusal::Format);
        }
        let nonce = PlanNonce::from_hex(text_of(&table, "nonce")?).ok_or(PlanRefusal::Bad("nonce"))?;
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
            .map(|entry| entry.as_table().ok_or(PlanRefusal::Bad("step")).and_then(parse_step))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(nonce, boot, expires, steps)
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
    const ALL: [&str; 6] = ["kind", "system", "name", "version", "digest", "staged"];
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
            staged: StagedName::parse(text_of(step, "staged")?)
                .ok_or(PlanRefusal::Bad("staged"))?,
        }),
        "remove" => {
            if ["version", "digest", "staged"]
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

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

    fn plan_text(step: &str) -> String {
        format!(
            "format = \"fs-install-plan/1\"\nnonce = \"000102030405060708090a0b0c0d0e0f\"\nboot = \"boot1\"\nexpires = 600\n\n[[step]]\n{step}"
        )
    }

    const INSTALL: &str = "kind = \"install\"\nsystem = \"rpm\"\nname = \"htop\"\nversion = \"3.3.0\"\ndigest = \"00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\"\nstaged = \"htop-3.3.0.rpm\"\n";

    fn refused(text: &str) -> PlanRefusal {
        InstallPlan::parse(text.as_bytes()).expect_err("must be refused")
    }

    #[test]
    fn an_install_and_a_remove_read_and_write_back_the_same() {
        let text = format!(
            "{}\n[[step]]\nkind = \"remove\"\nsystem = \"rpm\"\nname = \"nano\"\n",
            plan_text(INSTALL)
        );
        let plan = InstallPlan::parse(text.as_bytes()).expect("a plan");
        assert_eq!(plan.steps().len(), 2);
        assert_eq!(plan.boot().as_str(), "boot1");
        assert_eq!(plan.expires().elapsed().as_secs(), 600);
        assert_eq!(InstallPlan::parse(&plan.to_bytes()), Ok(plan));
        assert!(DIGEST.len() == 64);
    }

    #[test]
    fn an_unknown_key_kind_or_system_refuses_the_whole_plan() {
        assert_eq!(refused(&plan_text(&format!("{INSTALL}flag = \"-y\"\n"))), PlanRefusal::UnknownKey);
        assert_eq!(refused(&plan_text(&INSTALL.replace("install", "purge"))), PlanRefusal::UnknownWord);
        assert_eq!(refused(&plan_text(&INSTALL.replace("rpm\"\nname", "deb\"\nname"))), PlanRefusal::UnknownWord);
        assert_eq!(refused(&format!("{}extra = 1\n", plan_text(INSTALL))), PlanRefusal::UnknownKey);
    }

    #[test]
    fn a_field_of_another_kind_is_refused() {
        let remove = "kind = \"remove\"\nsystem = \"rpm\"\nname = \"nano\"\nversion = \"1.0.0\"\n";
        assert_eq!(refused(&plan_text(remove)), PlanRefusal::NotForKind);
    }

    #[test]
    fn a_name_outside_the_grammar_is_refused() {
        for bad in ["-rf", "../x", "a b", "", "a/b"] {
            let step = INSTALL.replace("name = \"htop\"", &format!("name = \"{bad}\""));
            assert_eq!(refused(&plan_text(&step)), PlanRefusal::Bad("name"), "{bad:?}");
        }
        let long = "a".repeat(300);
        let step = INSTALL.replace("name = \"htop\"", &format!("name = \"{long}\""));
        assert_eq!(refused(&plan_text(&step)), PlanRefusal::Bad("name"));
    }

    #[test]
    fn a_staged_name_is_a_name_never_a_path() {
        for bad in ["/etc/passwd", "../x.rpm", "a/b.rpm", ".hidden", "-x.rpm", "a..b", ""] {
            let step = INSTALL.replace("htop-3.3.0.rpm", bad);
            assert_eq!(refused(&plan_text(&step)), PlanRefusal::Bad("staged"), "{bad:?}");
        }
    }

    #[test]
    fn a_wrong_format_a_duplicate_key_and_no_steps_are_refused() {
        assert_eq!(refused(&plan_text(INSTALL).replace("plan/1", "plan/2")), PlanRefusal::Format);
        assert_eq!(refused(&format!("{}nonce = \"x\"\n", plan_text(INSTALL))), PlanRefusal::NotToml);
        assert_eq!(
            refused("format = \"fs-install-plan/1\"\nnonce = \"000102030405060708090a0b0c0d0e0f\"\nboot = \"b\"\nexpires = 1\n"),
            PlanRefusal::NoSteps
        );
    }

    #[test]
    fn too_many_steps_and_too_many_bytes_are_refused() {
        let many = (0..=MAX_STEPS).map(|_| format!("\n[[step]]\n{INSTALL}")).collect::<String>();
        let head = "format = \"fs-install-plan/1\"\nnonce = \"000102030405060708090a0b0c0d0e0f\"\nboot = \"b\"\nexpires = 1\n";
        assert_eq!(refused(&format!("{head}{many}")), PlanRefusal::TooManySteps);
        assert_eq!(InstallPlan::parse(&vec![b' '; MAX_PLAN_BYTES + 1]), Err(PlanRefusal::TooBig));
        assert_eq!(InstallPlan::parse(&[0xff, 0xfe]), Err(PlanRefusal::NotText));
    }

    #[test]
    fn a_changed_bit_is_another_plan_id() {
        let first = InstallPlan::parse(plan_text(INSTALL).as_bytes()).expect("a plan").to_bytes();
        let mut second = first.clone();
        let at = second.iter().position(|b| *b == b'6').expect("a digit");
        second[at] = b'7';
        assert_ne!(crate::PlanId::of_plan(&first), crate::PlanId::of_plan(&second));
    }

    #[test]
    fn a_nonce_is_32_lower_case_hex_only() {
        assert!(PlanNonce::from_hex("000102030405060708090a0b0c0d0e0f").is_some());
        assert!(PlanNonce::from_hex("000102030405060708090A0B0C0D0E0F").is_none());
        assert!(PlanNonce::from_hex("00").is_none());
        assert!(PlanNonce::from_hex("--help").is_none());
    }
}

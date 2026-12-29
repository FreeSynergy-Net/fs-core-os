//! Pattern: Value Object - an install or update that passed the door: the proof is for the hash the command named and the bytes
//! were measured against it ([`Staged`] exists only so). Moved from `fs-lib-package-command` (`Order`).

use fs_core_value::Digest;

use super::{OsRefusal, PackageName, PlanStep, PlanSystem, Staged, StagedName, Version};

/// What a package system is asked to switch to: the package, the version the command names, the measured bytes with their proof
/// and where the file came from.
#[derive(Debug)]
pub struct Order<'a> {
    name: &'a PackageName,
    version: Version,
    staged: &'a Staged,
    source: &'a str,
}

impl<'a> Order<'a> {
    /// The order for `name` at `version`; `source` is empty when the command does not say (bounded, no control characters: the
    /// door that builds the order has cut it).
    #[must_use]
    pub fn new(
        name: &'a PackageName,
        version: Version,
        staged: &'a Staged,
        source: &'a str,
    ) -> Self {
        Self {
            name,
            version,
            staged,
            source,
        }
    }

    /// The package.
    #[must_use]
    pub fn name(&self) -> &'a PackageName {
        self.name
    }

    /// The version the command names.
    #[must_use]
    pub fn version(&self) -> Version {
        self.version.clone()
    }

    /// The measured bytes with their proof. Its withdrawal is the cancel.
    #[must_use]
    pub fn staged(&self) -> &'a Staged {
        self.staged
    }

    /// Where the file came from; empty when the command does not say.
    #[must_use]
    pub fn source(&self) -> &'a str {
        self.source
    }

    /// The install step of this order for `system`: the package and version the command names, the digest and the size of exactly the
    /// staged bytes, and the name the staged file has inside the private staging folder (`<digest>.<system word>`, a plain name, never a
    /// path). The step holds no argument list: the helper builds the root command from compiled words and installs only the file it copied
    /// and measured again.
    ///
    /// # Errors
    /// `forbidden`: the staged file is empty (a step of size 0 is refused by the plan grammar).
    pub fn install_step(&self, system: PlanSystem) -> Result<PlanStep, OsRefusal> {
        let size = u64::try_from(self.staged.bytes().len()).unwrap_or(0);
        let digest = Digest::from_bytes(*self.staged.digest());
        let staged = StagedName::parse(&format!("{digest}.{}", system.word()))
            .ok_or_else(|| OsRefusal::forbidden("no-staged-name"))?;
        if size == 0 {
            return Err(OsRefusal::forbidden("empty-staged-file"));
        }
        Ok(PlanStep::Install {
            system,
            name: self.name.clone(),
            version: self.version.clone(),
            digest,
            size,
            staged,
        })
    }
}

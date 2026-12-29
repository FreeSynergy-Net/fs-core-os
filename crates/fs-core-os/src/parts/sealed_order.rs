//! The order of a sealed start, its run id and the plan a family is given.
//!
//! Pattern: Value Object - built by constructors that check; the plan is made by the contract only (`pub(crate)` fields), so a family
//! confines and starts exactly what the procedure resolved and no caller can add an argument or a variable.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use fs_core_value::PackageName;

use super::sealed_values::{Pieces, StartRecipe};
use crate::away::RefusedReason;

/// The id of one sealed run: 1 to 64 bytes of lowercase ASCII letters, digits and `-`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunId(String);

impl RunId {
    /// The id `text`.
    ///
    /// # Errors
    /// `BadRecipe`: empty, too long or a character outside the rule.
    pub fn parse(text: &str) -> Result<Self, RefusedReason> {
        let plain = (1..=64).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if plain {
            Ok(Self(text.to_owned()))
        } else {
            Err(RefusedReason::BadRecipe)
        }
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object - the order: which installed program, started by which recipe, as which run. The door checked who may ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedOrder {
    /// The installed package.
    pub program: PackageName,
    /// How to start it.
    pub recipe: StartRecipe,
    /// The run.
    pub run: RunId,
}

/// What a family is given to start: everything resolved, nothing a caller can still change. The family confines and starts exactly this.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedPlan {
    pub(crate) profile: PathBuf,
    pub(crate) executable: PathBuf,
    pub(crate) argv: Vec<OsString>,
    pub(crate) env: Vec<(OsString, OsString)>,
    pub(crate) needs: Pieces,
}

impl SealedPlan {
    /// The throwaway profile folder (the family makes no other writable place visible).
    #[must_use]
    pub fn profile(&self) -> &Path {
        &self.profile
    }

    /// The executable, to be proved by the family (no-follow handle, owner, digest) and started FROM that handle.
    #[must_use]
    pub fn executable(&self) -> &Path {
        &self.executable
    }

    /// The arguments after the program name, placeholders already filled.
    #[must_use]
    pub fn argv(&self) -> &[OsString] {
        &self.argv
    }

    /// The whole environment of the process: nothing else is passed on.
    #[must_use]
    pub fn env(&self) -> &[(OsString, OsString)] {
        &self.env
    }

    /// The pieces the family must give for this start.
    #[must_use]
    pub const fn needs(&self) -> Pieces {
        self.needs
    }
}

//! The values of the sealed start: the pieces of confinement a family can give, the recipe of a program, the order and the plan.
//!
//! Pattern: Value Object - every value is built by one constructor that checks it (parse, don't validate); nothing is a free text of a
//! caller. The recipe is DATA of a signed catalog entry; what it cannot say is never carried: a shell, an environment variable, a path
//! that is not absolute and plain, a network origin (the first head has none).

use std::path::{Component, Path, PathBuf};

use crate::away::RefusedReason;

/// The most arguments, sample files and bytes of sample data of one recipe, and the longest literal argument and file name.
pub const MAX_ARGS: usize = 32;
/// See [`MAX_ARGS`].
pub const MAX_SAMPLE_FILES: usize = 64;
/// See [`MAX_ARGS`].
pub const MAX_SAMPLE_BYTES: usize = 8 * 1024 * 1024;
/// See [`MAX_ARGS`].
pub const TEXT_MAX: usize = 256;

/// One piece of confinement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Piece {
    /// An empty network: the process sees no interface.
    NoNetwork,
    /// An own mount view that hides the person's home and runtime folder.
    OwnMount,
    /// An own runtime folder and no session bus unless it is given.
    OwnRuntime,
    /// An own process view: the process set sees nothing else.
    OwnProcesses,
    /// No gain of privileges by the started process or its children.
    NoNewPrivileges,
    /// A memory and time ceiling of the process set.
    ResourceCeiling,
    /// A display of its own (headless or a nested compositor inside the sandbox), never the real display.
    NestedDisplay,
}

impl Piece {
    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// A set of pieces of confinement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pieces(u8);

impl Pieces {
    /// No piece.
    pub const NONE: Self = Self(0);

    /// The pieces EVERY sealed start needs, whatever the recipe says: the code floor of the procedure. A family that cannot give all of
    /// them is refused, never started with less.
    pub const FLOOR: Self = Self(
        Piece::NoNetwork.bit()
            | Piece::OwnMount.bit()
            | Piece::OwnRuntime.bit()
            | Piece::OwnProcesses.bit()
            | Piece::NoNewPrivileges.bit()
            | Piece::ResourceCeiling.bit(),
    );

    /// The set of `pieces`.
    #[must_use]
    pub fn of(pieces: &[Piece]) -> Self {
        Self(pieces.iter().fold(0, |all, piece| all | piece.bit()))
    }

    /// This set with `piece` added.
    #[must_use]
    pub const fn with(self, piece: Piece) -> Self {
        Self(self.0 | piece.bit())
    }

    /// Whether `piece` is in the set.
    #[must_use]
    pub const fn has(self, piece: Piece) -> bool {
        self.0 & piece.bit() != 0
    }

    /// Whether every piece of `other` is in this set.
    #[must_use]
    pub const fn covers(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// The union of two sets.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// The text `text` is plain: 1 to [`TEXT_MAX`] bytes, no control character, no NUL.
fn plain_text(text: &str) -> bool {
    (1..=TEXT_MAX).contains(&text.len()) && !text.chars().any(char::is_control)
}

/// One argument of the program: a literal word or a place the contract fills (never a caller's text at the start).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecipeArg {
    /// A literal word of the recipe.
    Literal(String),
    /// The folder of the throwaway profile.
    Profile,
    /// The folder of the sample data inside the profile.
    SampleFolder,
}

impl RecipeArg {
    /// A literal word.
    ///
    /// # Errors
    /// `BadRecipe`: empty, longer than [`TEXT_MAX`] bytes or a control character.
    pub fn literal(text: &str) -> Result<Self, RefusedReason> {
        if plain_text(text) {
            Ok(Self::Literal(text.to_owned()))
        } else {
            Err(RefusedReason::BadRecipe)
        }
    }
}

/// One file of sample data: the only content the profile is seeded with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleFile {
    name: String,
    bytes: Vec<u8>,
}

impl SampleFile {
    /// A sample file `name` with `bytes`.
    ///
    /// # Errors
    /// `BadRecipe`: a name that is not one plain component (letters, digits, `.`, `_`, `-`, not starting with `.`), too long, or more
    /// than 1 MiB of bytes.
    pub fn new(name: &str, bytes: Vec<u8>) -> Result<Self, RefusedReason> {
        let plain = (1..=TEXT_MAX).contains(&name.len())
            && !name.starts_with('.')
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
        if plain && bytes.len() <= 1024 * 1024 {
            Ok(Self {
                name: name.to_owned(),
                bytes,
            })
        } else {
            Err(RefusedReason::BadRecipe)
        }
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// The network a sealed process may use. The first head has none: a named origin comes with the filter of the walker, a later step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Network {
    /// No network at all.
    #[default]
    None,
}

/// Pattern: Value Object - how a program is started sealed: the DATA of its signed catalog entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartRecipe {
    executable: PathBuf,
    args: Vec<RecipeArg>,
    sample: Vec<SampleFile>,
    network: Network,
    needs: Pieces,
}

impl StartRecipe {
    /// The recipe.
    ///
    /// # Errors
    /// `BadRecipe`: an executable that is not an absolute plain path (no `.`, `..` or empty part, no control character), more than
    /// [`MAX_ARGS`] arguments or [`MAX_SAMPLE_FILES`] sample files, a sample name twice, or more than [`MAX_SAMPLE_BYTES`] of sample data.
    pub fn new(
        executable: PathBuf,
        args: Vec<RecipeArg>,
        sample: Vec<SampleFile>,
        network: Network,
        needs: Pieces,
    ) -> Result<Self, RefusedReason> {
        let text = executable.to_str().ok_or(RefusedReason::BadRecipe)?;
        let plain = executable.is_absolute()
            && !text.chars().any(char::is_control)
            && executable
                .components()
                .all(|part| matches!(part, Component::RootDir | Component::Normal(_)))
            // `components()` drops an inner `.` and a doubled slash, so the written text is read too: every part between slashes is a name
            && text[1..].split('/').all(|part| !part.is_empty() && part != "." && part != "..");
        let bytes: usize = sample.iter().map(|file| file.bytes().len()).sum();
        let twice = sample
            .iter()
            .enumerate()
            .any(|(at, file)| sample[..at].iter().any(|before| before.name == file.name));
        if plain
            && args.len() <= MAX_ARGS
            && sample.len() <= MAX_SAMPLE_FILES
            && bytes <= MAX_SAMPLE_BYTES
            && !twice
        {
            Ok(Self {
                executable,
                args,
                sample,
                network,
                needs,
            })
        } else {
            Err(RefusedReason::BadRecipe)
        }
    }

    /// The executable.
    #[must_use]
    pub fn executable(&self) -> &Path {
        &self.executable
    }

    /// The pieces the procedure needs for this recipe: the floor plus what the recipe names.
    #[must_use]
    pub const fn needed(&self) -> Pieces {
        Pieces::FLOOR.union(self.needs)
    }

    pub(crate) fn args(&self) -> &[RecipeArg] {
        &self.args
    }

    pub(crate) fn sample(&self) -> &[SampleFile] {
        &self.sample
    }

    /// The network.
    #[must_use]
    pub const fn network(&self) -> Network {
        self.network
    }
}

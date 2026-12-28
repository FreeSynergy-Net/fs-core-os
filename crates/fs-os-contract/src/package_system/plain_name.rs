//! The one spelling check of the names of this contract.
//!
//! Pattern: Value Object (Layer Supertype helper) - a family, a package system and a distro are named alike: 1 to 64 of
//! `a-z 0-9 -`, the first a letter or digit. Written once, so the three names cannot drift apart.

/// Why a text is no plain name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NameProblem {
    /// No text.
    Empty,
    /// Longer than [`NAME_MAX`].
    TooLong,
    /// A character outside `a-z 0-9 -`, or a leading `-`.
    Character,
}

/// The longest name of this contract, in bytes.
pub const NAME_MAX: usize = 64;

/// Checks `text`: 1 to [`NAME_MAX`] of `a-z 0-9 -`, not starting with `-`.
///
/// # Errors
/// `Empty`, `TooLong`, `Character`.
pub(crate) fn check(text: &str) -> Result<(), NameProblem> {
    if text.is_empty() {
        return Err(NameProblem::Empty);
    }
    if text.len() > NAME_MAX {
        return Err(NameProblem::TooLong);
    }
    let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if text.starts_with('-') || !text.bytes().all(inside) {
        return Err(NameProblem::Character);
    }
    Ok(())
}

/// Defines a name type of this contract: a `CheckedName` over [`check`].
macro_rules! plain_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Parses a name once at the edge.
            ///
            /// # Errors
            /// The [`NameProblem`](crate::package_system::NameProblem) of the text.
            pub fn parse(text: &str) -> Result<Self, $crate::package_system::NameProblem> {
                $crate::package_system::plain_name::check(text)?;
                Ok(Self(text.to_owned()))
            }

            /// The name as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}
pub(crate) use plain_name;

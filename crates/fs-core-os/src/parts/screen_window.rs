//! The facts that name a window: the program it belongs to and its size.
//!
//! Pattern: Value Object - both values are checked when they are made, so a name or a size read from the OS can never be a free text or an
//! empty or oversized rectangle.

use super::screen_values::MAX_PIXELS;
use crate::away::RefusedReason;

/// The longest program name (the repository names of our programs are short).
pub const MAX_PROGRAM_NAME: usize = 64;

/// The name of one of OUR programs (`fs-` and lower-case words joined by single hyphens), read from the OS facts, never from a parameter.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProgramName(String);

impl ProgramName {
    /// A checked program name.
    ///
    /// # Errors
    /// `WrongKind` when it is empty, longer than [`MAX_PROGRAM_NAME`], does not start with `fs-`, holds anything but `a-z`, `0-9` and `-`,
    /// or has a double, leading or trailing hyphen.
    pub fn try_new(name: &str) -> Result<Self, RefusedReason> {
        let rest = name.strip_prefix("fs-").unwrap_or("");
        let words_ok = !rest.is_empty() && rest.split('-').all(|word| !word.is_empty());
        let chars_ok = name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        if name.len() > MAX_PROGRAM_NAME || !words_ok || !chars_ok {
            return Err(RefusedReason::WrongKind);
        }
        Ok(Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The size of a window in pixels: both sides above zero, the area at most [`MAX_PIXELS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowSize {
    width: u32,
    height: u32,
}

impl WindowSize {
    /// A checked size.
    ///
    /// # Errors
    /// `TooLarge` over the bound, `WrongKind` when a side is zero.
    pub fn new(width: u32, height: u32) -> Result<Self, RefusedReason> {
        let count = u64::from(width) * u64::from(height);
        if count > MAX_PIXELS {
            return Err(RefusedReason::TooLarge);
        }
        if count == 0 {
            return Err(RefusedReason::WrongKind);
        }
        Ok(Self { width, height })
    }

    /// The width.
    #[must_use]
    pub const fn width(self) -> u32 {
        self.width
    }

    /// The height.
    #[must_use]
    pub const fn height(self) -> u32 {
        self.height
    }
}

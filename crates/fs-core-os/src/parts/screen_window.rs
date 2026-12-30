//! The size of a window.
//!
//! Pattern: Value Object - checked when it is made, so a size read from the OS can never be an empty or oversized rectangle.

use super::screen_values::MAX_PIXELS;
use crate::away::RefusedReason;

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

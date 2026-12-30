//! The values of the screen part: targets, consent kinds, the take id and the pixels.
//!
//! Pattern: Value Object - every value is checked when it is made; a picture is never larger than the bound, its length always fits its size.

use fs_core_value::ProgramName;

use super::screen_window::WindowSize;
use crate::away::RefusedReason;

/// The most pixels one picture holds (an 8K screen); a larger grab is refused, never cut.
pub const MAX_PIXELS: u64 = 33_177_600;

/// The id the OS gave a window (never a title).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// The id the OS gave a screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScreenId(pub u32);

/// What one take looks at: ONE window or ONE screen, never a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ScreenTarget {
    /// One window.
    Window(WindowId),
    /// One whole screen.
    Screen(ScreenId),
}

/// Who allowed the take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConsentKind {
    /// Our own per-take prompt.
    OurPrompt,
    /// The system's own dialog (the portal of a Wayland session): its dialog IS the consent.
    SystemDialog,
    /// A window of our own process, grabbed from its own buffer; no prompt.
    OwnWindow,
}

impl ConsentKind {
    /// The stable code of the kind (stored on the picture).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::OurPrompt => "our-prompt",
            Self::SystemDialog => "system-dialog",
            Self::OwnWindow => "own-window",
        }
    }
}

/// The id of one take: the run of the workflow that asked. A proof is made for one take and refused for any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TakeId(pub [u8; 16]);

/// The ways a family offers; a way it does not offer is absent from the list (the take command is then absent, never an error at call time).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScreenWays {
    /// One window can be grabbed.
    pub window: bool,
    /// One whole screen can be grabbed.
    pub screen: bool,
}

impl ScreenWays {
    /// The ways of a family.
    #[must_use]
    pub const fn new(window: bool, screen: bool) -> Self {
        Self { window, screen }
    }
}

/// Whose window it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowOwner {
    /// A window of OUR process.
    Ours,
    /// A window of another process.
    Foreign,
}

/// What can be seen of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowView {
    /// Minimized: it has no pixels.
    Minimized,
    /// Another window lies over it.
    Covered,
    /// Nothing lies over it.
    Clear,
}

/// How the way reads the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowGrab {
    /// The window's own composited buffer: a cover is not in the picture.
    OwnBuffer,
    /// A region of the screen: a cover would be in the picture.
    Region,
}

/// What the OS knows about one window, measured by the part (never read from a title). The fields are private: the only way to make
/// the facts is [`WindowFacts::new`], which gives a foreign window no program name, so no family can name a foreign window afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowFacts {
    owner: WindowOwner,
    view: WindowView,
    grab: WindowGrab,
    program: Option<ProgramName>,
    size: WindowSize,
}

impl WindowFacts {
    /// The facts of one window; a foreign window drops any program name it was given.
    #[must_use]
    pub fn new(
        owner: WindowOwner,
        view: WindowView,
        grab: WindowGrab,
        program: Option<ProgramName>,
        size: WindowSize,
    ) -> Self {
        let program = if owner == WindowOwner::Ours {
            program
        } else {
            None
        };
        Self {
            owner,
            view,
            grab,
            program,
            size,
        }
    }

    /// Whose window it is.
    #[must_use]
    pub const fn owner(&self) -> WindowOwner {
        self.owner
    }

    /// What can be seen of it.
    #[must_use]
    pub const fn view(&self) -> WindowView {
        self.view
    }

    /// How the way reads it.
    #[must_use]
    pub const fn grab(&self) -> WindowGrab {
        self.grab
    }

    /// The program of the window: `Some` only when the window is ours (a foreign window never carries a name).
    #[must_use]
    pub const fn program(&self) -> Option<&ProgramName> {
        self.program.as_ref()
    }

    /// The size of the window.
    #[must_use]
    pub const fn size(&self) -> WindowSize {
        self.size
    }
}

/// Raw pixels, four bytes (red, green, blue, alpha) each, row by row.
#[derive(Clone, PartialEq, Eq)]
pub struct Pixels {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl std::fmt::Debug for Pixels {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "Pixels({}x{}, content hidden)",
            self.width, self.height
        )
    }
}

impl Pixels {
    /// Pixels of a size; the length must be exactly `width * height * 4` and the count at most [`MAX_PIXELS`].
    ///
    /// # Errors
    /// `TooLarge` over the bound, `WrongKind` when the length does not fit the size or a side is zero.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, RefusedReason> {
        let count = u64::from(width) * u64::from(height);
        if count > MAX_PIXELS {
            return Err(RefusedReason::TooLarge);
        }
        if count == 0 || rgba.len() as u64 != count * 4 {
            return Err(RefusedReason::WrongKind);
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }

    /// The width.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The height.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The bytes.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }
}

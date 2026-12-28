//! The output folder part: where a build puts a tree of files (a static website, an export), and a file of the person passed into it.
//!
//! Pattern: Sealed Template + Bridge - the sealed part opens the folder and hands back a value (`OutputFolder`) that holds the family's
//! sink behind a sealed trait; the contract calls no operating-system function. Every judgement is made on open handles (the no-follow
//! rule), never on a path twice. The way TO the folder is the job of the trusted path rule when the place matters.

use std::fmt;
use std::path::Path;

use crate::away::{Answer, AwayReason, away};
use crate::sealed::Sealed;

/// What a family does below an output folder: write a NEW file, keep or roll back. Sealed: only the `fs-os-*` family implements it.
///
/// Dropping a sink that was not finished removes everything it wrote (and the folder, when it made it).
#[doc(hidden)]
pub trait OutputSink: Sealed + Send {
    /// Writes `bytes` as the NEW file `relative` below the folder (the folders on the way are made); never overwrites, never follows a link.
    fn write_file(&mut self, relative: &Path, bytes: &[u8]) -> Answer<()>;

    /// Keeps what was written: the drop of the sink then clears nothing.
    fn finish(self: Box<Self>);
}

/// An output folder that is new or was empty, held open. Only a node makes one: no field is public (the seal itself is the checked rule
/// OS-4).
///
/// ```compile_fail,E0451
/// fn forge(sink: Box<dyn fs_os_contract::OutputSink>) -> fs_os_contract::OutputFolder {
///     fs_os_contract::OutputFolder { sink }
/// }
/// ```
pub struct OutputFolder {
    sink: Box<dyn OutputSink>,
}

impl OutputFolder {
    /// Hidden constructor of the family: it proves nothing by itself (the checked rule OS-4 keeps it to the `fs-os-*` crates). Only
    /// [`OutputFolderPart::open_output`] gives the judgement that the folder was new or empty.
    #[doc(hidden)]
    #[must_use]
    pub fn new(sink: Box<dyn OutputSink>) -> Self {
        Self { sink }
    }

    /// Writes `bytes` as the NEW file `relative` below the folder (the folders on the way are made); never overwrites.
    ///
    /// # Errors
    /// `Refused(NotAName)` or `Refused(TooDeep)` for the path, `Refused(SymbolicLink)` for a link on the way, `Refused(AlreadyThere)`
    /// for an existing file, `Refused(Unwritable)` otherwise.
    pub fn write_file(&mut self, relative: &Path, bytes: &[u8]) -> Answer<()> {
        self.sink.write_file(relative, bytes)
    }

    /// Keeps what was written: a folder that is dropped without `finish` removes everything it wrote (and only that), so a refused build
    /// leaves nothing. Durability: every file is flushed to disk when it is written; the folder entries themselves are not flushed (a card).
    pub fn finish(self) {
        self.sink.finish();
    }
}

impl fmt::Debug for OutputFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OutputFolder")
    }
}

/// The bytes of a file of the person that was passed into an output, judged: a regular file with one name, within the limit.
///
/// ```compile_fail,E0451
/// fn forge() -> fs_os_contract::PassedFile {
///     fs_os_contract::PassedFile { bytes: Vec::new() }
/// }
/// ```
#[derive(Debug)]
pub struct PassedFile {
    bytes: Vec<u8>,
}

impl PassedFile {
    /// Hidden constructor of the family: it proves nothing by itself (the checked rule OS-4 keeps it to the `fs-os-*` crates). Only
    /// [`OutputFolderPart::read_passed_file`] gives the judgement.
    #[doc(hidden)]
    #[must_use]
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    /// The bytes that were read.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Open an output folder, and read a file of the person to be passed into it.
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::OutputFolderPart for Mine {}
/// ```
pub trait OutputFolderPart: Sealed {
    /// Opens the folder at `path` without following a link, as a NEW folder or an EMPTY one; the emptiness is judged on the open handle
    /// on every open, so a name swapped for another folder between two steps is refused.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused(SymbolicLink)`, `Refused(WrongKind)` for what is there, `Refused(NotEmpty)`
    /// when it holds anything (nothing is removed then), `Refused(Unwritable)` when it cannot be made or opened.
    fn open_output(&self, _path: &Path) -> Answer<OutputFolder> {
        away(AwayReason::NotAnswered)
    }

    /// Reads the regular file at `path` once through an open no-follow handle: one name only, at most `limit` bytes, byte for byte.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused(SymbolicLink)`, `Refused(WrongKind)` (not a regular file),
    /// `Refused(TooManyLinks)`, `Refused(TooLarge)` or `Refused(Unlookable)`.
    fn read_passed_file(&self, _path: &Path, _limit: u64) -> Answer<PassedFile> {
        away(AwayReason::NotAnswered)
    }
}

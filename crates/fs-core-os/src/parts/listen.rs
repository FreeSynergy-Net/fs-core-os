//! The listen side of the link: where a program waits for the connections of this person, and what it holds while it waits.
//!
//! Pattern: Factory + RAII - a node makes a [`Listener`] from a [`ListenPlace`]; the listener owns the socket and the lock that says
//! who owns the name, and gives both back when it is dropped (the socket is removed while the lock is still held, so a successor's
//! socket is never removed). The contract is platform-free and has no runtime: `accept` blocks for a bounded time, and the host makes
//! an async adapter in its own crate.

use std::io;
use std::time::Duration;

use fs_core_value::ProviderName;

use crate::parts::{Link, PrivateFolder};
use crate::sealed::Sealed;

/// Where to listen: the open private folder of the person and one plain name below it. No path comes from a caller: the host opens the
/// folder through `PrivateFolderPart` and the connector only names the program.
pub struct ListenPlace<'a> {
    folder: &'a PrivateFolder,
    name: &'a ProviderName,
}

impl<'a> ListenPlace<'a> {
    /// The place `name` below `folder`.
    #[must_use]
    pub fn new(folder: &'a PrivateFolder, name: &'a ProviderName) -> Self {
        Self { folder, name }
    }

    /// The open private folder.
    #[must_use]
    pub fn folder(&self) -> &PrivateFolder {
        self.folder
    }

    /// The name below it (the program the socket is for).
    #[must_use]
    pub fn name(&self) -> &ProviderName {
        self.name
    }
}

/// What a node's listener does. Only a node of the `fs-os-*` family implements it (a tool check, not the compiler, keeps it so).
#[doc(hidden)]
pub trait Listening: Send + Sealed {
    /// Waits at most `wait` for one connection.
    ///
    /// # Errors
    /// The system refuses the wait or the accept.
    fn accept(&self, wait: Duration) -> io::Result<Option<Link>>;
}

/// A waiting socket of this person. Dropping it stops the waiting, removes the socket and gives the name back.
pub struct Listener {
    inner: Box<dyn Listening>,
}

impl Listener {
    /// Wraps what a node made (hidden: only a node makes a listener).
    #[doc(hidden)]
    #[must_use]
    pub fn new(inner: Box<dyn Listening>) -> Self {
        Self { inner }
    }

    /// Waits at most `wait` for one connection: `Some(link)` for a connection, `None` when the time ended with none. A host that
    /// wants to stop calls this in a loop with a short `wait`, looks at its own stop flag between the calls and drops the listener
    /// from the same thread, so the socket is removed.
    ///
    /// # Errors
    /// The system refuses the wait or the accept.
    pub fn accept(&self, wait: Duration) -> io::Result<Option<Link>> {
        self.inner.accept(wait)
    }
}

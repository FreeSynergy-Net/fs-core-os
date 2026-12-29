//! The handle of an open file or folder, the same name on every family.
//!
//! Pattern: Type alias per family - on a Unix family a handle is a file descriptor, on Windows an `OwnedHandle`; on a family without one the type has no value, so
//! no caller can hold one and a part that needs a handle can never be asked there. The `cfg` lives here, in the OS crate, and nowhere
//! in core, connector or door.

#[cfg(unix)]
mod family {
    /// Borrows an owned handle for one call.
    pub fn borrowed(handle: &OsHandle) -> OsBorrowed<'_> {
        std::os::fd::AsFd::as_fd(handle)
    }

    /// An open handle this process owns.
    pub type OsHandle = std::os::fd::OwnedFd;
    /// An open handle someone else owns, borrowed for one call.
    pub type OsBorrowed<'a> = std::os::fd::BorrowedFd<'a>;
}

#[cfg(windows)]
mod family {
    /// Borrows an owned handle for one call.
    pub fn borrowed(handle: &OsHandle) -> OsBorrowed<'_> {
        std::os::windows::io::AsHandle::as_handle(handle)
    }

    /// An open handle this process owns.
    pub type OsHandle = std::os::windows::io::OwnedHandle;
    /// An open handle someone else owns, borrowed for one call.
    pub type OsBorrowed<'a> = std::os::windows::io::BorrowedHandle<'a>;
}

#[cfg(not(any(unix, windows)))]
mod family {
    use std::convert::Infallible;
    use std::marker::PhantomData;

    /// An open handle this process owns: no value on this family (its node brings its own kind later).
    #[derive(Debug)]
    pub struct OsHandle(Infallible);

    /// An open handle someone else owns: no value on this family.
    #[derive(Clone, Copy, Debug)]
    pub struct OsBorrowed<'a>(Infallible, PhantomData<&'a ()>);

    /// Borrows an owned handle for one call: there is none on this family.
    pub fn borrowed(handle: &OsHandle) -> OsBorrowed<'_> {
        match handle.0 {}
    }
}

pub(crate) use family::borrowed;
pub use family::{OsBorrowed, OsHandle};

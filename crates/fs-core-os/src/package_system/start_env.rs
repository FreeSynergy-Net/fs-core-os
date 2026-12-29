//! The environment an elevation prompt gets.
//!
//! Pattern: Closed list - the names are data of the contract, so every family hands over the same set.

/// The names of the environment variables an elevation prompt gets, and no others (the environment of the caller is cleared; a family
/// adds only a fixed `PATH` of its own). The prompt (polkit's agent) finds the person's session through them: the session bus
/// (`DBUS_SESSION_BUS_ADDRESS`, `XDG_RUNTIME_DIR`), the screen (`DISPLAY`, `WAYLAND_DISPLAY`) and the language of its dialog (`LANG`,
/// `LC_ALL`). `HOME`, `USER` and the three `XDG_*_HOME` names only name the person for the dialog and the agent's own files.
///
/// These names reach a program that runs with more rights than the person: such a program must never write below a folder these
/// names point to (they are the caller's to set). The elevated program itself gets a cleaned environment from `pkexec`, so this list is
/// for the prompt, not for the elevated command.
pub const START_ENV: &[&str] = &[
    "HOME",
    "USER",
    "LANG",
    "LC_ALL",
    "XDG_RUNTIME_DIR",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "DBUS_SESSION_BUS_ADDRESS",
];

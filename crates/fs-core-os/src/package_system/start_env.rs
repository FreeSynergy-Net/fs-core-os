//! The environment an elevation prompt gets.
//!
//! Pattern: Closed list - the names are data of the contract, so every family hands over the same set.

/// The names of the environment variables an elevation prompt gets, and no others (the environment of the caller is cleared; a family
/// adds only a fixed `PATH` of its own). The prompt (polkit's agent) finds the person's session through them: the session bus
/// (`DBUS_SESSION_BUS_ADDRESS`, `XDG_RUNTIME_DIR`), the screen (`DISPLAY`, `WAYLAND_DISPLAY`) and the language of its dialog (`LANG`,
/// `LC_ALL`).
///
/// These names are for the prompt ONLY: the program that runs with more rights than the person gets none of them, and `pkexec` cleans
/// the environment of that program itself. `HOME`, `USER` and the three `XDG_*_HOME` names are NOT in the list on purpose: a root
/// program reads its configuration below them (`rpm` reads `$HOME/.rpmmacros`, and a macro can run a shell), and they are the caller's
/// to set. The old kernel list held them; that was a bug.
pub const START_ENV: &[&str] = &[
    "LANG",
    "LC_ALL",
    "XDG_RUNTIME_DIR",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "DBUS_SESSION_BUS_ADDRESS",
];

#[cfg(test)]
mod tests {
    use super::START_ENV;

    #[test]
    fn no_name_that_a_root_program_reads_its_configuration_below_reaches_the_prompt() {
        for name in [
            "HOME",
            "USER",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
            "XDG_CACHE_HOME",
        ] {
            assert!(!START_ENV.contains(&name), "{name}");
        }
        assert!(
            START_ENV
                .iter()
                .all(|name| name.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        );
    }
}

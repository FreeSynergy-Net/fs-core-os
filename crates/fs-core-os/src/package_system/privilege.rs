//! Elevating one program.
//!
//! Pattern: Strategy - one way to ask the person for more rights (polkit/pkexec on Linux, UAC `runas` on Windows,
//! Authorization Services on macOS later). Floor: ONE command per ask, the person is asked EVERY time, nothing is cached,
//! never silent.

use std::ffi::OsString;

use super::OsRefusal;

use super::{Argument, Finished};
use crate::parts::TrustedTool;

/// The names of the environment variables an elevation prompt gets, and no others (the environment of the caller is cleared; a
/// family adds only a fixed `PATH` of its own): the prompt finds its session through them. The list is data of the contract, so every
/// family hands over the same set.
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

/// Pattern: Value Object - what one run of a program ended with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ended {
    /// It ran and succeeded.
    Succeeded,
    /// It ran and failed.
    Failed,
    /// It passed the time bound and was ended by the part: a typed timeout (ruling Q2), never a plain failure.
    TimedOut,
}

/// Pattern: Value Object - how an elevation ended: the run ended, or it never started. Nothing that never started is a failed
/// run. Each of `Cancelled`, `NotAsked` and `Blocked` gets its own text name by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ElevationEnd {
    /// The person agreed and the run ended with this outcome.
    Ran(Ended),
    /// The person said no (refused or closed the dialog): nothing ran.
    Cancelled,
    /// No dialog could be shown (no agent, session or seat), so the person was never asked: nothing ran.
    NotAsked,
    /// Refused for a reason that is not the person (policy, internal failure): nothing ran.
    Blocked,
}

/// Pattern: Value Object (state, observable) - what an elevation is waiting for right now. A closed set with ONE reader, the
/// host.
///
/// Intended use (the host maps the stage to a text NAME; this crate holds no text): `Asking` is
/// `installer-status-waiting-password`, `Running` is `installer-status-running`, `Ended(Cancelled)` is
/// `installer-status-password-cancelled`; `NotAsked` and `Blocked` each get their own text name by the host. The stages arrive in order, each at most once: `Asking`, then (only if the person
/// agreed) `Running`, then `Ended`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ElevationStage {
    /// The system password dialog is (about to be) shown; the person is being waited for. Reported BEFORE the run starts.
    Asking,
    /// The person agreed; the command runs.
    Running,
    /// Over: the run ended, or the person cancelled and nothing ran.
    Ended(ElevationEnd),
}

/// Pattern: Value Object - ONE program to run with more rights: a [`TrustedTool`] and its TYPED arguments. It can only be built from a tool the
/// `trusted_program` part judged (a root-owned system tool of the compiled list, its open handle kept), and from arguments that are
/// compiled-in words, package names or files of the private place; never from a string.
#[derive(Debug)]
pub struct ElevatedRun {
    program: TrustedTool,
    typed: Vec<Argument>,
    rendered: Vec<OsString>,
}

impl ElevatedRun {
    /// The run of `program` with `arguments`. A `TrustedTool` is only made for a tool of the SYSTEM (root owns the whole way, no
    /// program owned by the person): one of our own programs may live where a person can write, and is never run as root behind one prompt.
    ///
    /// # Errors
    /// `Forbidden`: the arguments break the end-of-options rule, or a flag word is not on the closed list of this tool (see
    /// [`ALLOWED_FLAGS`]); nothing is built.
    pub fn new(program: TrustedTool, arguments: Vec<Argument>) -> Result<Self, OsRefusal> {
        check_end_of_options(&arguments)?;
        check_allowed(&program, &arguments)?;
        let rendered = arguments.iter().map(Argument::rendered).collect();
        Ok(Self {
            program,
            typed: arguments,
            rendered,
        })
    }

    /// The program.
    #[must_use]
    pub fn program(&self) -> &TrustedTool {
        &self.program
    }

    /// Its arguments as the program receives them.
    #[must_use]
    pub fn arguments(&self) -> &[OsString] {
        &self.rendered
    }

    /// Its arguments as they were typed.
    #[must_use]
    pub fn typed_arguments(&self) -> &[Argument] {
        &self.typed
    }
}

/// The CLOSED list of flag words each tool may be run with as root, by the file name of the judged tool. A package tool turns options into
/// commands of its own (`apt-get -o APT::Update::Pre-Invoke::=...` and `-c`, `dnf5 --setopt`/`--config`/`--installroot`/plugin options, `rpm
/// --eval`/`--define`/`--macros`), so a flag word that is not named here for THIS tool is refused when the run is built, whoever wrote the
/// kind. A tool that is not named has no flag at all (it may still take packages and files). The `--setopt` words are whole, reviewed words
/// (the key guards of the dnf kind: no key import, signature checks on); no other word with `=` exists, and a repository is switched
/// off only through [`Argument::DisableRepo`], which only `dnf5` accepts.
pub const ALLOWED_FLAGS: &[(&str, &[&str])] = &[
    (
        "dnf5",
        &[
            "install",
            "remove",
            "-y",
            "--setopt=metadata_expire=never",
            "--setopt=install_weak_deps=False",
            "--setopt=*.gpgkey=",
            "--setopt=*.gpgcheck=1",
            "--setopt=localpkg_gpgcheck=1",
        ],
    ),
    ("apt-get", &["install", "remove", "-y", "--no-remove"]),
];

/// Every flag of `arguments` is on the closed list of the judged tool; a repository switch only for `dnf5`.
fn check_allowed(program: &TrustedTool, arguments: &[Argument]) -> Result<(), OsRefusal> {
    let tool = program
        .identity()
        .path()
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or_default();
    let words = ALLOWED_FLAGS
        .iter()
        .find(|(name, _)| *name == tool)
        .map_or(&[][..], |(_, words)| *words);
    for argument in arguments {
        match argument {
            Argument::Flag(word) if !words.contains(word) => {
                return Err(OsRefusal::forbidden(
                    "this flag word is not on the closed list of the tool",
                ));
            }
            Argument::DisableRepo(_) if tool != "dnf5" => {
                return Err(OsRefusal::forbidden("only dnf5 switches a repository off"));
            }
            _ => {}
        }
    }
    Ok(())
}

/// The rules of the marker `--`: written only as `EndOfOptions`, at most once, before the first package or file, and no option after it. Whatever
/// follows the marker is passed on unchanged.
fn check_end_of_options(arguments: &[Argument]) -> Result<(), OsRefusal> {
    let mut marker_seen = false;
    let mut positional_seen = false;
    for argument in arguments {
        match argument {
            Argument::Flag("--") => {
                return Err(OsRefusal::forbidden(
                    "the word `--` is written as Argument::EndOfOptions, never as a flag",
                ));
            }
            Argument::EndOfOptions if marker_seen => {
                return Err(OsRefusal::forbidden(
                    "a run has at most one end-of-options marker",
                ));
            }
            Argument::EndOfOptions if positional_seen => {
                return Err(OsRefusal::forbidden(
                    "the end-of-options marker must stand before the first package or file",
                ));
            }
            Argument::EndOfOptions => marker_seen = true,
            Argument::Flag(_) | Argument::DisableRepo(_) if marker_seen => {
                return Err(OsRefusal::forbidden(
                    "an option stands before the end-of-options marker: after it the program would read it as a file",
                ));
            }
            Argument::Package(_) | Argument::File(_) => positional_seen = true,
            // every option variant is written out, so a new variant of `Argument` does not compile until it is classified as an option
            // (refused after the marker, above) or a positional (above)
            Argument::Flag(_) | Argument::DisableRepo(_) => {}
        }
    }
    Ok(())
}

/// Pattern: Strategy - asks the person, then runs ONE command with more rights.
pub trait Privilege: Send + Sync {
    /// Asks the person and, if they agree, runs `run` once. The person is asked EVERY time: nothing is cached and nothing
    /// runs without the answer.
    ///
    /// The answer holds how the run ended and its cleaned, bounded output ([`Finished`], [`RunOutput`](super::RunOutput)): captured
    /// through a pipe into a [`TailBuffer`](super::TailBuffer) in memory, bounded WHILE reading, never into a file, and drained so
    /// the program never blocks on a full pipe. The output is for people and never parsed by a machine.
    ///
    /// # Errors
    /// The person refused, or could not be asked: nothing ran.
    fn ask(&self, run: &ElevatedRun) -> Result<Finished, OsRefusal>;

    /// Like [`ask`](Self::ask), and tells `observe` each [`ElevationStage`] as it is reached, so a host can show what the person
    /// is waiting for while the dialog is open.
    ///
    /// # Guarantees
    /// An implementation that can see its dialog reports `Asking` before the dialog (before the run can start), `Running` once
    /// the person agreed and `Ended` last, each at most once; a dialog the person refused or closed ends with
    /// `Ended(Cancelled)`, never `Ran(Failed)`, and the run never starts; no dialog possible is only `Ended(NotAsked)`, a
    /// refusal for another reason only `Ended(Blocked)`. The default cannot see the dialog or why `ask` failed: it reports no
    /// `Asking`, and after `ask` returns it reports `Running` then `Ended(Ran(..))`, or only `Ended(Blocked)` on an `Err`; it
    /// never claims `Cancelled`, because the person may never have said no. A real implementation overrides this.
    ///
    /// # Errors
    /// As [`ask`](Self::ask).
    fn ask_observed(
        &self,
        run: &ElevatedRun,
        observe: &mut dyn FnMut(ElevationStage),
    ) -> Result<Finished, OsRefusal> {
        let answer = self.ask(run);
        match &answer {
            Ok(done) => {
                observe(ElevationStage::Running);
                observe(ElevationStage::Ended(ElevationEnd::Ran(done.ended())));
            }
            Err(_) => observe(ElevationStage::Ended(ElevationEnd::Blocked)),
        }
        answer
    }
}

/// Pattern: Capability (one-shot) - the right to run ONE elevated command for ONE write step of a package system. A kind that
/// installs or removes receives it as an argument and has no other way to get root: it cannot make one (the constructor is not
/// public), copy one (no `Clone`, no `Default`) or use one twice ([`RootRun::run`] takes `self`), and the person is asked EVERY time
/// because the only thing it does is [`Privilege::ask`]. Made by the rules around a package system (`Native`), which hold the
/// [`Privilege`] of the host; a kind never sees that.
///
/// A second run with the same handle does not compile:
///
/// ```compile_fail,E0382
/// fn twice(root: fs_module_packages_system::RootRun<'_>, run: &fs_module_packages_system::ElevatedRun) {
///     let _ = root.run(run);
///     let _ = root.run(run);
/// }
/// ```
///
/// Nor can a crate outside make one (`RootRun::new` is not public), or copy one:
///
/// ```compile_fail,E0624
/// fn forge(privilege: &dyn fs_module_packages_system::Privilege) {
///     let _ = fs_module_packages_system::RootRun::new(privilege);
/// }
/// ```
///
/// ```compile_fail,E0599
/// fn copy(root: fs_module_packages_system::RootRun<'_>) {
///     let _ = root.clone();
/// }
/// ```
#[must_use = "a handle that is never used is a write that cannot run"]
pub struct RootRun<'a> {
    privilege: &'a dyn Privilege,
}

impl<'a> RootRun<'a> {
    /// The handle for one write step. Visible inside this crate only: the rules around a package system make it.
    pub(crate) fn new(privilege: &'a dyn Privilege) -> Self {
        Self { privilege }
    }

    /// Asks the person and runs `run` once.
    ///
    /// # Errors
    /// The person refused, or could not be asked: nothing ran.
    pub fn run(self, run: &ElevatedRun) -> Result<Finished, OsRefusal> {
        self.privilege.ask(run)
    }

    /// Like [`run`](Self::run), telling `observe` each [`ElevationStage`] as it is reached.
    ///
    /// # Errors
    /// As [`run`](Self::run).
    pub fn run_observed(
        self,
        run: &ElevatedRun,
        observe: &mut dyn FnMut(ElevationStage),
    ) -> Result<Finished, OsRefusal> {
        self.privilege.ask_observed(run, observe)
    }
}

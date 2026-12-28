//! The parts that decide which program may run and with whose rights: trusted program and privilege.
//!
//! Pattern: Sealed Template - sealed traits with Away defaults. The tool lists are DATA of the node (per distro), never code shared
//! across nodes; an unknown distro answers `Away(UnknownDistro)`.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::away::{Answer, AwayReason, away};
use crate::sealed::Sealed;

/// A system tool that was judged and is known by identity: path, device and inode of the judged file. Read-only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolIdentity {
    path: PathBuf,
    device: u64,
    inode: u64,
}

#[cfg_attr(
    not(any(target_os = "linux", target_os = "android")),
    allow(dead_code, reason = "only the linux nodes make these values so far")
)]
impl ToolIdentity {
    #[doc(hidden)]
    #[must_use]
    pub fn new(path: PathBuf, device: u64, inode: u64) -> Self {
        Self {
            path,
            device,
            inode,
        }
    }

    /// The absolute path of the tool.
    #[must_use]
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// The device of the tool's file.
    #[must_use]
    pub const fn device(&self) -> u64 {
        self.device
    }

    /// The inode of the tool's file.
    #[must_use]
    pub const fn inode(&self) -> u64 {
        self.inode
    }
}

/// A system tool that was judged: its identity and the open handle that was judged. Only a node makes one, from the closed list of
/// its family: no field is public (the `compile_fail` row below proves only that, the seal itself is the checked rule OS-4), so no other crate can pair a listed identity with a handle of its own.
///
/// ```compile_fail,E0451
/// fn forge(identity: fs_os_contract::ToolIdentity, handle: fs_os_contract::OsHandle) -> fs_os_contract::TrustedTool {
///     fs_os_contract::TrustedTool { identity, handle }
/// }
/// ```
#[derive(Debug)]
pub struct TrustedTool {
    identity: ToolIdentity,
    handle: crate::handle::OsHandle,
}

#[cfg_attr(
    not(any(target_os = "linux", target_os = "android")),
    allow(dead_code, reason = "only the linux nodes make these values so far")
)]
impl TrustedTool {
    #[doc(hidden)]
    #[must_use]
    pub fn new(identity: ToolIdentity, handle: crate::handle::OsHandle) -> Self {
        Self { identity, handle }
    }

    /// TEST DOUBLE, only behind the cfg `fs_os_fake` (a release build with it does not compile): a tool made up for a test, with NO
    /// judgement. Its identity is `path` and the device and inode of the file it holds open (the file `path` when there is one, else
    /// `/dev/null`), so a row can run a pretended privilege that records it.
    ///
    /// # Panics
    /// When neither the file nor `/dev/null` can be opened.
    #[cfg(all(fs_os_fake, unix))]
    #[must_use]
    pub fn made_up_for_kit(path: &std::path::Path) -> Self {
        use std::os::unix::fs::MetadataExt as _;
        let file = std::fs::File::open(path)
            .or_else(|_| std::fs::File::open("/dev/null"))
            .expect("a file to hold open");
        let meta = file.metadata().expect("the facts of the open file");
        Self::new(
            ToolIdentity::new(path.to_path_buf(), meta.dev(), meta.ino()),
            file.into(),
        )
    }

    /// The path, device and inode of the judged file.
    #[must_use]
    pub const fn identity(&self) -> &ToolIdentity {
        &self.identity
    }

    /// The judged handle, borrowed (run through it where the system has `fexecve` or `execveat`; never hand its number to a child).
    #[must_use]
    pub fn handle(&self) -> crate::handle::OsBorrowed<'_> {
        crate::handle::borrowed(&self.handle)
    }
}

/// The closed list of system tools of this node (`rpm`, `dpkg`, `pacman`, `pkexec`; the list is DATA of the family, filled per distro).
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::TrustedProgramPart for Mine {}
/// ```
pub trait TrustedProgramPart: Sealed {
    /// The tool at `path`, judged by handle under the compiled system floor of the node, if its path is on the node's compiled list.
    /// The caller passes no list and no anchors: a path off the list is refused however harmless its name, and a shell, interpreter
    /// or launcher is refused by name and by identity.
    ///
    /// # Errors
    /// `Away` when the family or the distro has no list (`UnknownDistro`); `Refused(NotTrusted)` for a path off the list.
    fn trust_tool(&self, _path: &std::path::Path) -> Answer<TrustedTool> {
        away(AwayReason::NotAnswered)
    }

    /// Judges the path of a trusted tool again, from the root and under the SAME compiled floor of the node, right before a start that
    /// goes by path, and compares device, inode AND the judged handle's file with it.
    ///
    /// # Errors
    /// `Away` when the family has no list; `Refused` when the path is no longer trusted or is another file now.
    fn recheck_tool(&self, _tool: &TrustedTool) -> Answer<()> {
        away(AwayReason::NotAnswered)
    }
}

/// The domain word of a plan id: the plan format and a zero byte, so a digest of a plan is never the digest of anything else.
pub const PLAN_ID_DOMAIN: &[u8] = b"fs-install-plan/1\0";

/// The id of one install plan: the SHA-256 of the signed plan file (with the domain word of the plan format, [`PlanId::of_plan`]), written as
/// 64 lowercase hex digits. The ONLY argument an elevated command carries, so no free text, option or path can reach the program that runs
/// with administrator rights, and the person approves exactly the bytes that were signed: a plan changed after the prompt has another id.
/// Equality is constant-time (it is a digest).
///
/// ```
/// let hex = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
/// let id = fs_os_contract::PlanId::from_hex(hex).expect("64 hex digits");
/// assert_eq!(id.to_hex(), hex);
/// assert!(fs_os_contract::PlanId::from_hex("--help").is_none());
/// assert!(fs_os_contract::PlanId::from_hex("00112233445566778899aabbccddeeff").is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanId(fs_core_value::Digest);

impl PlanId {
    /// The id a digest makes (the digest of the signed plan file: the door computes it from the bytes it verified).
    #[must_use]
    pub const fn from_digest(digest: fs_core_value::Digest) -> Self {
        Self(digest)
    }

    /// The id of the plan file `plan`: the SHA-256 of the domain word [`PLAN_ID_DOMAIN`] and the EXACT bytes. This is the ONE definition: the
    /// plan writer names the id with it, the door checks it over the bytes it verified, and the install helper recomputes it, so the person who
    /// sees the id in the prompt approves exactly the bytes that were signed.
    #[must_use]
    pub fn of_plan(plan: &[u8]) -> Self {
        use sha2::{Digest as _, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(PLAN_ID_DOMAIN);
        hasher.update(plan);
        Self(fs_core_value::Digest::from_bytes(hasher.finalize().into()))
    }

    /// The digest this id is.
    #[must_use]
    pub const fn digest(&self) -> &fs_core_value::Digest {
        &self.0
    }

    /// The id read from exactly 64 lowercase hex digits; anything else (an option, a path, upper case, a wrong length) is `None`.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        fs_core_value::Digest::parse(text).ok().map(Self)
    }

    /// The 64 lowercase hex digits.
    #[must_use]
    pub fn to_hex(&self) -> String {
        self.0.to_string()
    }
}

/// ONE command that needs administrator rights: a judged program and the id of ONE plan. There is no list of free arguments: the
/// program (the install helper of the family) reads the plan itself as the person and builds its own typed flags. Only built from a
/// [`TrustedTool`]; the node decides in `argv_for` whether that tool is the helper it runs.
///
/// ```compile_fail,E0451
/// fn forge(program: fs_os_contract::ToolIdentity, plan: fs_os_contract::PlanId) -> fs_os_contract::ElevatedCommand {
///     fs_os_contract::ElevatedCommand { program, plan }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElevatedCommand {
    program: ToolIdentity,
    plan: PlanId,
}

impl ElevatedCommand {
    /// The command: the judged `tool` and the plan it is to carry out.
    #[must_use]
    pub fn new(tool: &TrustedTool, plan: PlanId) -> Self {
        Self {
            program: tool.identity.clone(),
            plan,
        }
    }

    /// The judged program.
    #[must_use]
    pub const fn program(&self) -> &ToolIdentity {
        &self.program
    }

    /// The plan.
    #[must_use]
    pub const fn plan(&self) -> PlanId {
        self.plan
    }
}

/// Ask the person for administrator rights for exactly ONE command: never cached, never silent.
///
/// A crate outside `fs-os-contract` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_os_contract::PrivilegePart for Mine {}
/// ```
pub trait PrivilegePart: Sealed {
    /// Does this family have a prompt at all? A question that needs no command and no trusted program: an installer asks it BEFORE it
    /// builds a plan, and a row on a family without a prompt asks it without an install helper being there.
    ///
    /// # Errors
    /// `Away(no-elevation)` where the family cannot ask (web, ios, android, harmony); `Away(not-answered)` where the family has a prompt
    /// that is not built yet (windows). `Ok` does NOT say the install helper is installed: that is the trusted-program part's answer.
    fn can_ask(&self) -> Answer<()> {
        away(AwayReason::NoElevation)
    }

    /// The command line that runs this ONE command through the family's prompt (it does not run it).
    ///
    /// # Errors
    /// `Away` where the family cannot ask (web, ios, android, harmony); `Refused(NotTrusted)` when the command's program is not the
    /// install helper of the family (the prompt never starts any other program). Honest limit (card): the polkit rule of the helper
    /// being `auth_admin` is read by a later part that runs `pkaction`; polkit's own default for `pkexec` is `auth_admin` too.
    fn argv_for(&self, _command: &ElevatedCommand) -> Answer<Vec<OsString>> {
        away(AwayReason::NoElevation)
    }
}

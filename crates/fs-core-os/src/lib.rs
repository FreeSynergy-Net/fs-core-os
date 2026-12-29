//! `fs-core-os`: the platform-free contract of the operating-system families, each fact carried as a value.
//!
//! Pattern: Facade over the contract - the parts (`PeerPart`, `TrustedPathPart`, `PrivilegePart`, ...), the node that groups them (`OsNode`),
//! the values they answer with (`PeerFacts`, `Answer`, `Away`, the package-system values) and the stand-ins that answer every part `Away`
//! (`RootNode`, `WebNode`, `WindowsNode`, `HarmonyNode`, `AndroidNode`). No operating-system call, no `cfg` of a family: a real family
//! (`fs-os-unix-peer`, later windows, android) implements the parts and picks its node; cross-platform code depends on this crate only.
//!
//! Every OS behaviour is a PART on a family node (`OsNode`), each with an `Away` default; the root node answers every part away. The security
//! parts have the hidden supertrait `Sealed`, implemented by the `fs-os-*` family only (a tool check keeps it so).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod android_node;
mod away;
#[cfg(fs_os_fake)]
pub mod fake;
mod handle;
mod harmony_node;
#[cfg(fs_os_fake)]
pub mod kit;
mod node;
mod package_system;
mod parts;
mod peer_facts;
#[doc(hidden)]
pub mod sealed;
mod web_node;
mod windows_node;

pub use android_node::AndroidNode;
pub use away::{Answer, AwayReason, Refusal, RefusedReason, away};
pub use handle::{OsBorrowed, OsHandle};
pub use harmony_node::HarmonyNode;
pub use node::{OsNode, RootNode};
pub use package_system::{
    ALLOWED_FLAGS, Anchor, Argument, BUFFER_BYTES, ElevatedRun, ElevationEnd, ElevationStage,
    Ended, Fact, Fingerprint, Finished, InstallScope, KeyId, Launch, MAX_BYTES, MAX_FILES,
    MAX_LINES, NAME_MAX, Native, Order, Origin, OsRefusal, OsRefusalKind, PACKAGE_STATE,
    PackageFiles, PackageSystem, PackageSystemName, PackageWork, PlaceRefusal, Prepared, Presence,
    PrivatePath, Privilege, RepoId, RootRun, RunOutput, START_ENV, SignatureClaim, Staged,
    SystemVersion, TailBuffer, Together, parts_are_plain,
};
pub use package_system::{
    GROUP_KEY_MAX, GroupScheme, InstalledList, InstalledPackage, MAX_GROUPS, MAX_LISTED,
    OursOnlyReason, PackageGroup, Reach,
};
pub use package_system::{
    InstallPlan, MAX_PLAN_BYTES, MAX_STEPS, PLAN_FORMAT, PlanNonce, PlanRefusal, PlanStep,
    PlanSystem, STAGED_NAME_MAX, StagedName,
};
pub use parts::{
    BootClockPart, Duplex, ElevatedCommand, FileHandlePart, ImageIdentity, Install, Judged,
    KeyFilePart, Link, LinkKind, LinkPart, ModuleFolder, ModuleFolderPart, PACKAGED_MODULES,
    PLAN_ID_DOMAIN, PackageSystemPart, PathFloor, PathTarget, PeerPart, PlacesPart, PlanId,
    PrivateFolder, PrivateFolderPart, PrivilegePart, ProcessImagePart, ProcessesPart, Running,
    SYSTEM_DATA, ToolIdentity, TrustedPathPart, TrustedProgramPart, TrustedTool,
};
pub use parts::{
    CONSENT_LIFETIME, ConsentKind, ConsentProof, ConsentRequest, MAX_PIXELS, Pixels, ScreenId,
    ScreenPart, ScreenPicture, ScreenTarget, ScreenWays, Spent, TakeId, WindowFacts, WindowGrab,
    WindowId, WindowOwner, WindowView, ask_consent, grab,
};
pub use parts::{
    ListenPlace, Listener, Listening, OutputFolder, OutputFolderPart, OutputSink, PassedFile,
};
pub use parts::{
    MAX_ARGS, MAX_SAMPLE_BYTES, MAX_SAMPLE_FILES, Network, Piece, Pieces, RecipeArg, RunId,
    SampleFile, SealedOrder, SealedPlan, SealedProcess, SealedRun, SealedStartPart, StartRecipe,
    TEXT_MAX, start_sealed, sweep_sealed,
};
pub use parts::{PROMPT_ANSWER_LIFETIME, PromptAnswer, PromptCall, RequestDigest, TrustedPrompt};
pub use peer_facts::{PeerFacts, ProcessStart, UserId};
pub use web_node::WebNode;
pub use windows_node::WindowsNode;

//! The parts of an OS: what a family answers, each with the Away default.
//!
//! Pattern: Template + Null Object - one small trait per OS behaviour; every method has a default that answers `Away`, so a node
//! writes only its difference and a family without the part is refused by the caller, never given a weaker answer. The SECURITY parts
//! (`PeerPart`, `TrustedPathPart`, `TrustedProgramPart`, `ProcessImagePart`, `KeyFilePart`, `PrivateFolderPart`, `FileHandlePart`,
//! `PrivilegePart`, `BootClockPart`, and the `Duplex` stream) are SEALED: only the node types of this crate implement them. The
//! replaceable parts (`LinkPart`, `PlacesPart`, `ProcessesPart`, `PackageSystemPart`) are open. Secret random is not a part at all:
//! it is the function `random`, chosen inside this crate by target, never passed in.

mod files;
mod folder_owner;
mod identity;
mod listen;
mod module_folder;
mod open;
mod output;
mod programs;
mod screen;
mod screen_prompt;
mod screen_proof;
mod screen_values;
mod screen_window;
mod sealed_order;
mod sealed_profile;
mod sealed_start;
mod sealed_values;

pub use files::{
    FileHandlePart, Install, Judged, KeyFilePart, PACKAGED_MODULES, PathFloor, PathTarget,
    PrivateFolder, PrivateFolderPart, SYSTEM_DATA, TrustedPathPart,
};
pub use folder_owner::{FolderOwner, OsAccount};
pub use identity::{BootClockPart, Duplex, ImageIdentity, Link, PeerPart, ProcessImagePart};
pub use listen::{ListenPlace, Listener, Listening};
pub use module_folder::{ModuleFolder, ModuleFolderPart};
pub use open::{LinkKind, LinkPart, PackageSystemPart, PlacesPart, ProcessesPart, Running};
pub use output::{OutputFolder, OutputFolderPart, OutputSink, PassedFile};
pub use programs::{
    ElevatedCommand, PLAN_ID_DOMAIN, PlanId, PrivilegePart, ToolIdentity, TrustedProgramPart,
    TrustedTool,
};
pub use screen::{ConsentRequest, ScreenPart, ScreenPicture, ask_consent, grab};
pub use screen_prompt::{
    PROMPT_ANSWER_LIFETIME, PromptAnswer, PromptCall, RequestDigest, TrustedPrompt,
};
pub use screen_proof::{CONSENT_LIFETIME, ConsentProof, Spent};
pub use screen_values::{
    ConsentKind, MAX_PIXELS, Pixels, ScreenId, ScreenTarget, ScreenWays, TakeId, WindowFacts,
    WindowGrab, WindowId, WindowOwner, WindowView,
};
pub use screen_window::{MAX_PROGRAM_NAME, ProgramName, WindowSize};
pub use sealed_order::{RunId, SealedOrder, SealedPlan};
pub use sealed_profile::sweep_sealed;
pub use sealed_start::{SealedProcess, SealedRun, SealedStartPart, start_sealed};
pub use sealed_values::{
    MAX_ARGS, MAX_SAMPLE_BYTES, MAX_SAMPLE_FILES, Network, Piece, Pieces, RecipeArg, SampleFile,
    StartRecipe, TEXT_MAX,
};

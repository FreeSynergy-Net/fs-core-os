# Changelog

## Unreleased

- Added (AI-written, Claude Sonnet 5.5): the crate `fs-os-contract` 0.1.0, the platform-free contract of the OS families (moved here from `fs-core-os`, split by the ruling that nothing but the main objects is core): the parts (`PeerPart`, `TrustedPathPart`, `PrivilegePart`, `BootClockPart`, the package-system part and the others), `OsNode` and `RootNode`, the values the parts answer with (`PeerFacts`, `Answer`, `Away`, the package-system values), the stand-ins that answer every part away (`WebNode`, `WindowsNode`, `HarmonyNode`, `AndroidNode`), and the fakes and the kit behind the rustc cfg `fs_os_fake` (was `fs_core_os_fake`). `PeerFacts` moved here from `fs-core-contract`. The seal of the security parts is the hidden pub trait `Sealed` (`fs_os_contract::sealed`), implemented by the `fs-os-*` family only; not forgeable outside the family by a checked rule (card OS-4), not by the compiler. The Unix and Linux code is the crate `fs-os-unix-peer` in the repo `fs-os-unix`. No re-export of the old names.
- Added (AI-written, Claude Sonnet 5.5): the screen part of `fs-os-contract`: `ScreenPart` (sealed; `ways`, `now`, `ask_consent`, `window_facts`, `pixels_of`, and the fixed procedure `grab`), `OsNode::screen` (default away, so no family breaks), `ConsentProof` (made only by a family's consent, hidden constructor, one target, one take, 30 seconds, not `Clone`, consumed by the grab), `ScreenPicture` with the consent kind, `Pixels` (bounded), the new refusal codes `no-screen`, `expired`, `wrong-take`, `minimized`, `covered`, `not-our-window`; the kit fake `FakeScreen` and the rows `tests/screen_rows.rs`. Not run locally (only `cargo check`); CI is the first run.
- Changed (behaviour, AI-written, Claude Sonnet 5.5): the Android node gave Linux answers (it forwarded to the Linux node); it is now an away stand-in like the web, windows and harmony nodes, until its own family repo.

## 0.0.1

- Added (AI-written, Claude Sonnet 5.5, c8): `OsRoot`, the root family (name `os`, no parent, fits no host, every part away); test row K1 of the `fs-kernel-os` kit. Working version, only lightly tested.

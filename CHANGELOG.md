# Changelog

## Unreleased

- Added (AI-written, Claude Sonnet 5.5): the crate `fs-os-contract` 0.1.0, the platform-free contract of the OS families (moved here from `fs-core-os`, split by the ruling that nothing but the main objects is core): the parts (`PeerPart`, `TrustedPathPart`, `PrivilegePart`, `BootClockPart`, the package-system part and the others), `OsNode` and `RootNode`, the values the parts answer with (`PeerFacts`, `Answer`, `Away`, the package-system values), the stand-ins that answer every part away (`WebNode`, `WindowsNode`, `HarmonyNode`, `AndroidNode`), and the fakes and the kit behind the rustc cfg `fs_os_fake` (was `fs_core_os_fake`). `PeerFacts` moved here from `fs-core-contract`. The seal of the security parts is the hidden pub trait `Sealed` (`fs_os_contract::sealed`), implemented by the `fs-os-*` family only; a tool check keeps it so (card OS-4). The Unix and Linux code is the crate `fs-os-unix-peer` in the repo `fs-os-unix`. No re-export of the old names.

## 0.0.1

- Added (AI-written, Claude Sonnet 5.5, c8): `OsRoot`, the root family (name `os`, no parent, fits no host, every part away); test row K1 of the `fs-kernel-os` kit. Working version, only lightly tested.

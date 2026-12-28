# fs-os-contract

The platform-free contract of the operating-system families of FreeSynergy (written with AI help, Claude Sonnet 5.5): the parts a family answers (peer, trusted path and program, process image, key file, private and module folder, privilege, boot clock, link, places, processes, package system), the node that groups them (`OsNode`), the values they answer with (`PeerFacts`, `Answer`, `Away`, the package-system values) and the stand-ins that answer every part away (`RootNode`, `WebNode`, `WindowsNode`, `HarmonyNode`, `AndroidNode`).

No operating-system call and no family `cfg` here (the handle alias and the test fakes are the two noted exceptions): a real family, such as `fs-os-unix-peer`, implements the parts and picks its node. Cross-platform code depends on this crate only. The security parts carry the hidden supertrait `Sealed`, implemented by the `fs-os-*` family only: not forgeable outside the family by a checked rule (OS-4 of the CHECKLIST), not by the compiler. The `compile_fail` rows of the value types prove only that their fields are private.

The fakes and the kit of the package kinds exist only behind the rustc cfg `fs_os_fake` (never a cargo feature); a release build with the cfg does not compile.

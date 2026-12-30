# fs-core-os

The operating-system contract of FreeSynergy, as the crate `fs-core-os`: the parts a family answers (privilege, places, processes, package systems, link, screen, sealed start, output folder, and more), the `OsNode` every real family (`fs-os-unix`, `fs-os-linux`, `fs-os-windows`, later others) implements, the `RootNode` that answers every part *away* with a reason and fits no host (so a machine no family fits is handled loudly and closed, never by a guess), and the conformance kit (rows a family or a package system passes).

The contract is not the composition root: nothing here registers or picks a family; the program that starts a host does that. This repo holds no OS code: no system calls beyond what a value type needs. The OS code lives in the family repos.

## Status

0.2.0 (0.1.1 was the first release): lightly tested, the kit rows run in CI with the rustc cfg `fs_os_fake`. Open work is in CHECKLIST.md.

## Part of FreeSynergy

Built with the help of an AI assistant (Claude).

# fs-os-root

The root operating-system family of FreeSynergy: the object every real family (`fs-os-unix`, `fs-os-linux`, `fs-os-windows`, later `fs-os-bsd`, `fs-os-darwin`, `fs-os-android`) extends. It answers every part of the OS contract (`fs-kernel-os`: privilege, places, processes, activity, confinement, package systems) as *away* with a reason and fits no host, so a machine no family fits is handled loudly and closed, never by a guess.

It is the base family, not the composition root: nothing here registers or picks a family; the program that starts a host does that.

This repo holds no OS code: no `cfg`, no system crate (rule R1 of `CUT-os-ladder-wasm`). The OS code lives in the family repos.

## Status

0.0.1, working version, only lightly tested: the root family and the kit row K1. The own-files package system (usable on unix and windows) is the next item (see CHECKLIST.md).

## Part of FreeSynergy

Built with the help of an AI assistant (Claude).

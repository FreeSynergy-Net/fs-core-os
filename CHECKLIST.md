# Checklist: fs-os-root
- [ ] OS-4 (28.12.2026): the tool check in `check.yml` of every repo (owner C7): an `impl` of `fs_os_contract::sealed::Sealed` (or a call of the hidden constructors `Judged::new`, `PrivateFolder::new`, `ModuleFolder::new`, `TrustedTool::new`, `ToolIdentity::new`, `Link::new`, `PrivatePath` and `owned_handle`) outside the `fs-os-*` crates is red, with rows (ruling A3 option 2). Rust cannot seal across two crates; the seal guards against mistakes, the wall against hostile code is one OS user per process.
- [ ] OS-5 (28.12.2026): no public API of the door, the module host or the starter takes a security part from its caller; they get the node only through `this_node()` of the platform crate (a compiler fact to prove by a row in each consumer).
- [ ] OS-6 (28.12.2026): the release gate refuses the cfg `fs_os_fake` (the guard row `release_guard.rs` proves it for this crate); the crate `fs-os-contract` is not yet in the release workflow of this repo (`cargo-package`), add it with the first tag, pinned to the tool's accepted signer.
- [ ] OS-7 (28.12.2026): the windows node moves to the existing repo `fs-os-windows` (A1 ruling); until it does, `WindowsNode` stays here as an away stand-in. Web, harmony and android real code waits for its family repo; these three are away stand-ins only.
- [ ] OS-8 (28.12.2026): `OsHandle` and `OsBorrowed` are type aliases of the Unix descriptors under `cfg(unix)` (a platform type, no OS call); a platform-free handle type may replace them when the first non-Unix family gives a real part. The fake link in `fake.rs` uses `cfg(unix)` for the same reason (test double only).
- [ ] OS-9 (28.12.2026): `random` (a Unix function, `getrandom`) lives in `fs-os-unix-peer` and the connector calls it there; it becomes a part of the node (`RandomPart`, away by default) so cross-platform code depends on the contract only.

These are the open items for this repo (the OS ladder, plan: `PLAN-os-ladder-c8-2026-12-22.md`, owner C8).

- [ ] OS-1: the own-files package system (usable on unix and windows) as a `PackageSystem` kind of the root, with kit row K8 (the code of `fs-os-targz` moves here once; no pointer left).
- [ ] OS-2: the registry of the families (`fs-kernel-os` registry picks the most derived fitting family): the composition root that registers root, unix, linux, windows lives in the program, not here; a kit row over the real tree (K3) once `fs-os-unix` and `fs-os-windows` are indexed.
- [ ] OS-3: bump to `fs-kernel-os` 0.8.6 (the `Confinement` part: the root answers it away); kit K1 covers it.

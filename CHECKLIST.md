# Checklist: fs-os-root

These are the open items for this repo (the OS ladder, plan: `PLAN-os-ladder-c8-2026-12-22.md`, owner C8).

- [ ] OS-1: the own-files package system (usable on unix and windows) as a `PackageSystem` kind of the root, with kit row K8 (the code of `fs-os-targz` moves here once; no pointer left).
- [ ] OS-2: the registry of the families (`fs-kernel-os` registry picks the most derived fitting family): the composition root that registers root, unix, linux, windows lives in the program, not here; a kit row over the real tree (K3) once `fs-os-unix` and `fs-os-windows` are indexed.
- [ ] OS-3: bump to `fs-kernel-os` 0.8.6 (the `Confinement` part: the root answers it away); kit K1 covers it.

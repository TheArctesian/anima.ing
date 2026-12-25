# Design programme evidence

## 2026-12-25 · DS-00

The starting [dev revision](https://github.com/TheArctesian/anima.ing/commit/62d78a6837c23c81c6a50fd10e9233c814651cab) includes Settings and the earlier toast changes.
The [sidebar branch checks](https://github.com/TheArctesian/anima.ing/actions/runs/51693586315) passed.
The [combined candidate](https://github.com/TheArctesian/anima.ing/actions/runs/51695138478) has the same tree as the approved sidebar branch at 321f8ba29.
Track integration separately from candidate verification.

Run the [scanner](README.md) with the checkpoint as base and `--ref=3d4896f378b1ffbbab4d126bdb8cd623e5a8eb65`.
It found 1,083 candidate files and 684 declarations including 88 dynamic or unresolved declarations.
Five direct changes include HostingSections, Nav, CollapseToggle, HubStatus and LiveSessions.
Shared changes also invalidate dependent files. A WebKit search for /nav/Nav.svelte returned one DS-03 row.
All four evidence measures remain pending for each candidate until reviewed.
The design suite passed 378 tests with no failures. No new reference images were approved.

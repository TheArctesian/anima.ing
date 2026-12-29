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

## 2026-12-25 · DS-01 through DS-03

- At `689b16cbfa` the generated panel and control sizes retain 12 and 8 px. The selected phone icon uses its own palette’s surface. All 380 design tests passed, including mark contrast on the selected surface.
- At `7943464f92`, build the client and run `bun run --cwd apps/client gallery gallery/gallery.gallery.ts --grep 'navigation-'`. All 48 WebKit cases passed. Compared the dark 1280 sidebar with the pre-integration gallery at `82081c75a4`. The grouped connection area stays above Extensions and the selected Settings row has an inset mark.
- At `be30daf257` the same navigation filter with `GALLERY_PALETTE=nord GALLERY_WIDTHS=390,1440` passed all 18 cases. These are synthetic WebKit checks. Physical devices and spoken output remain unverified.
- At `adef0f1742`, `bun run --cwd design coverage:gallery` found 1,540 cases with all gallery declarations represented. 635 were marked to skip and 283 had no unambiguous named screen. The sets overlap. Check specialised galleries and their switches before classifying a gap.
- At `a89dec8117`, run `bun run --cwd design coverage --ref=a89dec8117` to reproduce the first five navigation discovery records. Source inspection identified 54 states. The 25 initial configuration bindings document the expected outcomes only. Further scenarios, independent reviews and execution evidence remain outstanding.

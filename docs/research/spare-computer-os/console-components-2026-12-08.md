# Console components and fluid layout: measurements (OS3-R19)

Version 1, 2026-12-08. Status: record of a measurement. It adds no requirement.

Method. Chromium (software rendering, no GPU) opened the console files of
`ced34f614` (before) and of the branch tip (after) with a synthetic QWebChannel
transport. Viewports: 1366x768 for navigation, 1920x1080 at device pixel ratio 1
and 2 for the hero (CPU throttle 4x), and 1080x1920 for the portrait panel.
The full browser suite (`os/tests/console/run.mjs`) also passes.

| Measure | Before | After |
|---|---|---|
| Console scripts and styles, bytes decoded | 566 137 | 283 506 |
| `hero-points.js` bytes | 419 715 | 129 084 (7 000 points, one colour in 16 steps) |
| Targets under 44 px on Overview at 1366x768 | 13 | 0 |
| Hero animation, 4x throttle, DPR 1: frames over 24 ms | 4 | 1 |
| Hero animation, 4x throttle, DPR 2: frames over 24 ms, slowest frame | 7, 49.9 ms | 1, 33.3 ms |
| Hero canvas pixels at DPR 2 | 1 144 900 | 508 369 (capped to DPR 1) |
| Portrait 1080x1920: grid columns, navigation direction | 2, column | 1, row |
| Portrait 1080x1920: main width | 812 px | 1015 px |
| Portrait 1080x1920: lock screen height used by the form | 22 % | 48 % |
| Layout shift over six page changes at 1366x768 | 0 | 0 |

The layout shift is zero in both runs of this transport, because the fixture
answers at once. The causes found by the review (a scrollbar that appears, a
header that fills in late) are removed in the CSS: `scrollbar-gutter: stable`
on `main`, a reserved height for the header status, and `content-visibility`
with `contain-intrinsic-size` on the workload lists. A run on the installed
computer is in HT-NEW-osvnc.

The hero stops while a remote connection is open, while the page is hidden, in
reduced motion, and after three frames longer than 24 ms.

## Follow-up that this task does not own

- `os/branding/render-hero.ts` still writes the old point format. Run it with
  the new form (`[x, y, size, step]` and `AnimaHeroInk`) before the next hero
  change, or the next generation grows the file again.
- `os/console/palette.py` and the installer palette keep their own colour
  constants. The console tokens now come from `design/tokens/`; the Qt palette
  and the installer are the next users of the generated output.
- There is no `logo.png` in `os/console/`: the wordmark is `wordmark.svg`, which
  is small. No image change was needed.

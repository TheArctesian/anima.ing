# Headless Mac displays on a phone (MRDP-T7)

2026-12-21. Keep Fit and the trackpad for this release. A second display remains a feasibility question.
The [host plan](../../plans/bundled-macos-rdp-plan.md) requires public APIs and the logged-in desktop.

## What the host can do

The [capture code](../../../crates/anima-rdp-host/mac_capture.m) reads the main display ID, looks it up in
ScreenCaptureKit and stops if the display is absent. It sets the stream size after that lookup.
Pointer events use the bounds of the selected display. A different stream size alone cannot make the Mac
lay out its windows in portrait orientation. Retain the existing capture and input permission checks.

[Apple's SCDisplay reference](https://developer.apple.com/documentation/screencapturekit/scdisplay)
describes selection from shareable content. [Quartz Display Services](https://developer.apple.com/documentation/coregraphics/quartz-display-services)
lists display discovery and mode changes. I found no public display creation API in those references.
A search of the macOS 27.3 SDK framework headers and Swift interfaces for CGVirtualDisplay,
createVirtualDisplay and “virtual display” returned no matches. This does not establish support on other SDKs.
Do not ship a dependency on the private API in [deferred work](../../deferred.md).

## Measured client behavior

I ran [fillDisplay](../../../apps/client/src/lib/sessions/view/remote/fit.ts) and
[trackpadLayout](../../../apps/client/src/lib/sessions/view/remote/touch/trackpad.ts)
with the 3024 × 1964 Mac fixture. Dimensions below are rounded CSS pixels.

| Available area | Whole picture at Fit | Touch layout |
| --- | --- | --- |
| Phone portrait 390 × 700 | 390 × 253 | 390 × 540 viewport above a 160 high pad. Pan horizontally. |
| Phone landscape 800 × 340 | 524 × 340 | 276 wide pad beside the picture. |
| Tablet 1024 × 768 | 1024 × 665 | No pad. |

At Fit a 32 source-pixel glyph is about 4 CSS pixels high in portrait. A matching desktop aspect ratio
could fill the pane, but text size would still depend on the Mac's logical resolution. The 47 display
and trackpad tests passed. These are geometry tests. They do not measure a live stream.

## Hardware checks still open

On a disposable Mac with no monitor or plug, record whether a logged-in desktop exposes a capturable
display after boot and after sleep. Try the oldest supported macOS and the release SDK system.
On each phone rotate twice, check the four corners and center, read terminal text and compare Fit with zoom.
Join from a second client. Verify that the first client's dimensions, pointer target and permissions stay intact.
Record the display IDs, arrangements and window positions before and after disconnect, a forced host exit
and restart. If a supported virtual display becomes available, repeat those checks with one per viewer.
Stop if the desktop cannot be captured. Never resize another person's display to recover the connection.

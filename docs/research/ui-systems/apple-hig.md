# Apple Human Interface Guidelines and Liquid Glass

## What it is

Design guidance for Apple's own platforms, built into SwiftUI, UIKit and AppKit. Liquid Glass (introduced June 2025) is a translucent layer for controls and navigation floating above content. Current releases are the 27 series (iOS and macOS 27 UI kits, September 2026). The latest guidance change seen is 28 October 2026 (touch on Mac). [1][2][3]

## Theming

- Colours are named by purpose (label, separator, window background, selected content), not by value, and adapt to light, dark and Increase Contrast. Custom colours need all these variants. [4]
- On macOS the person's chosen accent replaces the app's, unless the system setting is "multicolor". [4]
- iOS dark mode has two background sets, base and elevated, so foreground layers look nearer. [5]
- Apple advises against an in-app light/dark switch. [5]
- Glass has regular and clear variants, takes colour from what is behind it, and changes with system look and accessibility settings. Clear glass over bright content may need a 35% dark dimming layer. [6]

## Tokens

iOS reference values converted from published RGB. Apple says not to hard-code them. [4]

| Token | Light | Dark | Contrast light | Contrast dark |
|---|---|---|---|---|
| blue | #0088FF | #0091FF | #1E6EF4 | #5CB8FF |
| teal | #00C3D0 | #00D2E0 | #008198 | #3BDDEC |
| green | #34C759 | #30D158 | #008932 | #4AD968 |
| yellow | #FFCC00 | #FFD600 | #A16A00 | #FEDF43 |
| orange | #FF8D28 | #FF9230 | #C55300 | #FFA056 |
| red | #FF383C | #FF4245 | #E9152D | #FF6165 |
| systemGray | #8E8E93 | #8E8E93 | #6C6C70 | #AEAEB2 |
| systemGray5 | #E5E5EA | #2C2C2E | #D8D8DC | #363638 |
| systemGray6 | #F2F2F7 | #1C1C1E | #EBEBF0 | #242426 |

## Type, shape and density

- San Francisco, New York and SF Mono. Default/minimum: iOS 17/11 pt, macOS 13/10 pt. [7]
- macOS styles (size/line): Large Title 26/32, Title 1 22/26, Title 2 17/22, Title 3 15/20, Headline 13/16 bold, Body 13/16, Callout 12/15, Subheadline 11/14, Footnote and captions 10/13. [7]
- iOS at default size: Body 17/22, Subhead 15/20, Footnote 13/18, Caption 2 11/13; Dynamic Type scales up to 53 pt body. [7]
- Control size default/minimum: iOS 44/28 pt, macOS 28/20 pt. Padding about 12 pt around bezelled controls, 24 pt without. [8]
- Contrast: 4.5:1 up to 17 pt, 3:1 at 18 pt or bold; in dark mode aim for 7:1 on small custom text. [8][5]
- Corners are concentric: a control's radius follows its container and ultimately the hardware, so shapes got rounder. [2]
- Split views: prefer a 1 pt divider. [9]
- Touch on Mac keeps pointer-level size and density; controls expand on touch. [3]

## Motion

Purposeful, brief, interruptible; avoid adding motion to frequent interactions; never the only signal. Under Reduce Motion: less spring bounce, no depth or blur animation, fades instead of movement. [10][8] Glass controls morph into menus and popovers. [2]

## Components

64 component pages in eight groups. [11] Relevant: lists and tables, outline views, split views, sidebars, toolbars, windows, panels, popovers, sheets, menu bar, search and token fields, gauges, progress indicators, notifications, Live Activities, widgets.

## What makes it recognisable

- Two layers: floating glass for navigation and controls, plain content beneath, with a blurred "scroll edge effect" instead of solid bar backgrounds. [6][12]
- Mostly monochrome chrome; accent fills the background of the one prominent action. [4]

## Worth taking

1. **Name colour tokens by job, with four values each.** Add surface, text levels, separator, selected, selected-inactive and focus-ring properties; add `prefers-contrast: more` overrides to light and dark. [4]
2. **Dim selection in unfocused panes and windows.** AppKit has separate "unemphasized selected" colours. In a multi-pane layout, only the pane taking keys shows accent selection, so the keyboard target is visible. [4]
3. **Spend accent once per view.** Fill only the likeliest action; never make a destructive action the default button, even when likely. Stop, reboot and discard stay non-default. [13]
4. **Table behaviour.** Sortable, resizable columns; alternating row fills in wide tables; middle truncation where both ends identify an item; persistent selection across panes. Suits host names and paths. [14][9]
5. **Two sizes by input.** About 28 px controls and 13 px body on desktop; 44 px targets and 17 px body on phone. Treat 10 px as a floor, not a style. [7][8]

Also: at most two sidebar levels, then add a list pane; no critical actions at a sidebar's or window's bottom. [15][12]

## Avoid

- Imitating glass with CSS blur. Apple keeps it out of the content layer and uses it sparingly; dense status tables gain nothing. [6]
- Large concentric rounding: it follows Apple hardware and clashes with 2 and 4 px corners. [2]
- Copying system colours as text colours: default teal and yellow are bright; use a contrast-checked ramp. [4][8]

## Licence

The HIG is copyrighted Apple material and ships no open-source web code or token file. The San Francisco font licence allows only interface mock-ups for software on Apple operating systems, so it cannot be a web or cross-platform app's font. [16] Keep IBM Plex.

## Not found

- Values for semantic colours (labels, separators, window backgrounds): none published on the pages read.
- macOS system gray values, corner radii, table row heights, spacing scale, motion durations and easing.
- UI kit contents (not downloaded). SF Symbols licence terms (not checked).

## Sources

HIG = https://developer.apple.com/design/human-interface-guidelines

1. https://developer.apple.com/design/whats-new/
2. https://developer.apple.com/documentation/technologyoverviews/adopting-liquid-glass
3. HIG/designing-for-macos
4. HIG/color
5. HIG/dark-mode
6. HIG/materials
7. HIG/typography
8. HIG/accessibility
9. HIG/split-views
10. HIG/motion
11. HIG/components
12. HIG/layout
13. HIG/buttons
14. HIG/lists-and-tables
15. HIG/sidebars
16. https://developer.apple.com/fonts/

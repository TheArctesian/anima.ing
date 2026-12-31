# Warp: theming, components, design system

## What it is

Warp is a terminal that has grown into an environment for running coding agents. The client is open source Rust with its own GPU UI framework, not web technology. Latest changelog release: 2026.12.10 (v0.2026.12.09.08.19). Source values below are from `master` as read on 2026-12-23.

The look is flat and monochrome, with grey layers, one cyan accent and small corners.

## Theming

- A user theme is a small YAML file: `name`, `accent`, optional `cursor`, `background`, `foreground`, `details` (`darker` or `lighter`), 16 `terminal_colors`, and optional `background_image` with `path` and `opacity`. `accent` and `background` may be two-stop gradients. [Docs](https://docs.warp.dev/terminal/appearance/custom-themes)
- Everything else is derived. Surfaces, borders and overlays are the foreground or accent laid over the background at fixed opacities. [color.rs](https://github.com/warpdotdev/warp/blob/master/crates/warp_core/src/ui/theme/color.rs)
- Text colour is chosen per surface: theme foreground or background, whichever contrasts more; if neither passes 4.5:1, black or white. Buttons also nudge label colour until it passes. Non-text threshold is 3:1. [contrast.rs](https://github.com/warpdotdev/warp/blob/master/crates/warp_core/src/ui/color/contrast.rs)
- "Sync with OS" lets the user pick one theme for light and another for dark. [Themes](https://docs.warp.dev/terminal/appearance/themes)
- A separate "Enforce minimum contrast" setting covers terminal text. [Terminal docs](https://docs.warp.dev/_llms-txt/terminal.txt) No high-contrast theme was found.

## Tokens

Percentages are opacity. Sources: [color.rs](https://github.com/warpdotdev/warp/blob/master/crates/warp_core/src/ui/theme/color.rs), [default_themes.rs](https://github.com/warpdotdev/warp/blob/master/app/src/themes/default_themes.rs).

| Token | Light | Dark |
|---|---|---|
| background | #FFFFFF | #050505 |
| foreground | #111111 | #FFFFFF |
| accent | #00C2FF | #19AAD8 |
| ANSI red (normal) | #C30771 | #FF8272 |
| ANSI green | #10A778 | #B4FA72 |
| ANSI yellow | #A89C14 | #FEFDC2 |
| `neutral_1` to `neutral_4` (surfaces) | fg 5, 10, 15, 20% over bg | same |
| `fg_overlay_1` to `7` | 5, 10, 15, 20, 40, 60, 90% | same |
| `accent_overlay_1` to `4` | 10, 25, 40, 60% | same |
| text main, sub, disabled | 90, 60, 40% | same |
| `ui_error_color` | rgb(188,54,42) | same |
| `ui_warning_color` | rgb(194,128,0) | same |
| `ui_green_color` | rgb(28,160,90) | same |

The code is not fully consistent: `CustomDetails` says disabled text is 20%, while `text_disabled` uses 40%.

## Type, shape and density

- UI font Roboto, terminal font Hack. UI size 12, command palette 14, dialog header 18, overline 10. [appearance.rs](https://github.com/warpdotdev/warp/blob/master/crates/warp_core/src/ui/appearance.rs), [app loader](https://github.com/warpdotdev/warp/blob/master/app/src/appearance.rs)
- Buttons: height 32 (14 semibold, 16 icon, 12 side padding) or 24 (12 semibold, 14 icon, 8 padding). [params.rs](https://github.com/warpdotdev/warp/blob/master/crates/ui_components/src/button/params.rs)
- Corners: 4 on buttons, list rows and key caps; 8 on dialogs. Borders 1. Dialog padding base 12, 24 at the sides. [crate](https://github.com/warpdotdev/warp/tree/master/crates/ui_components/src)
- Users can set terminal font, size, weight and line height; an off-by-default compact mode tightens space between command blocks. [Terminal docs](https://docs.warp.dev/_llms-txt/terminal.txt)

## Motion

Little was found. The source has keyframe spinners and shimmering text, the latter repainting about every 32 ms. [shimmering_text.rs](https://github.com/warpdotdev/warp/blob/master/crates/warpui_core/src/elements/gui/shimmering_text.rs) Toasts dismiss themselves after a few seconds and pause on hover. [Notifications](https://docs.warp.dev/agents/capabilities/agent-notifications/) No duration or easing scale and no reduced-motion setting turned up.

## Components

- A newer crate has six: button, dialog, keyboard shortcut, lightbox, switch, tooltip. Button styles are Primary, Secondary, Naked, Disabled. [crate](https://github.com/warpdotdev/warp/tree/master/crates/ui_components/src)
- Older app parts include breadcrumb, tab selector and status icon. [app](https://github.com/warpdotdev/warp/tree/master/app/src/ui_components)
- Row highlight: idle text is the sub colour with no fill; hover adds 10% foreground; selected adds 20%. [item_highlight.rs](https://github.com/warpdotdev/warp/blob/master/app/src/ui_components/item_highlight.rs)
- Agent states pair a shape with a colour: in progress (clock loader, magenta), done (check, green), error (triangle, red), reconnecting (loader, yellow), blocked (stop square, yellow), cancelled (stop square, grey). Plus waiting. [conversation.rs](https://github.com/warpdotdev/warp/blob/master/app/src/ai/agent/conversation.rs)
- Attention: a status icon on each tab, an unread badge, up to two corner toasts, and a mailbox filtered All, Unread, Errors. [Notifications](https://docs.warp.dev/agents/capabilities/agent-notifications/)

## What makes it recognisable

1. A whole interface grown from background, foreground and accent, so any terminal palette restyles all of it.
2. The terminal is the page: commands and output group into blocks, and a failed one gets a red tint and side bar. [Blocks](https://docs.warp.dev/terminal/blocks/block-basics/)

## Worth taking

1. **Derive the ramp.** In the app's CSS, define background, foreground and accent per scheme, then surfaces with `color-mix()` at 5, 10, 15, 20% and overlays for hover (10%) and selected (20%). Tune light mode separately; Warp reuses the same percentages.
2. **Test contrast per surface.** Add a check that every text and status token passes 4.5:1 (text) or 3:1 (icons) on every surface it can sit on, in both schemes.
3. **One status set with shape and colour.** Use the same icon and word for running, done, blocked, error, reconnecting and cancelled across machines, sessions and agents.
4. **Attention model.** Split events into "needs you", "failed" and "finished". Show a mark on the object, a mailbox with Unread and Errors filters, and at most two toasts, marked read on visit. "Needs you" can drive the one-thing page.
5. **Two button heights (32, 24) and a key cap inside the button.** Keep phone targets larger.

## Avoid

- Text hierarchy by opacity alone: 60% and 40% text can fail contrast on tinted surfaces.
- Using terminal ANSI colours for status: a user theme can change what "error" looks like. Keep status tokens separate.
- Gradients and background images; they work against a quiet operational screen.

## Licence

`warpui_core` and `warpui` are MIT. Everything else, including `warp_core` (theme and contrast code) and `ui_components`, is AGPL v3. [README](https://github.com/warpdotdev/warp#licensing) Do not copy or translate AGPL code into the app unless it can meet AGPL terms. Reimplement the ideas. Bundled fonts carry their own licences.

## Not found

- Public token or design-system site. Linked Figma files were not opened.
- Motion durations, easing, reduced-motion support.
- A spacing scale, table row heights, tab heights.
- Phone layout and its values. The home page says runs can be watched and steered from web and mobile, with no design detail. [warp.dev](https://www.warp.dev/)
- Several long docs pages were only partly read.

## Sources

Inline links, plus https://github.com/warpdotdev/warp and https://docs.warp.dev/changelog/2026/

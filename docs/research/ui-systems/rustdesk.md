# RustDesk

## What it is
An open-source remote desktop and support tool you can self-host. Read here: release 1.5.5 (2026-12-08). The current UI is Flutter; an older Sciter UI (`src/ui`) is still in the tree. There is no published design system or design site that I found.

## Theming
Flutter `ThemeData` for light and dark, with Material 3 switched off, plus two extensions: `ColorThemeExtension` (borders, highlight, toast, divider) and `TabbarTheme`. All of it sits in one large file, `flutter/lib/common.dart`; the tab theme is in `tabbar_widget.dart`. Many widgets also hard-code colours.

Users pick Light, Dark or Follow System. Admins can preset `theme` (`dark`, `light`, `system`) for managed clients. The paid custom client changes name, logo and icon; I found no option for changing colours. No high-contrast theme seen in the files read.

## Tokens
| Token | Light | Dark |
|---|---|---|
| `accent` | #0071FF | same |
| `accent50` / `accent80` | #0071FF at alpha 77 / AA (hex) | same |
| `button` (session toolbar) | #2C8CFF | same |
| scaffold and dialog background | white | #18191E |
| `grayBg` / `cardColor` | #EFEFF2 | #24252B |
| `hoverColor` | #E0E0E0 | #2D2E35 |
| `border` | #CCCCCC | #555555 |
| `border2` | #BBBBBB | #E5E5E5 |
| `highlight` | #E5E5E5 | #3F3F3F |
| `errorBannerBg` | #FDEEEB | #470F2D |
| tab unselected text | #707070 | #C0C0C0 |
| tab divider | #EEEEEE | #404040 |
| `kColorWarn` (also offline dot) | #F5853B | same |
| online dot | Material `Colors.green` | same |
| service ready / failed dot | #32BEA6 / #E04F5F | same |

## Type, shape and density
- No app text face is set; bundled fonts are icon fonts (one password field names `WorkSans`).
- Sizes: titleLarge 19, titleSmall and body 14, small 12 (line height 1.25), labelLarge 16. The device's own ID is 22; settings titles 20, content 15.
- Text scaling is forced to 1.0, so system text size is ignored.
- Radius: dialogs 18, grid cards 16, desktop text buttons 18, buttons, inputs and menus 8, tiles 5, legacy flat button 2.
- Peer views: grid 220x140, tile 220x42, list row 45. Desktop tab bar 28; file rows 30, header 25; toolbar button 32.
- Depth: dialogs elevation 15 with 1px border; toolbar elevation 3; scrollbar thickness 6.
- Phones: bottom navigation bar; page width capped at 600.

## Motion
Very little. Tab transition duration is zero. Desktop removes ripples and splash. Tooltips wait 1.5 s. One toolbar control swaps with a 220 ms ease-out/ease-in. I saw no reduced-motion handling in the files read.

## Components
Home: a narrow left pane (200px) with this machine's ID and one-time password, and a right pane to connect out and browse peers. Peer tabs cover recent, favourites, discovered, address book and group, each viewable as grid, tile or list. Others: draggable tab bar, session toolbar that docks to any of four edges and collapses to a handle, file manager, terminal, settings cards (540 wide), dialogs (max 500; Esc cancels, Enter submits, Tab moves focus), and the incoming-connection window with a gradient identity header and a row of permission toggles.

## What makes it recognisable
- Two-way home screen: "be reached" on the left, "reach out" on the right, with the ID set large beside a 2px blue bar.
- Each peer gets its own colour, hashed from ID and platform (`str2color`), behind the OS logo.

## Worth taking
- **Permissions visible during a session.** The host window shows each granted capability as an on/off icon that can be changed live. For supervising coding agents and VNC/SSH sessions: put a small row of capability toggles on each live session and agent header, with text labels.
- **Dockable, collapsible session toolbar.** Let the VNC/RDP bar move to any edge, collapse to a handle and remember this per session, so it never covers the remote taskbar.
- **One peer collection, three densities.** A saved grid/tile/list switch on the fleet view would let the quiet table and the control room share one data model.
- **Admin-presettable appearance and hidden controls.** Options resolve Override, then Strategy, then User, then Default. For hosted or managed installs, adopt one documented order for theme and view settings.
- **Keyboard contract for every dialog**, implemented once: Esc cancels, Enter submits, focus stays inside.

## Avoid
- Status shown by a 6px dot with colour and tooltip only; phones have no hover. Add a word or shape.
- Hashed per-peer fills: they compete with status colour and contrast is not controlled. It would break a one-accent cool grey system.
- Loose literals and a gradient help card (#E242BC to #F4727C) beside the theme; radii span 2 to 18.
- Forcing text scale to 1.0.
- `ColorThemeExtension.lerp` interpolates several fields from `shadow`, so theme transitions can pass through wrong colours. Test theme switching per token.

## Licence
AGPL-3.0. Copying code or assets (icons, SVGs, icon fonts) into an app would bring AGPL obligations, including source offer to network users. Treat it as reference for behaviour and ideas only; do not copy. Name and logo are RustDesk's branding.

## Not found
- A design system, token file, or design guidelines.
- Hex values for Flutter named colours (`Colors.green`, `black87`, greys).
- Contrast or accessibility statements.
- How it looks when run: this is from source and docs only; no screenshots checked.

## Sources
- https://rustdesk.com
- https://github.com/rustdesk/rustdesk/releases/tag/1.5.5
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/common.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/consts.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/main.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/pubspec.yaml
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/common/widgets/peer_card.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/common/widgets/peers_view.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/desktop/widgets/tabbar_widget.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/desktop/widgets/remote_toolbar.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/desktop/pages/desktop_home_page.dart
- https://github.com/rustdesk/rustdesk/blob/1.5.5/flutter/lib/desktop/pages/server_page.dart
- https://rustdesk.com/docs/en/self-host/client-configuration/advanced-settings/
- https://github.com/rustdesk/rustdesk/blob/1.5.5/LICENCE

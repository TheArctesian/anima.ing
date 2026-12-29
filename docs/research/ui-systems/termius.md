# Termius: theming, components and design system

Checked 2026-12-23. Closed source.

## What it is

A commercial SSH client for desktop and phone, with synced vaults, SFTP and team sharing. Latest versions: desktop 10.4.1 (2026-11-09), iOS 8.3.0 and Android 8.1.0 (both 2026-12-17). A redesign began on desktop in mid-2024 (horizontal tabs, command palette), reached iOS in February 2025 and Android in March 2025.

## Theming

There are two layers.

- **App appearance.** Desktop has followed the OS light or dark setting since 7.15.1 (2021), with a manual switch since 7.38.2 (2022). Android gained follow-system in 5.9.4 (2023).
- **Terminal theme.** A named colour set from a long bundled list (Gruvbox, Catppuccin, Flexoki, Everforest, seasonal ones and more), chosen with font and size. Desktop 8.8.2 made the terminal side panel take the theme's colours. On iPhone (5.7.0) and iPad (5.0.0) the whole terminal screen does, and iOS 8.3.0 extended this to SFTP.

A theme can be set per host, or on a group that its hosts inherit. The docs suggest red for production.

## Tokens

No app tokens are published. These come from the dark marketing site, not the app.

| Role (marketing site only) | Light | Dark |
|---|---|---|
| Page background | unknown | rgb(5, 11, 25) |
| Cookie button fill | unknown | rgb(32, 145, 246), white text |
| Sign up button fill | unknown | rgba(71, 151, 248, 0.1) |

## Type, shape and density

- Marketing site: CircularXX; button corners 8px (cookie) and 10px (Sign up).
- Terminal fonts: FiraCode, JetBrains Mono, Meslo, Source Code Pro, DejaVu Sans Mono, Ubuntu Mono, Cascadia Code and others, with Nerd Font v3.
- App, by eye from published screenshots (some from 2024): rounded tiles and tabs, soft filled surfaces more than rules, two-line rows (name, then a smaller grey detail), coloured square OS icons.
- App interface font, sizes, radii and control heights: unknown.

## Motion

No motion guidance found. The mobile terminal uses gestures: swipe from the left edge for the sidebar, swipe between sessions, hold Space and drag for arrow keys (three speeds).

## Components

- **Top tab bar** (desktop, tablet): Vaults, SFTP, then one tab per connection or workspace.
- **Vault view:** short left sidebar (Hosts, Port forwarding, Snippets, History), a find-or-connect field, then Groups and Hosts as a three-column tile grid.
- **Command palette:** Cmd/Ctrl+K over tabs and hosts; the 2024 post also gives Cmd/Ctrl+J to jump between tabs.
- **Terminal side panel** (Cmd/Ctrl+. since 9.37.0): snippets, history, appearance.
- **Workspaces:** Focus mode (one large terminal plus a list of the others) or Split view (all panes, resizable); toggle with Cmd/Ctrl+Shift+M; broadcast typing; saved templates. A grey dot on the tab means unsaved changes.
- **Session status:** the Focus list shows each terminal's directory or command, or its state in words: "Connecting" with a spinner, a password prompt in amber, "Reconnect" in red.
- **Agent status:** iOS 8.2.0 reads OSC 7501 (Program Status Protocol) and shows working, waiting for input, done or failed, with progress when available.
- **Phone:** bottom tab bar; an in-terminal sidebar (iOS 8.3.0) with a position indicator, open sessions with directory and agent status; keyboard add-on row.

## What makes it recognisable

The terminal theme spreads into the surrounding interface, so a session looks like one surface and a host can be known by colour. Around it: browser-style tabs and tiles with coloured OS badges.

## Worth taking

1. **State in words under each session name.** In the session list, make line two the current command, or the thing blocking it (password wanted, connecting, reconnect), coloured only when action is needed. Suits the attention-first direction.
2. **Read OSC 7501.** Take supervised agents' working, waiting, done, failed and progress from it, not from guessing at output. Show it in the fleet and phone session lists.
3. **Focus and Split as two views of one saved set.** In the control room, one toggle swaps them without reconnecting; in Focus the others stay listed with status.
4. **Colour inherited from group to host.** Let a group carry a warning tint that its hosts and their open sessions show. Tint only a tab or header so status colours keep their meaning; add a text label.
5. **Let session chrome follow the terminal background.** Derive in-session side panel and file browser surfaces from the terminal theme's custom properties, so a dark terminal in light mode has no bright frame.

## Avoid

- Card grids for a large fleet: two facts per tile is too thin to compare machines. Use a table.
- A long novelty theme list: much contrast testing, little use.
- Letting a user theme recolour status, so red stops meaning failure.
- Horizontal tabs alone: Termius itself notes long labels need a searchable jump list.

## Licence

Proprietary. The terms (updated 2025-01-30) reserve the service and content, and bar use of trade dress without written consent. Take ideas only; no icons, assets or branding. Third-party themes and fonts carry their authors' licences.

## Not found

App hex values, neutral ramp, accent and status colours; spacing scale; type sizes; row and control heights; radii; motion timings and reduced motion; high contrast mode; accessibility statement; custom theme import; the UI framework.

## Sources

- https://docs.termius.com/changelog
- https://docs.termius.com/changelog/ios
- https://docs.termius.com/changelog/android
- https://docs.termius.com/terminal/workspaces
- https://docs.termius.com/terminal/mobile-terminal
- https://docs.termius.com/organize-and-connect-to-hosts/groups-and-tags
- https://termius.com/blog/termius-x
- https://termius.com/blog/termius-for-ios-new-navigation-and-sftp
- https://termius.com/blog/termius-for-android-a-final-milestone-in-termius-redesign
- https://termius.com/terms-of-use

# LM Studio

Researched 2026-12-23.

## What it is

A closed-source desktop app for running language models locally. The latest listed version is 0.4.32 (19 Dec 2026). Version 0.4.0 (published 28 Jan 2026) rebuilt the interface. A separate agent app, LM Studio Bionic (1.2.7, 19 Dec 2026), now sits beside it. No public design system or design site turned up.

## Theming

- Named themes, not user-made ones. 0.3.0 added Dark, Light and Sepia beside the original dark theme, plus a follow-the-system option (called "Auto" in current strings). 0.3.17 added Solarized Dark.
- Switch in Settings or with a chord: Cmd/Ctrl+K, then T, which opens a theme selector from anywhere.
- Chat has its own font size setting: Small, Default, Large.
- Density of features is a separate axis from theme. "User" mode shows chat and configures everything; "Developer" mode reveals load and inference parameters. 0.4.0 merged an earlier three-way switch into this.
- No high-contrast theme, custom theme file or theme import is documented.

## Tokens

The app's token files are not public. The only values read come from the **marketing website, not the app**.

| Token (website) | Light | Dark |
|---|---|---|
| `--bio-background-1` | rgb(255 255 255) | rgb(10 10 10) |

The site's markup also uses `bio-foreground-1`, `bio-primary`, `bio-primary-foreground`, `bio-secondary-contrast` and `bio-secondary-muted`; their values were not extracted. The site switches with `light-dark()` and `color-scheme`.

## Type, shape and density

From product images, so qualitative only:

- The app (0.4.0 screenshot, light, macOS) uses a plain sans for text and monospace for the model identifier above each reply.
- White ground, pale grey fills for the user message and composer, hairline pane dividers, generously rounded corners.
- The Bionic "My Models" marketing render shows tall, airy rows with rounded outline chips for size, format and capabilities, and a soft rounded hover fill.

Website only: a small button uses 13 px text.

## Motion

The app publishes no motion rules. The website's menu icon and drawer use `cubic-bezier(0.77,0,0.175,1)`, 150 ms for the icon, applied only under `motion-safe`. Bionic 1.2.4 added entrance animations for new messages. Reduced-motion behaviour in the app is unknown.

## Components

No component library or count is published. Seen in release notes and images:

- Icon rail for primary navigation; since 0.4.0 it can sit at top or left.
- Split view: two chats side by side, by button or by dragging a tab into a half.
- One tab per pane; in narrow windows the right sidebar becomes a temporary overlay.
- Model picker (Cmd/Ctrl+L), resizable and remembering its size.
- Model table whose columns are shown or hidden by right-clicking the header.
- Full-page Model Search with filters in the left sidebar (0.4.29, replacing a modal).
- LM Link page: networks in a sidebar, devices in the main area, then the chosen device's details and models (0.4.29).
- Composer that holds the model picker; context-fullness indicator; downloads panel that pops out to its own window; tool-call confirmation.

## What makes it recognisable

The model is always named and switchable where you type, and the same app unfolds from a plain chat into a parameter console by turning on one mode.

## Worth taking

1. **Target in the composer.** Put the machine, agent and model picker inside the box where a command or prompt is typed, and print the target in mono above each result. In a fleet app this makes "which computer am I talking to" hard to miss.
2. **One picker chord.** Bind one shortcut to a resizable "jump to machine or session" picker that remembers its size and toggles closed on the second press.
3. **Disclosure as a setting, apart from theme.** A single Advanced switch that adds columns, side panels and parameters lets the quiet table and the control room be one build.
4. **Panes by dragging a tab.** For SSH/VNC/RDP, drag a session tab onto a half to split; an "x" per pane closes it. Start with two panes.
5. **Master, list, detail for devices.** Groups or networks in the sidebar, machines in the middle, the selected one's details and workloads beside or below.
6. **Say where a thing lives in its chip.** A small remote-device icon inside the size chip marks a model held elsewhere. Do the same with a host glyph on any value or app that is not local.
7. **Right-click the table header for columns**, keeping rows uncluttered by default.

## Avoid

- One tab per pane with silent replacement: choosing another chat replaces what the pane holds. A live remote session must not be swapped out that easily.
- Large radii, roomy rows and chips on every attribute. At fleet scale they cost rows and add noise.
- Entrance animation on streaming logs or status rows.

## Licence

The app terms (dated 23 Aug 2026) forbid copying beyond what they permit, modifying, derivative works and reverse engineering. Copy ideas, not code or assets. The `localization` strings repository is Apache-2.0; `lms`, `lmstudio-js`, `lmstudio-python` and `configs` are MIT, and none of those is the app interface. The `docs` repository declares no licence.

## Not found

- App colour values for any theme, including the accent and status colours.
- Typeface names, size scale, radii, spacing step, control and row heights.
- App framework, component base and styling method (no primary source read).
- Durations, easing and reduced-motion handling in the app.
- Component count, high-contrast support, user themes.
- A phone layout for this desktop app; none was researched.

## Sources

- https://lmstudio.ai/changelog
- https://lmstudio.ai/changelog/lmstudio
- https://lmstudio.ai/blog/0.4.0
- https://lmstudio.ai/assets/marketing/blog/0.4.0/app-screen.png
- https://lmstudio.ai/blog/lmstudio-v0.3.0
- https://lmstudio.ai/blog/lmstudio-v0.3.17
- https://lmstudio.ai/blog/introducing-lm-studio-bionic
- https://lmstudio.ai/assets/marketing/bionic/local-models-square-light-option-b.png
- https://lmstudio.ai/app-terms
- https://lmstudio.ai/ (page HTML and CSS)
- https://github.com/lmstudio-ai/docs/blob/main/0_app/6_user-interface/themes.md
- https://github.com/lmstudio-ai/docs/blob/main/0_app/6_user-interface/modes.md
- https://github.com/lmstudio-ai/localization (en/settings.json, en/config.json, LICENSE)

# OpenAI Codex app (desktop)

Researched 2026-12-23. Numbers in brackets point to Sources.

## What it is
A closed-source desktop app for supervising coding agents: threads grouped by project, diff review, worktrees and scheduled automations [1]. Since 9 July 2026 (26.707) it has been part of the ChatGPT desktop app on macOS and Windows [2]. The newest Codex app entry found is 26.1209, 10 December 2026 [2]. It looks plain: white or near-black surfaces, one blue accent, chrome kept quiet (colour values are community records).

## Theming
- Settings > Appearance: pick a base theme, then accent, background and foreground colours and UI and code fonts; themes can be shared. Added in 26.312, 12 March 2026 [2][3].
- The share format is a `codex-theme-v1:` string of JSON: `codeThemeId`, `variant` (light or dark), and `theme` with `accent`, `surface`, `ink`, `contrast` (integer 0 to 100), `opaqueWindows`, `fonts.ui`, `fonts.code`, and `semanticColors` (`diffAdded`, `diffRemoved`, `skill`) [4][5]. Third-party description, not an OpenAI spec.
- So a whole theme is a few inputs; the app derives the rest. Its formula is not published. A third-party reimplementation mixes panels and under-surfaces by an alpha that rises with contrast, from anchors of 45 light and 60 dark [6].
- High-contrast mode: not found.

## Tokens
App defaults are community records and disagree. Treat as indicative.

| Token | Light | Dark | From |
|---|---|---|---|
| surface | `#ffffff` | `#181818` | [7][8] |
| ink | `#1a1c1f` | `#ffffff` | [7][8] |
| accent | `#339cff` [8] or `#3a83f7` [7] | `#339cff` [6] or `#3a83f7` [7] | conflict |
| contrast | 45 | 60 | [6] |
| diffAdded | `#00a240` | `#00a240` | [5][7][8] |
| diffRemoved | `#ba2623` | unsettled | [8] |
| skill | `#924ff7` | `#b06dff` | [8][5] |

OpenAI's public Apps SDK UI kit (0.2.2) is for apps inside ChatGPT, **not** the Codex app's code [9]:

| Token | Light | Dark |
|---|---|---|
| `--color-surface` | `#ffffff` | `#212121` |
| `--color-surface-secondary` | `#f9f9f9` | `#181818` |
| `--color-text` | `#0d0d0d` | `#ffffff` |
| `--color-text-secondary` | `#5d5d5d` | `#afafaf` |
| `--color-border-subtle` | ink at 5% | white at 6% |
| `--color-border` | ink at 10% | white at 12% |
| `--color-border-strong` | ink at 15% | white at 20% |

## Type, shape and density
- App: fonts are user-set; null means system default [4]. Zoom is per window (26.324) and Cmd +/−/0 changes font size [2][10]. App sizes, radii and control heights are unknown.
- UI kit only: system font stacks; text 12, 14, 16 px; weights 500 and 600; spacing step 4 px; radii 2, 4, 6, 8, 10, 12, 16, 20, 24 px and full; control heights 26, 28, 32, 36 px [9].

## Motion
App values unknown. UI kit: basic 150 ms `ease`; enter `cubic-bezier(0.19, 1, 0.22, 1)`; exit `cubic-bezier(0.8, 0, 0.4, 1)`; move `cubic-bezier(0.65, 0, 0.35, 1)` [9]. Changelog entries mention reduced motion for the CLI and voice UI, none specifically for desktop screens [2].

## Components
- App surfaces: project sidebar with collapsible sections, chat and composer (also a pop-out window), review pane, bottom panel and right panel for terminals, file tree, in-app browser, artifact viewer, task sidebar (plans, sources, artifacts, summaries), command menu, Activity view [1][2][10].
- Layout cycles between full, split and hidden tabs with one shortcut [10].
- The UI kit has 29 component folders, including SegmentedControl, Indicator, EmptyMessage and ShimmerText; React, Radix and Tailwind 4 [9].
- Phone: Codex runs inside ChatGPT mobile. iPad split view keeps the task list beside the open task in landscape (23 September 2026) [2].

## What makes it recognisable
A near-monochrome shell where colour means links, selection, diffs and skills; and the thread plus review pane pairing, where you read an agent's work and comment on the diff in place [1][4].

## Worth taking
1. **Small theme input set.** Define each theme as surface, ink, accent, contrast and status colours; derive panels, borders and secondary text with `color-mix()`. It would replace hand-kept light and dark ramps and give a contrast control cheaply.
2. **Borders as ink alpha** (5/10/15% light, 6/12/20% dark) so dense ruled tables and panes work on any surface [9].
3. **One layout-cycle shortcut** (full, split, hidden) for the multi-pane direction, plus a choice of where terminals open (bottom or right) [2][10].
4. **A per-session side summary** of plan, sources and outputs, so supervising an agent does not mean reading its transcript [2].
5. **A review queue for scheduled work** [1]: a ready model for the "needs attention" page.
6. **Keep old content on failure.** A failed review refresh leaves the previous diff visible, and remote chats stay visible while reconnecting [2]. Do the same for fleet rows, marked as stale.

## Avoid
- Free colour choice without contrast checks. One project copying the default had to shift status colours' lightness to pass AA [7].
- Translucent chrome as a base look; OpenAI had to fix rendering where backdrops are unsupported, including Windows 10 [2].
- Using the Apps SDK UI kit's look or numbers as if they were the Codex app's.

## Licence
The desktop app is proprietary: do not lift code, assets or CSS from it. The `openai/codex` repository (CLI) is Apache-2.0 [11]; `openai/apps-sdk-ui` is MIT [9]. Both allow reuse with their notices kept. Neither licence grants use of OpenAI's names or logos as branding.

## Not found
- Any official token file, type scale, radius, density, row height or motion values for the app.
- The official contrast derivation and default theme values.
- High-contrast mode; desktop reduced-motion behaviour.
- App component count and framework evidence from a primary source.

## Sources
1. https://openai.com/index/introducing-the-codex-app/
2. https://learn.chatgpt.com/docs/changelog
3. https://learn.chatgpt.com/docs/reference/settings.md
4. https://codex.danielvaughan.com/2026/03/30/codex-app-theming-customisation/
5. http://dexthemes.com/reference/codex-theme-format
6. https://github.com/Emanuele-web04/synara/blob/main/apps/web/src/theme/theme.logic.ts
7. https://github.com/devswha/herdr-web-ui/pull/1267
8. https://github.com/Kronosnxs/codex-theme-builder
9. https://github.com/openai/apps-sdk-ui (`src/styles/`, `package.json`)
10. https://learn.chatgpt.com/docs/reference/commands.md
11. https://github.com/openai/codex

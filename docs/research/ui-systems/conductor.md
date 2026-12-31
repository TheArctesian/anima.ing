# Conductor

## What it is
A closed-source Mac app (with an iOS companion) that runs coding agents in parallel workspaces. Latest release 0.107.1, 21 December 2026 ([changelog](https://www.conductor.build/changelog.md)). It is a warm, near-monochrome three-pane window (workspaces, chat or diff, files over terminal) with colour for state.

Stack: the desktop app moved from Tauri to Electron in 0.95.0 ([notes](https://www.conductor.build/changelog/0.95.0-agents-that-manage-your-local-workspaces)). The public [web app stylesheet](https://app.conductor.build/assets/index-B8DOr32y.css) is Tailwind 4.3.0 with shadcn-style variable names, and its [script](https://app.conductor.build/assets/index-fjP2bKfj.js) has Base UI markers. A [release screenshot](https://conductor-marketing.t3.tigrisfiles.io/uploads/1778205509342-image.png) of Conductor's own code shows React, lucide-react and a shared `ui` folder (popover, tooltip, button).

## Theming
- Light, dark and system ([0.0.17](https://www.conductor.build/changelog/0.0.17-github-integration.md)).
- Code highlighting themes are a separate choice: nine, including Dracula, Nord and Solarized. The same release added colour-blind-safe options ([0.52.0](https://www.conductor.build/changelog/0.52.0-sounds-colors)).
- Low-contrast dark mode and app-wide zoom ([0.83.0](https://www.conductor.build/changelog/0.83.0-auto-port-forwarding)).
- App themes: experimental in [0.96.0](https://www.conductor.build/changelog/0.96.0-know-what-you-re-spending); five presets, copy-and-paste sharing and "ask an agent to change it" in [0.97.0](https://www.conductor.build/changelog/0.97.0-first-class-artifacts); general in [0.98.0](https://www.conductor.build/changelog/0.98.0-see-where-your-usage-goes); several named custom themes in [0.102.0](https://www.conductor.build/changelog/0.102.0-muse-code-in-conductor).
- A [custom theme screenshot](https://www.conductor.build/changelog/custom-theme-0.97.0.png) shows a theme reaching chrome, terminal and even the chat typeface.
- PR status colours follow custom themes ([0.103.0](https://www.conductor.build/changelog/0.103.0-antigravity-in-conductor)).
- The theme format is not published; the [settings schema](https://www.conductor.build/schemas/settings.schema.json) has no theme key.

## Tokens
These are from the **web app** (app.conductor.build), read 23 December 2026. The desktop app may differ ([source](https://app.conductor.build/assets/index-B8DOr32y.css)).

| Token | Light | Dark |
|---|---|---|
| --background | #fff | #141110 |
| --foreground | #2c2826 | #eae8e6 |
| --card, --popover | #fff | #211e1c |
| --muted, --secondary | #fafaf9 | #211e1c |
| --muted-foreground, --ring | #756f6c | #a5a09c |
| --accent (hover fill) | #fafaf9 | #2c2826 |
| --primary | #413030 | #f3f2f1 |
| --primary-foreground | #f3f2f1 | #2c2826 |
| --border, --input | #eae8e6 | #ffffff1a |
| --destructive | #c52020 | #e25050 |

Status colours are triples (`--success`, `--success-foreground`, `--success-border`), likewise `warning`, `info` and `highlight`. In light they are a very pale fill, dark text and a mid border; in dark, a deep fill and light text. Examples (light / dark foreground): success `oklch(50.8% .118 165.612)` / `oklch(84.5% .143 164.978)`; warning `oklch(55.5% .163 48.998)` / `oklch(87.9% .169 91.605)`. There is a separate `--sidebar-*` set.

## Type, shape and density
- Web app: Geist and Geist Mono; Tailwind's default steps (.75, .875, 1rem upward); weights 400, 500, 600; `--radius: .625rem`, medium = 0.8 of it.
- Desktop: users can set the mono and terminal font ([0.27.0](https://www.conductor.build/changelog/0.27.0-notes-tab-gpt-5-2-codex-more-fonts), [0.9.0](https://www.conductor.build/changelog/0.9.0-run-script-hooks-and-custom-fonts)). The chat type scale was reworked in [0.33.0](https://www.conductor.build/changelog/0.33.0-tasks-typography).
- Screenshots show hairline dividers between panes, single-line sidebar rows and two-line rows on the [phone](https://www.conductor.build/changelog/conductor-mobile-0.90.0.png).

## Motion
- Web app defaults: 150ms, `cubic-bezier(.4, 0, .2, 1)`.
- Menus, dialogs and panels share one quick motion; tooltips appear instantly when moving between buttons; Reduce Motion removes movement and resizing ([0.100.0](https://www.conductor.build/changelog/0.100.0-artifact-publishing-and-commenting)).
- Chats fade in rather than flash a skeleton ([0.101.0](https://www.conductor.build/changelog/0.101.0-multi-repo-workspaces)).
- Status animations have been cut back repeatedly for CPU cost ([0.35.3](https://www.conductor.build/changelog/0.35.3-reliability-and-performance), [0.89.0](https://www.conductor.build/changelog/0.89.0-sign-in-with-chatgpt)).

## Components
No public design system or component list. Seen in notes and screenshots: sidebar with status marks and diff counts, hover card, command palette, tabs, composer, diff viewer, terminal, git/PR header bar, checks list, popovers, segmented range control, stat tiles, dot-matrix charts.

## What makes it recognisable
1. **Dot matrix.** Status marks, bar charts and share meters are built from small square dots, with empty cells drawn faintly ([usage page](https://www.conductor.build/changelog/usage-0.98.0.png), [phone list](https://www.conductor.build/changelog/conductor-mobile-0.90.0.png)).
2. **Warm, quiet chrome** where a tinted header states the next step, such as a blue "Ready to merge" bar with its button ([screenshot](https://conductor-marketing.t3.tigrisfiles.io/uploads/1778205509342-image.png)).

## Worth taking
1. **Verdict bar on the open item.** A full-width tinted strip at the top of the inspector: one sentence of state plus the one action. In a fleet app: "Updates ready, restart needed [Restart]" on a computer, "Waiting for approval [Review]" on an agent.
2. **Hover card with next action** ([0.44.0](https://www.conductor.build/changelog/0.44.0-new-sidebar-rebuilt-composer-codex-checkpoints)): state, age, summary and one button without leaving the current pane. Add it to rows; on phones use a long-press sheet.
3. **Status as fill / text / border triples**, defined per mode. Give each status three custom properties per mode, not one hue.
4. **Distinct marks for distinct waits.** Conductor fixed plan, question and permission sharing one blinking icon ([0.101.1](https://www.conductor.build/changelog/0.101.0-multi-repo-workspaces)). Give "needs approval", "asked a question" and "offline" different shapes, not only colours.
5. **Dot-matrix meters** for CPU, disk and usage in table cells: fixed width, readable without axes, on-brand with 2px corners.
6. **Motion rule:** one enter/exit timing for every overlay, instant tooltips on hand-over, and status animation that costs little when a hundred rows are live.

## Avoid
- A theme editor early: it brought a run of fixes (wrong theme on the loading screen, mismatched diff backgrounds, unreadable light-mode warnings) ([0.98.0](https://www.conductor.build/changelog/0.98.0-see-where-your-usage-goes), [0.84.0](https://www.conductor.build/changelog/0.84.0-edit-files-directly-in-diffs), [0.107.0](https://www.conductor.build/changelog/0.107.0-introducing-conductors)).
- Pale grey names on white for archived rows; the usage table is faint.
- Copying the warm browns or 10px radius, which fight cool grey and 2/4px corners.

## Licence
Proprietary. The [terms](https://www.conductor.build/terms) bar copying, modifying, derivative works and reverse engineering. Take ideas only; copy no code, stylesheet, icons or brand marks. Open-source parts keep their own licences.

## Not found
Desktop token file and theme format; desktop control, row and sidebar sizes; spacing and shadow scale; the accessible and low-contrast hex values; desktop UI typeface (not confirmed to be Geist); any design post or public source. Third-party imitation themes were not used.

## Sources
Linked inline. Index pages: [site](https://www.conductor.build), [changelog](https://www.conductor.build/changelog.md), [docs text](https://www.conductor.build/llms-full.txt), [web app](https://app.conductor.build/).

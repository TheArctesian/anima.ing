# Home Assistant: theming and design system

## What it is
Open-source home automation with a web interface. Values are from frontend tag 20261125.7 (18 December 2026). The look is Material-descended: white or near-black cards with 12 px corners, pill buttons, a left sidebar, coloured state icons. Built with Lit, a Web Awesome fork, Material Design Icons and ECharts [S1].

## Theming
- CSS custom properties in layers: core ramps (steps 05 to 95), then semantic tokens, plus many older variables such as `--primary-color` and `--card-background-color` [S2][S3]. Components use semantic tokens [S9].
- Dark mode is a second set of overrides applied as inline properties on the root element. It follows the system unless the user chooses [S4].
- A theme is a YAML list of variable overrides, optionally with `modes: light/dark`. Each user picks one in their profile and it syncs across devices [S7].
- Default-theme users can also set a primary and accent colour. The code derives a whole primary ramp, picks white or dark text by contrast, and tints the dark header 8% [S5].
- Themes can target one element [S5].
- Safe mode and recovery mode force their own primary and accent, so the whole app visibly changes colour [S4].

## Tokens
Sources [S2][S3].

| Token | Light | Dark |
|---|---|---|
| `--primary-background-color` | #fafafa | #111111 |
| `--card-background-color` | #ffffff | #1c1c1c |
| `--secondary-background-color` | #e5e5e5 | #282828 |
| `--primary-text-color` | #141414 | #e1e1e1 |
| `--secondary-text-color` | #5e5e5e | #9b9b9b |
| `--divider-color` | rgba(0,0,0,.12) | rgba(225,225,225,.12) |
| `--primary-color` | #009ac7 | same |
| `--accent-color` | #ff9800 | same |
| `--ha-color-surface-default` / `low` | #ffffff / #f3f3f3 | #202020 / #141414 |
| `--ha-color-text-link` | #009ac7 | #37c8fd |
| `--error` / `--warning` / `--success` / `--info-color` | #db4437 / #ffa600 / #43a047 / #039be5 | same |

Neutrals are pure grey (#141414 to #f3f3f3). Semantic colour names follow role, tone and loudness: fill, border or "on"; primary, neutral, danger, warning or success; quiet, normal or loud; with resting, hover and active for fills [S3]. State colours are separate, keyed by device type and state [S2].

## Type, shape and density
- Roboto, Noto; code is generic `monospace`. Root 14 px. Sizes 10, 12, 14, 16, 20, 24, 28, 32, 40, all multiplied by `--ha-font-size-scale`. Weights 300, 400, 500, 700. Line heights 1.2, 1.6, 2 [S6].
- Radius 4, 8, 12, 16 and up to 36, plus pill. Cards: 12 px, 1 px divider border, no shadow. Dialogs: 24 px. Buttons: pill [S8][S11].
- Spacing in 4 px steps (`--ha-space-1` to `-20`). Content widths 720 and 1280 px [S8].
- Buttons 24, 32, 40 (default), 48 px; icon buttons 48 px [S10]. Table rows 52 px, header row 56 px, cell padding 16 px (8 px narrow) [S12]. Tiles at least 56 px; app header 56 px [S11].
- Phone: main layout turns narrow at 870 px. Sidebar is 56 px collapsed, 256 px expanded. Standard dialogs fill the screen below 450 px width or 500 px height [S11].

## Motion
`--ha-animation-duration-instant/fast/normal/slow` are 75, 150, 250, 350 ms. Under reduced motion all become 1 ms [S8]. Dialogs take 200 ms (0 under reduced motion) [S11]. Easing has no token; the Web Awesome mapping uses `ease` [S8]. View transitions are reserved for meaningful continuity [S13].

## Components
380 `ha-*.ts` files under `src/components` (files, not public components). Notable: `ha-data-table` (virtualised, with narrow layout), `ha-tile-*`, `ha-card`, `ha-alert`, `ha-control-*` (large slider, switch and select), `ha-adaptive-dialog`, `ha-split-panel` [S1][S14]. A gallery uses fake state [S15]. On `dev`, component records sit beside the source with numbered requirements and markers for undecided items and code/design drift [S16]. The old design site redirects to contributors.home-assistant.io/design [S17].

## What makes it recognisable
Tiles with round state icons whose colour carries meaning, a bright blue primary, flat grey surfaces and user-made themes.

## Worth taking
1. **Loudness matrix.** Name status colours as fill/border/on x tone x quiet/normal/loud. In the app: a failing machine gets a quiet fill in the table and a loud one only in the attention view.
2. **Publish a contrast table per token pair.** Theirs admits light-mode failures: white on primary 3.26:1, white on warning 2.21:1, focus ring 2.88:1 [S10]. In the app: check these pairs.
3. **Mode-wide colour change for abnormal states.** Tint the header on a degraded path.
4. **Duration tokens zeroed in one media query.** Only loops need their own rule.
5. **One font-scale multiplier.** Dense and phone settings can share one type scale.
6. **Component records beside code**, with `[open]` and `[drift]` markers.

## Avoid
- Two parallel token systems: semantic dark surface #202020 against the older card #1c1c1c.
- 52 px rows, 48 px icon buttons, pills and 12 to 24 px corners: too loose for dense panes.
- An open-ended override surface: any variable a theme sets becomes something you may break.

## Licence
Apache-2.0 [S18]. Copy or adapt code if you keep the licence and notices and mark changed files. No trademark rights: do not reuse name or logo.

## Not found
Contrast or high-contrast theme; a documented table density option; easing tokens; phone-native app styling. Tier rules are read from source. Nothing run.

## Sources
BASE is https://github.com/home-assistant/frontend/blob/20261125.7
- S1 BASE/package.json
- S2 BASE/src/resources/theme/color/color.globals.ts
- S3 BASE/src/resources/theme/color
- S4 BASE/src/state/themes-mixin.ts
- S5 BASE/src/common/dom/apply_themes_on_element.ts
- S6 BASE/src/resources/theme/typography.globals.ts
- S7 https://www.home-assistant.io/integrations/frontend/
- S8 BASE/src/resources/theme
- S9 https://contributors.home-assistant.io/design/foundations/color/
- S10 https://contributors.home-assistant.io/design/foundations/accessibility/
- S11 BASE/src/components (ha-card, ha-button, ha-dialog, ha-sidebar, tile); BASE/src/layouts/home-assistant-main.ts
- S12 BASE/src/components/data-table/ha-data-table.ts
- S13 https://contributors.home-assistant.io/design/foundations/motion/
- S14 https://contributors.home-assistant.io/blog/2026/07/31/frontend-component-updates-2026.8/
- S15 BASE/gallery/src/pages/concepts/home.markdown
- S16 https://github.com/home-assistant/frontend/blob/dev/src/components/component-record.template.md
- S17 https://design.home-assistant.io/
- S18 BASE/LICENSE.md

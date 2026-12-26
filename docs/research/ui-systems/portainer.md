# Portainer

## What it is

A web interface for managing Docker and Kubernetes environments. Checked: release 2.45.6 (2026-12-17) [R], source branch `release/2.45`.

It looks like a conventional admin console with rounded tables and pill badges.

The stack is mid-migration: AngularJS 1.8.2 and React 17, Bootstrap 3.4, Tailwind 3.3.3, Radix, Reach UI, TanStack Table, lucide icons and Storybook 10 [P].

## Theming

- Four choices: light, dark, high contrast, system. Set from the user menu or account settings, per user [D].
- A `theme` attribute on `<html>` selects the set. "System" follows `prefers-color-scheme` live: it sets `dark` or removes the attribute [A]. It never selects high contrast.
- Three layers:
  - A JSON palette, turned at runtime into `--ui-*` variables [C] [CT].
  - Semantic variables such as `--bg-card-color` in `theme.css`, redefined per theme [T].
  - Tailwind variants `th-dark:` and `th-highcontrast:` written on each component [TW].
- `theme.css` declares 249 variables in `:root` (including raw colours), 159 in dark and 151 in high contrast (my count) [T].
- No user-defined colour themes found in the docs [D].

## Tokens

| Role (source) | Light | Dark | High contrast |
|---|---|---|---|
| `--bg-body-color` [T] | #fdfdfd | #121212 | #000000 |
| `--bg-card-color` | #ffffff | #212121 | #000000 |
| `--bg-sidebar-color` | #2e2f33 | #2e2f33 (inherited) | #000000 |
| `--text-body-color` | #333333 | #ffffff | #ffffff |
| `--text-muted-color` | #777777 | #aaaaaa | #ffffff |
| `--text-link-color` | #337ab7 | #3ea6ff | #3ea6ff |
| `--border-color` | #d2d1d1 | #383838 | rgba(255,255,255,.8) |
| Primary button, fill / text [B] | #2e2f33 / #f7f6f3 | #f7f6f3 / #2e2f33 | as dark |
| Success badge, fill / text [BD] | #ecfdf3 / #027a48 | #05603a / #d1fadf | as dark |

Status dots use step 7 of each scale: success #12b76a, warning #f79009, danger #f04438, info #0ba5ec [SD] [C]. The accent is a sky blue scale; primary actions are graphite, not blue.

## Type, shape and density

- Inter variable font, root size 16px [CSS]. An added `2xs` step is 10px on 14px [TW]. Tables use 16px titles, 14px search and 12px footers [DT]. Badges are 10px or 12px [BD].
- Radius is inconsistent: buttons 8px [B], search box 5px, table container 12px [DT], cards `rounded-xl` or `rounded-lg` [CD].
- Cards and filter bars have 1px borders. The light box shadow is `0 3px 10px -2px rgba(161,170,166,.5)`; dark and high contrast set it to none [T].
- Table rows are 50px, toolbar padding 20px [DT].
- Sidebar is 300px open and 72px collapsed. At 560px and below, content keeps the 72px inset when the sidebar opens [SB].

## Motion

Sparse and untokenised: sidebar `all 0.4s ease` [SB], checkbox 0.2s and 0.3s [DT], filter colour 150ms [FB]. A code search found no `prefers-reduced-motion` or `motion-reduce` in front-end files.

## Components

React components sit in about 47 top-level folders [CO]: datatables (expandable and nested rows, column visibility, per-table settings), buttons, form controls, modals, Badge, StatusDot, Card, Tabs, StatusSummaryBar, Stepper, CodeEditor with diff viewer, Terminal, DashboardItem and StickyFooter. Many have stories.

## What makes it recognisable

- The always-dark graphite sidebar, collapsible to icons with tooltips.
- Rounded table cards with search, actions and column settings in the header.

## Worth taking

1. **Status summary bar that filters** [SS] [FB]. One row reads "Total" then each non-zero state with its count; each segment is a radio button that filters the list, and pressing it again clears it. In the fleet app, put this above the computer and agent lists. It suits a quiet table or a single-focus page.
2. **System theme as a live listener** [A]. Remove the old listener, then follow the media query. Check open session views follow without a reload.
3. **High contrast as a third set of the same semantic names** [T] [B]. Surfaces go pure black, borders white, shadows off, muted text becomes full white. In the app, add one override block and remove any meaning carried only by surface shade.
4. **One badge component with a closed list of types** (success, warn, danger, info, muted, accent), each with a stronger "secondary" step and fixed light/dark pairs [BD]. In the app, define agent and machine states once as pairs of custom properties.

## Avoid

- **Untyped variable references.** The dark theme reads `--ui-grey-warm-11`, but generated names are spelled `gray`; `--blue-color` points to `--blue-13`, which `theme.css` does not define [T] [CT]. Add a check that every `var()` resolves.
- **Numbered greys beside semantic names** (`--grey-1` to `--grey-63`, with gaps) and per-component theme variants. A colour change has to be made in several places [T] [BD].
- **Status shown as a glowing dot alone.** The dot is hidden from screen readers [SD], so every use needs a text label.

## Licence

zlib [L]: use, change and redistribute, commercially too. Do not misrepresent the origin, mark altered source as altered, and keep the notice in source distributions. Credit in product documentation is appreciated, not required. Business Edition terms and font or icon licences were not checked.

## Not found

- A public design site, design principles or a written token specification.
- Rendered screens: nothing was checked visually.
- Computed button heights (they depend on Bootstrap size classes) and a spacing scale of its own.
- Contrast test results for the high contrast theme.

## Sources

Paths are under `https://github.com/portainer/portainer/blob/release/2.45/`.

- [R] https://github.com/portainer/portainer/releases/tag/2.45.6
- [D] https://docs.portainer.io/user/account-settings
- [P] `package.json`
- [T] `app/assets/css/theme.css`
- [C] `app/assets/css/colors.json`
- [CT] `app/assets/css/colors.ts`
- [TW] `tailwind.config.js`
- [A] `app/react/portainer/services/applyTheme.ts`
- [B] `app/assets/css/button.css`
- [CSS] `app/assets/css/app.css`
- [DT] `app/react/components/datatables/datatable.css`
- [BD] `app/react/components/Badge/Badge.tsx`
- [SD] `app/react/components/primitives/StatusDot.tsx`
- [CD] `app/react/components/primitives/Card.tsx`
- [SB] `app/react/sidebar/Sidebar.module.css`
- [SS] `app/react/components/StatusSummaryBar/StatusSummaryBar.tsx`
- [FB] `app/react/components/StatusSummaryBar/FilterBarButton.tsx`
- [CO] https://github.com/portainer/portainer/tree/release/2.45/app/react/components
- [L] `LICENSE`

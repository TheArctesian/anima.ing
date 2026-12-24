# Unraid: themes, components and design system

## What it is

Unraid is a server OS (storage, Docker, VMs) run from a browser. Newest release notes seen: [7.4.2-rc.1, 2026-12-17](https://docs.unraid.net/unraid-os/release-notes/7.4.2/); [7.4.0 is dated 2026-11-10](https://docs.unraid.net/unraid-os/release-notes/7.4.0/). The interface is mid-migration: a PHP and CSS [webGUI](https://github.com/unraid/webgui) plus Vue parts and a library, `@unraid/ui`, in the [API repo](https://github.com/unraid/api) (v4.37.16, 2026-12-17). The stack there is Vue 3.5, Tailwind 4.1, Reka UI, class-variance-authority and Nuxt UI 4 ([web](https://github.com/unraid/api/blob/main/web/package.json), [ui](https://github.com/unraid/api/blob/main/unraid-ui/package.json)). [7.2.0](https://docs.unraid.net/unraid-os/release-notes/7.2.0/) made the webGUI responsive.

## Theming

- Four themes, one CSS file each: white, black, gray, azure ([folder](https://github.com/unraid/webgui/tree/master/emhttp/plugins/dynamix/styles/themes)).
- A theme also picks the layout: white and black use top navigation, gray and azure a sidebar. White and azure are light, black and gray dark ([ThemeHelper](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/include/ThemeHelper.php)).
- Layers: [palette](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/styles/default-color-palette.css), then base styles that read semantic variables, then the theme file that sets them.
- Users can override header text, secondary text and background colours, add a banner, and choose boxed or full width and three font sizes ([Display Settings](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/DisplaySettings.page)).
- The Vue side adds a `.dark` class for black and gray ([store](https://github.com/unraid/api/blob/main/web/src/store/theme.ts)). No stylesheet search hit for following the OS light or dark setting.
- 7.2.0 [removed the old third-party theme plugins](https://docs.unraid.net/unraid-os/release-notes/7.2.0/) as incompatible.

## Tokens

WebGUI, white and black themes ([white](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/styles/themes/white.css), [black](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/styles/themes/black.css)):

| Token | Light (white) | Dark (black) |
|---|---|---|
| `--background-color` | #f2f2f2 | #1d1b1b |
| `--text-color` | #1d1b1b | #f2f2f2 |
| `--mild-background-color` | #f7f9f9 | #262626 |
| `--border-color` | #d3d3d3 | #404040 |
| `--table-border-color` | #d3d3d3 | #303030 |
| `--table-background-color` | #e8e8e8 | #212121 |
| `--header-background-color` (default) | #1d1b1b | #f2f2f2 |
| `--brand-orange` / `--brand-red` | #ff8c2f / #e22828 | same |
| `--link-text-color` | #486dba | #486dba |

Status colours in the palette include `--green-200` #33cc33, `--yellow-500` #ffd324, `--red-600` #f0000c and `--blue-700` #0099ff.

The Vue side has a second system: HSL tokens (`--background`, `--card`, `--border`, `--ring`) and a True Gray `--ui-color-neutral-50..950` ramp, #fafafa to #0a0a0a ([css-variables](https://github.com/unraid/api/blob/main/@tailwind-shared/css-variables.css)). Its values disagree with [default.ts](https://github.com/unraid/api/blob/main/web/src/themes/default.ts) (dark `--card` 3.9% versus 14.9% lightness). Orange also drifts: `--primary: 24 100% 50%` works out to #ff6600, though its comment says #ff8c2f.

## Type, shape and density

- Clear Sans, plus a bundled Bitstream face ([fonts](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/styles/default-fonts.css)).
- Root size is 62.5% (1rem = 10px by default); Small is 56.25%, Large 68.75%. Body is 1.3rem ([base](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/styles/default-base.css)).
- Tables: header cells 2.8rem high, body cells 2.6rem, no wrapping. Header labels are 1.1rem uppercase with 1px tracking; even rows are tinted.
- Buttons are bold uppercase 1.1rem, 1.8px tracking, 86px minimum width. White and black draw an orange-to-red gradient outline.
- `.TableContainer` tables keep a 1000px minimum width and scroll sideways.
- Vue radius is 0.5rem (5px at this root size). Buttons are 40 or 44px by Tailwind class, on a 0.4rem spacing unit ([theme](https://github.com/unraid/api/blob/main/@tailwind-shared/unraid-theme.css)).

## Motion

Sheets slide in over 300ms ease-out and out over 200ms ease-in, animating transform only ([sheet variants](https://github.com/unraid/api/blob/main/unraid-ui/src/components/common/sheet/sheet.variants.ts)). Legacy styles use an overshoot curve, `cubic-bezier(0.175, 0.885, 0.32, 1.15)`. A code search found `prefers-reduced-motion` only in the Vue notifications list, and nowhere in the webGUI.

## Components

`@unraid/ui` has about 28 families ([source](https://github.com/unraid/api/tree/main/unraid-ui/src/components)): accordion, badge, button, dialog, dropdown, loaders, popover, responsive modal, scroll area, sheet, stepper, tabs, toast, tooltip, combobox, input, switch, number field, select, brand pieces and three layout helpers. Also schema-driven [form renderers](https://github.com/unraid/api/tree/main/unraid-ui/src/forms). `ResponsiveModal` is a bottom sheet below 640px and a dialog above. `SettingsGrid` is a right-aligned 35% label column that stacks on narrow screens. The webGUI itself still uses plain tables and inputs.

## What makes it recognisable

The orange-to-red gradient on buttons and logo, spaced uppercase labels, and a strong header band (inverted against the page in white and black) with an optional user banner.

## Worth taking

1. **Responsive modal.** Make one dialog component that becomes a bottom sheet below 640px; use it for session launch, confirmations and agent approvals on phone.
2. **Density as one setting.** Unraid scales the whole UI from the root font size. Offer Small, Normal and Large for the fleet table, with a separate terminal font size.
3. **Usage cell choice.** Display Settings offers text, bar, or both, grey or colour. In the quiet-table direction, default disk and memory cells to text plus a grey bar, with colour only past a threshold.
4. **Identify this hub.** A user-set header colour helps tell servers apart. In a fleet app, a per-site or per-host tint on the SSH/VNC/RDP title strip would help prevent wrong-machine commands.
5. **Background task tray.** [7.4.0](https://docs.unraid.net/unraid-os/release-notes/7.4.0/) gathers background operations in one tray with output visible from any tab. Use one tray for deploys, updates and agent jobs.

## Avoid

- Two token systems side by side, with conflicting values.
- Themes that also move navigation: every screen must work in both layouts.
- A 1000px minimum-width table as the phone answer.

## Licence

`@unraid/ui` and the API are [GPL-2.0-or-later](https://github.com/unraid/api/blob/main/LICENSE.txt). WebGUI file headers state [GPL version 2](https://github.com/unraid/webgui/blob/master/emhttp/plugins/dynamix/DisplaySettings.page); the repo reports no single top-level licence. Copying CSS or components into a non-GPL-compatible app is not safe. Take ideas and write your own. Logos, fonts and icons were not checked for separate terms.

## Not found

- A public design site, style guide or written design principles (not exhaustively searched).
- A high-contrast theme, or contrast targets.
- Rendered sizes: nothing was measured in a running system.
- Marketing-site colours and type: unraid.net was not inspected.

## Sources

- https://docs.unraid.net/category/release-notes/
- https://docs.unraid.net/unraid-os/release-notes/7.2.0/
- https://docs.unraid.net/unraid-os/release-notes/7.4.0/
- https://docs.unraid.net/unraid-os/release-notes/7.4.2/
- https://github.com/unraid/webgui
- https://github.com/unraid/api

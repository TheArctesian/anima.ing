# UniFi (Network and Site Manager)

## What it is

Ubiquiti's web and phone interface for its network hardware. Network manages one console; Site Manager (unifi.ui.com) lists and manages many sites [S1]. The current Network API docs are for 11.1.65, December 2026 [S2].

It is compact and nearly monochrome, with cool greys, one bright blue and saturated colours kept for status. I found no public design-system site. Token values below come from the script bundle of developer.ui.com [S3], Ubiquiti's docs site, **not the signed-in app**.

## Theming

- Tokens are named `desktop-color-…` with `-light` and `-dark` suffixes, plus `-oncolor` and `-oncolor-alpha` sets [S3].
- The library has a `motif-theme` key and a CSS-variables style tag [S3].
- Network has had a light/dark choice for years. Community posts put it under Settings > System > General > Theme; this may be stale [S4].
- I saw no high-contrast mode and no user themes.
- Stack: React. A 2023 Ubiquiti package depends on Emotion, styled-components and the private `@ubnt/ui-components` [S5].

## Tokens

Greys are all `hsla(214, 8%, L)`; the table gives L unless a full value is shown [S3].

| Token | Light | Dark |
|---|---|---|
| depth-bg-0 (page) | 98% | 8% |
| depth-bg-1 | white | 12% |
| depth-bg-2 | white | 17% |
| depth-bg-3 / 4 | white / white | 22% / 28% |
| text-1 | 14% | 98% |
| text-2 | 34% | 88% |
| text-3 | 54% | 74% |
| text-4 | 78% | 49% |
| global-primary (ublue-06) | hsla(214,100%,50%) | hsla(214,100%,64%) |
| focusvisible | hsla(214,100%,70%) | hsla(214,88%,45%) |
| green-06 | hsla(138,59%,51%) | hsla(138,55%,48%) |
| orange-06 | hsla(37,91%,55%) | hsla(37,85%,49%) |
| red-06 | hsla(359,86%,58%) | hsla(358,80%,66%) |
| input background | 96% | 17% |
| data-neutral | 78% | 49% |

Status data has its own names: positive, notice, negative, failover (blue), off (88% grey, light), plus up (purple) and down (cyan).

## Type, shape and density

- Font: `Inter, Lato, Arial, sans-serif` [S3]; the sign-in shell preloads Inter [S6]. Ubiquiti also serves its own "UI Sans", which the docs site loads [S7].
- Sizes: 9, 11, 13, 15, 19, 23, 27, 35 px. Weights 400, 600, 700.
- Radius: 4 (base and small), 8 medium, 16 large, round and pill. Borders 1px.
- Base unit 4px. Spacing: 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 56, 64, 72, 80.
- Buttons: 20, 24, 32, 40px. Inputs: 24, 32, 40px. Icons 16, 20, 24. App header 48 (classic) or 56.
- Shadows are wide and faint: low is `0 8px 24px`, high `0 12px 48px`, at 8% and 12% alpha in light.
- Table row heights and phone sizes: not found.

## Motion

Timing tokens: instantly 0, immediately 50ms, quickly 100ms, promptly 200ms, slowly 400ms, paused 3.2s [S3]. Easing and reduced-motion handling not found.

## Components

No official count. Token names show: buttons (primary, secondary, tertiary, toggle), checkbox, radio, toggle, input, date picker, slider, upload, form item, tabs, capsule tabs, pills, breadcrumbs, links, resizable table, option menu, tooltip, toast, modal and inline dialog, avatar, app header, main navigation and spinner [S3].

Product patterns: Site Manager 5.5.0 added a site side panel showing WAN details and health, with rename, reboot and logs, without entering the site [S8, read from a search excerpt]. Network 10.6 (25 August 2026) added a topology "Spotlight" that collapses unrelated devices, and a time-history control on radio and port overviews [S9].

## What makes it recognisable

One blue on a single-hue grey ramp, and dense 13px UI with 32px controls. Light mode separates layers by shadow on white; dark mode by lightness steps.

## Worth taking

1. **Side panel from the fleet table.** A row opens a panel with health and the two or three commonest actions; the list keeps its place. In the app: open SSH, VNC or RDP from the panel without a full machine page. Fits the ruled-table and control-room directions.
2. **Depth tokens resolved per theme.** Define `bg-0` to `bg-3`: light mostly white with a rule or shadow, dark stepping about 4-6% lightness. This replaces "invert the light surfaces".
3. **An `oncolor` set for always-dark areas.** Terminal and remote-desktop chrome can stay dark in light mode without local overrides.
4. **Status colours separate from the accent, with "off" as its own quiet grey.** A sleeping machine should not look like a failed one. This matters more with a blue-green accent beside green.
5. **Named timings** (100, 200, 400ms, and 3.2s for timed dwell) as custom properties, with your own reduced-motion override.

## Avoid

- 9px and 11px text; keep a floor of 11-12px.
- Light `text-3` (54% grey) is about 3.5:1 on white by my calculation, below 4.5:1 for small text.
- Per-component, per-state colour tokens (about 870 entries in the bundle). Without a component library, stay with a small semantic set.

## Licence

Proprietary. The EULA (updated 7 August 2020) bars copying, modifying, derivative works and reverse engineering without consent, subject to local law [S10]. The npm package points to the same EULA [S5]. Do not copy code, icons or UI Sans; treat the values as reference only.

## Not found

Public design system or Storybook; signed-in app tokens; official theme documentation; table row heights; phone app tokens; easing; reduced motion; high contrast.

## Sources

- S1 https://help.ui.com/hc/en-us/articles/11444786290071
- S2 https://developer.ui.com/network/v11.1.65/gettingstarted
- S3 https://developer.ui.com/_next/static/chunks/1u1uw76po_xnf.js (read 23 December 2026; file name changes per build)
- S4 https://community.ui.com/questions/Dark-Mode-in-Settings-area/e925f49d-0b17-4a7b-8f43-9eca9f62bf7a
- S5 https://unpkg.com/@ubnt/unifi-talk-ui@1.14.1-rc5/package.json
- S6 https://unifi.ui.com/
- S7 https://fonts.svc.ui.com/ui-sans-all.css
- S8 https://community.ui.com/releases/Site-Manager-5-5-0/52cfd435-cc07-4172-a0d4-f38751a3a1da
- S9 https://blog.ui.com/article/introducing-unifi-network-10-6
- S10 https://www.ui.com/eula/

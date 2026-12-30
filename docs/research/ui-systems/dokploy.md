# Dokploy: theming and design system

Checked 2026-12-23. "Released" is v0.31.13 (2026-12-19). "Next" is the `canary` branch (9dcfd95b, 2026-12-22), which has a v2 redesign merged just after that release.

## What it is

A self-hostable platform for deploying applications and databases, an alternative to Vercel and Heroku. The web app is React 19 with TanStack Router, Vite, Tailwind CSS 4, Radix and shadcn-style components, lucide icons, xterm.js and CodeMirror.

- Released: a floating sidebar that collapses to icons, and card-wrapped pages.
- Next: a top header (Projects, Infrastructure, Settings), flat page sections, status dots, a stats strip and a project canvas.

## Theming

- CSS custom properties named by role (`--background`, `--muted-foreground`), mapped into Tailwind with `@theme inline`. No primitive ramp.
- `next-themes` puts a class on the root and offers System, Light and Dark. Released code turns off transitions during the switch.
- Next makes `html` dark and overrides it with `html.light`.
- Released `globals.css` holds an old HSL layer and a later, unlayered oklch block. By the cascade oklch should win, leaving `hsl(var(--…))` uses invalid (inferred, not rendered). Next removes the old layer.
- Enterprise whitelabelling injects custom CSS, names and logos, with separate light-mode logos. The server code returns nothing for it on Dokploy Cloud.
- Terminals use a transparent background and `currentColor` text, so they inherit the theme. CodeMirror switches between GitHub light and dark.
- I found no high-contrast theme.

## Tokens

| Token | Released light / dark | Next light / dark |
|---|---|---|
| background | oklch(1 0 0) / oklch(0.145 0 0) | #ffffff / #000000 |
| foreground | oklch(0.145 0 0) / oklch(0.985 0 0) | #0a0a0a / #fafafa |
| card | oklch(1 0 0) / oklch(0.205 0 0) | #fafafa / #0a0a0a |
| muted | oklch(0.97 0 0) / oklch(0.269 0 0) | #f5f5f5 / #111111 |
| muted-foreground | oklch(0.556 0 0) / oklch(0.708 0 0) | #666666 / #a1a1a1 |
| primary | oklch(0.205 0 0) / oklch(0.922 0 0) | #0a0a0a / #fafafa |
| border | oklch(0.922 0 0) / oklch(1 0 0 / 10%) | #e5e5e5 / #1f1f1f |
| input | oklch(0.922 0 0) / oklch(1 0 0 / 15%) | #e0e0e0 / #262626 |
| ring | oklch(0.708 0 0) / oklch(0.556 0 0) | #a3a3a3 / #525252 |
| destructive | oklch(0.577 0.245 27.325) / oklch(0.704 0.191 22.216) | #e7000b / #fb2c36 |
| radius | 0.625rem | 0.5rem |

Neutrals are pure grey. Status colours are Tailwind utilities, not tokens.

## Type, shape and density

- Inter Variable throughout; Fraunces is also loaded. Next sets tabular numbers on `body`.
- Next sizes: 11px uppercase labels (0.08em tracking), 12px table headers, 13px helper text, 13.5px fields, 15px section titles.
- Buttons: 28, 36, 40 (default) and 44px. Inputs: 40px.
- Released table: 48px header, 16px cell padding. Next: 10px block padding and quiet 12px grey headers.
- Next header: 56px. Released sidebar: 19.5rem in the dashboard, against a 16rem component default.
- Overlays use a 1px 10% foreground ring with a soft shadow.
- Phone: below 768px the released sidebar becomes a sheet. Next hides nav and search and shows a menu button.

## Motion

Released tokens: 150 to 400ms, easing `cubic-bezier(0.22, 1, 0.36, 1)`. Page entry slides 8px with a 3px blur. Side panels open in 400ms and close in 350ms, and stop under reduced motion. Next keeps the panel motion and adds a 1.6s status pulse and a receding panel behind log drawers; I saw no reduced-motion rule for those two.

## Components

`components/ui` at the release has about 50 files: the usual shadcn set plus sidebar, command, file-tree, secrets, dropzone, unit-input, number-input and time-badge. Also notable:

- A command palette on Cmd/Ctrl+J.
- Released status: a 14px dot whose word appears only in a tooltip.
- Next status: a 7px dot, with a word on the service page.
- Next stats strip: Services, Deploying, Failed, Servers, separated by 1px gaps. Hints name the failing services or say none are failing.
- Next shared empty state, list toolbar and skeleton list loader.

## What makes it recognisable

Released looks like stock shadcn. Next is stark black or white with no accent hue, hairline borders, small dots and uppercase micro-labels.

## Worth taking

1. **Attention strip with names.** A 1px-divided row above the fleet: unreachable, agents waiting, deploys running. Each hint names the items or says nothing is wrong.
2. **Grey for healthy.** Next's projects list colours only deploying and failed. Keep the app's colour for machines needing action.
3. **Terminal inherits the theme.** Transparent background and `currentColor` text would match SSH panes to light and dark. Set cursor and ANSI colours for both.
4. **A flat panel variant.** Next restyles cards as unboxed sections inside page shells. One panel component with a `flat` prop would serve both dashboard and detail views.
5. **Receding layer.** When logs open over a machine panel, scale it to 0.985 and dim it; disable under reduced motion.

## Avoid

- Two token layers in one file, with `hsl()` wrappers around oklch values.
- One state with two meanings: `done` is a grey "Healthy" in the projects list and a green "Running" on the service page; deploying is yellow in one and orange in the other.
- Flattening and hiding parts (even settings descriptions) with long descendant selectors. Brittle; use props.

## Licence

Apache 2.0, except content under any `/proprietary` directory, which has its own licence (`LICENSE_PROPRIETARY.md`, not read). Whitelabelling code sits there: do not copy it. Apache code may be copied with licence and notice obligations; take ideas, since React components do not port to Svelte.

## Not found

- A design site, design documentation or published palette.
- Rendered screens of either version: all app observations come from source.
- Contrast figures, touch-target rules.
- The contents of the next version's phone menu.

## Sources

- https://github.com/Dokploy/dokploy/releases/tag/v0.31.13
- https://github.com/Dokploy/dokploy/blob/v0.31.13/apps/dokploy/src/globals.css
- https://github.com/Dokploy/dokploy/blob/v0.31.13/apps/dokploy/package.json
- https://github.com/Dokploy/dokploy/blob/v0.31.13/apps/dokploy/src/routes/__root.tsx
- https://github.com/Dokploy/dokploy/tree/v0.31.13/apps/dokploy/src/components/ui
- https://github.com/Dokploy/dokploy/blob/v0.31.13/LICENSE.MD
- https://github.com/Dokploy/dokploy/pull/6353
- https://github.com/Dokploy/dokploy/blob/canary/apps/dokploy/src/styles.css
- https://github.com/Dokploy/dokploy/blob/canary/apps/dokploy/src/components/dashboard/projects/status-dot.tsx
- https://github.com/Dokploy/dokploy/blob/canary/apps/dokploy/src/components/dashboard/project/service-status.tsx
- https://github.com/Dokploy/dokploy/blob/canary/apps/dokploy/src/components/dashboard/projects/projects-stats.tsx
- https://github.com/Dokploy/dokploy/blob/canary/apps/dokploy/src/components/layouts/header.tsx
- https://docs.dokploy.com/docs/core/enterprise/whitelabeling
- https://dokploy.com

# Bits UI and Melt UI

## What it is

Headless Svelte libraries: behaviour and accessibility, not a look. Bits UI is at 2.24.3 (2026-12-19) and needs Svelte `^5.33.0`. Its architecture was inspired by Melt UI. Melt has two lines: the Svelte 5 rewrite, `melt` 0.44.0 (2026-01-04), and the older `@melt-ui/svelte` 0.86.6 (2025-03-28).

## Theming

Neither library defines a theme, palette or type scale. You style through:

- `class` and `style` props, or a `child` snippet that hands you the element so scoped styles apply.
- Stable part attributes (`data-accordion-trigger`; Melt: `data-melt-toggle-trigger`).
- State attributes (`data-state`, `data-disabled`; Melt: `data-checked`).
- Measured values as CSS variables (`--bits-select-anchor-width`, `--bits-accordion-content-height`; Melt slider: `--percentage`).

The only real theme is on the Bits docs site (`app.css`, Tailwind 4). It sets custom properties on `:root`, overrides them under `.dark`, and maps them into Tailwind with `@theme inline`. I saw no high-contrast or user themes in that file.

## Tokens

Bits docs site values only.

| Token | Light | Dark |
|---|---|---|
| `--background` | `hsl(0 0% 100%)` | `hsl(0 0% 5%)` |
| `--background-alt` | `hsl(0 0% 100%)` | `hsl(0 0% 8%)` |
| `--foreground` | `hsl(0 0% 9%)` | `hsl(0 0% 95%)` |
| `--foreground-alt` | `hsl(0 0% 32%)` | `hsl(0 0% 70%)` |
| `--muted` | `hsl(240 5% 96%)` | `hsl(240 4% 16%)` |
| `--border-card` | `hsla(240 6% 10% / 0.1)` | `hsla(0 0% 96% / 0.1)` |
| `--border-input` | `hsla(240 6% 10% / 0.17)` | `hsla(0 0% 96% / 0.17)` |
| `--accent` | `hsl(204 94% 94%)` | `hsl(204 90% 90%)` |
| `--accent-foreground` | `hsl(204 80% 16%)` | `hsl(204 94% 94%)` |
| `--destructive` | `hsl(347 77% 50%)` | `hsl(350 89% 60%)` |
| `--tertiary` (warm highlight) | `hsl(37.7 92.1% 50.2%)` | `hsl(61.3 100% 82.2%)` |

There is no success or warning token by name.

## Type, shape and density

Docs site only. Inter, JetBrains Mono, Cal Sans for display; extra size `--text-xxs: 10px`. Radii are large: card 16px (large 20px, small 10px), input 9px, button 5px. Inputs are `3rem` high (small `2.5rem`). The default demo button is `h-12` with 15px text; the agent approval buttons are `h-9` with 12px text. Shadows are small (`--shadow-mini`, `--shadow-card`), with one larger popover shadow. On coarse pointers, `extend-touch-target` grows the hit area by `-inset-2` without changing the visible size.

## Motion

The library ships no animation CSS. It waits for your CSS transitions before unmounting, and exposes `data-starting-style` and `data-ending-style` for enter and exit. `forceMount` supports Svelte transitions. The styling guide's example is 150ms ease on opacity and scale 0.96.

Docs site: accordion 0.2s ease-out; scale and fade in 0.2s, out 0.15s. Its agent effects (ring 120ms, value flash 900ms, approval entry 160ms) switch off under `prefers-reduced-motion: reduce`.

## Components

Bits UI's introduction lists 43: overlays and menus; form controls including Combobox, PIN Input and Slider; eight date and time parts; Command, Tabs, Accordion, Scroll Area, Meter, Progress, Pagination and Toolbar. I saw no table, tree, split pane or toast in that list.

Melt's rewrite offers builders (classes that return attributes to spread) with optional component wrappers. It has Tree, Toaster, File Upload and Spatial Menu builders.

`bits-ui/experimental/agent` exposes live controls to an AI agent through three tools: `snapshot`, `query`, `act`. It covers 24 components plus native HTML controls.

## What makes it recognisable

No visual signature. The recognisable choices are attribute-driven styling and, newly, agent safety declared in markup.

## Worth taking

1. **Approval that names the consequence.** `data-agent-confirm="reason"` marks a risky control; the reason reaches the human. The demo card docks at the bottom of its panel, non-modal, with a top rule, the reason, a mono `action · target` line, Deny focused and Escape denying. In the app: use this shape for coding-agent approvals in all three directions. It fits the attention page best.
2. **Show who is in control.** `onToolCall` drives a frame, status text and Stop button; the docs suggest a 1-5s grace period for external agents. In the app: give any agent-driven or remote session pane a 2px ring, a current-step label and Stop. Use a colour distinct from the accent.
3. **Flash changed values.** A 900ms tint fading to transparent. In the app: mark table cells or panes an agent or live update changed, with no motion under reduced motion.
4. **Redaction and hiding.** `data-agent-secret` returns `[redacted]`; `data-agent-hidden` removes a subtree, including the approval UI. In the app: if it ever exposes its UI to agents, mark credential fields and approval and Stop controls, and fail closed.
5. **Larger touch targets, same density.** Add an invisible `::after` with `inset: -8px` under `@media (pointer: coarse)`, checking neighbours in dense rows do not overlap. In the app: keeps the ruled table tight on the phone.
6. **Borrow behaviour only where it is hard.** Combobox, Command, menus and Scroll Area could come from Bits and be styled with the existing custom properties, with no Tailwind. This adds a component dependency.

## Avoid

- Copying the docs look: 16-20px cards, 48px inputs and Inter clash with 2-4px corners and IBM Plex.
- Relying on the agent module yet: it is experimental and expects breaking changes.
- Starting on `@melt-ui/svelte`; its repository was last pushed 2025-09-30. The rewrite is still 0.x.

## Licence

`huntabyte/bits-ui`, its `docs` folder, `melt-ui/melt-ui` and `melt-ui/next-gen` are MIT (repository metadata or licence files). Copying code is allowed if the copyright and permission notice travel with substantial portions. Docs fonts and icons were not checked.

## Not found

Design-system document, spacing scale, row heights, contrast guidance, Melt demo colours, any security review of the agent module.

## Sources

- https://bits-ui.com/docs/introduction
- https://bits-ui.com/docs/styling
- https://bits-ui.com/docs/transitions
- https://bits-ui.com/docs/agents/overview
- https://bits-ui.com/docs/agents/safety
- https://github.com/huntabyte/bits-ui/blob/main/docs/src/lib/styles/app.css
- https://github.com/huntabyte/bits-ui/blob/main/docs/src/lib/components/agent/agent-approval.svelte
- https://github.com/huntabyte/bits-ui/blob/main/packages/bits-ui/package.json
- https://github.com/huntabyte/bits-ui/releases
- https://github.com/huntabyte/bits-ui/blob/main/LICENSE
- https://next.melt-ui.com/guides/how-to-use
- https://github.com/melt-ui/next-gen/blob/main/docs/src/content/docs/guides/styling.md
- https://github.com/melt-ui/next-gen/tree/main/packages/melt/src/lib/builders
- https://github.com/melt-ui/next-gen/releases
- https://github.com/melt-ui/melt-ui

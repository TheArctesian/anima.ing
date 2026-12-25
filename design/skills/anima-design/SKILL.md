---
name: anima-design
description: Apply or review the approved Anima.ing design language on client, desktop or mobile surfaces. Use for UI migrations, visual comparisons, shared controls, states, motion and design coverage. Skip backend-only and unrelated brand work.
---

# Anima design

Resolve paths from the Anima repository root. Read the relevant sections of `docs/spec/design-spec.md` and the feature plan.
Use the design system programme in `docs/plans/ui-site-language-plan.md` for scope and evidence.
Respect the requested deliverable. A preview can stay local, and approval of one surface does not clear other surfaces for release.

## Choose the reference

Look under `apps/client/src/lib/`. Compare the current component, its callers and the approved revision when they disagree.

| Need | Inspect | Preserve |
| --- | --- | --- |
| Transient feedback | `nav/notices/ToastStack.svelte` and `Toast.svelte` at `6fd393002f` | Bottom placement clear of system controls, readable stack order, dismissal, keyboard access and safe areas |
| Persistent state | `states/` at `62d78a6837` | A short heading, a concrete explanation and a relevant next action. Distinguish first use from filtered results and failures |
| Grouped preferences | `settings/SettingsSection.svelte` and `SettingRow.svelte` at `62d78a6837` | A single quiet surface, inset dividers, aligned controls, clear saved and unsaved states |
| Navigation | `nav/Nav.svelte` and `hosting/sections/HostingSections.svelte` at `15a82f625` | Stronger teal selection for the main destination, quieter section selection, accessible names when collapsed and labelled phone tabs |
| Decisions and input | `forms/modal/ConfirmModal.svelte`, `forms/FormButton.svelte` and `forms/segmented/` | Specific action verbs, safe initial focus, busy state, cancellation, focus return and existing keyboard semantics |

Use a shared primitive when behaviour matches. Check other consumers before changing its defaults.
Keep tables, charts, logs, terminals and remote displays dense. Keep status and recovery close to the affected object.
Use sentence case. Describe what happened and what a person can do. Avoid implying success before confirmation.

Choose semantic roles from `design/tokens/`. Use quiet text for supporting facts, sage for success, amber for attention and rose for danger.
Pair meaning with text or a symbol. Test contrast against the actual surface in each palette.
If a role is missing, extend the token source and run `bun run --cwd design tokens`. Check the generated diff.
Use existing `motion/roles/` helpers for press, disclosure and transitions. Keep focus and layout stable and test reduced motion.
Record conflicts between approved visuals and current requirements. Resolve them with the owner before marking the check complete.

## Prove the change

Reproduce the state with synthetic data. Start at `apps/client/browser/gallery/screens.ts` and follow the owning screen list.
Use `steps.ts` and `apps/client/browser/synthetic/` for partial results, connection failures, gated features and empty fixtures.
Use a named screen in filters. Numeric screenshot prefixes can move.

For example, check the first device action separately from the filtered list action. Run from the repository root after bootstrap.

```sh
bun run --cwd apps/client test src/lib/devices/screen/screen.test.ts -t DEV-005
bun run --cwd apps/client build
bun run --cwd apps/client gallery --grep '(dark|light)-1280 .*-devices-empty\.png'
```

Inspect both images under `apps/client/gallery-shots/`. Confirm the empty panel offers Add device and the filter test clears filters.
For a different task, substitute its component tests and gallery case. Rebuild after client changes.
Use the same fixture, size, palette, typeface and motion settings for both revisions. Save earlier images before running the next capture.
Check that the intended state appears. A passing screenshot command proves only that capture ran.

Read `apps/client/browser/gallery/README.md` for width and palette choices. Check the selected modes in `shots.ts`.
The standard gallery uses WebKit with reduced motion. Check normal motion, focus order, touch and responsive edges separately.
Use `bun run --cwd apps/client test:browsers` with the relevant spec and projects for behaviour.
Record unavailable platform checks explicitly. Keep native, engine and visual results distinct.

Report the revision, scenario, configuration, comparison, functional assertions, remaining gaps and evidence location.
Register applicable mockup changes and comparison records per PLN-019. Keep discovery, scenario, visual review and regression counts separate.
Never update accepted images as a side effect of a test run.

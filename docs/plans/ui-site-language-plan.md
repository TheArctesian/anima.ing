---
kind: Plan
state: In progress
evidence: Version 1.1 (2026-12-25). The operator requested DS-00 through DS-16. The shared components and Settings landed in `62d78a6837`.
---

# Anima UI design language

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

Status: the header of this document holds the state (PLN-020). History: **approved for implementation (operator, 2026-11-13).** Integrate approved work through the merge train on `dev`.
Follow the [release procedure](../procedures/releases.md) for later promotion. The mockups are in `docs/mockup/site-language/index.html`; the spec text
for each row goes into `design-spec.md` in Phase B.

## Design system programme

Version 1.1, 2026-12-25. The operator requested continuous coverage of Anima.ing, including new work on `dev`.
This programme serves [priority 4.1](../plan/priorities.md) and the [design specification](../spec/design-spec.md), Sections 5 and 6.
The historical phases below record earlier decisions. The relevant feature plan still owns each product behaviour.

### Decisions

- Keep the approved notification stack (`6fd393002f`), shared components and Settings (`62d78a6837`) as visual references.
  Use the approved navigation preview (`15a82f625`) for comparison. Check integration separately.
- Group related controls on a quiet surface with inset dividers. Use teal for selection and reserve stronger colour for meaning.
  Pair status colour with a word or symbol. Keep dense data legible and preserve the space for work.
- Follow the existing motion rules for focus, feedback and disclosure. Keep the outcome clear under reduced motion.
- Extend the [tokens](../../design/tokens/), [synthetic hub](../../apps/client/browser/synthetic/) and [WebKit gallery](../../apps/client/browser/gallery/).
  Use the existing platform behaviour and access rules. Never enable a live service to capture an unavailable state.
- Use independent reviewers for shared components and changed screens. Never accept replacement images solely because the latest run produced them.

### Tasks

The table holds the delivery state and evidence. The [machine-readable register](../../design/coverage/tasks.json) supplies the acceptance criteria and dependencies.
Keep its status fields in step with this table. Start independent tasks after their listed dependencies pass.
Work on separate surfaces in isolated worktrees. Check claims before each assignment, including overlapping work on maps and sessions.
Keep one owner for shared files. Review combined changes before integration.

| Task | Scope | Needs | State | Commits or work in progress |
| --- | --- | --- | --- | --- |
| DS-00 | Programme and inventory | None | In progress | [Inventory and drift evidence](../../design/coverage/evidence.md) at `57d9b9bacc` |
| DS-01 | Foundations and guidance | DS-00 | In progress | Guidance at `5ec29edf66` and shared tokens at `689b16cbfa` |
| DS-02 | Feedback and states | DS-01 | In progress | Notice interaction checks |
| DS-03 | Settings and navigation | DS-02 | In progress | Gallery checks at `59f307d5a8` and `92e6677947` |
| DS-04 | Forms and controls | DS-01 | In progress | Shared control audit |
| DS-05 | Dialogs and menus | DS-02, DS-04 | Not started | — |
| DS-06 | Lists, tables and filters | DS-02, DS-04, DS-05 | Not started | — |
| DS-07 | Devices | DS-03, DS-06 | Not started | — |
| DS-08 | Hosting | DS-03, DS-06 | Not started | — |
| DS-09 | Charts and logs | DS-02, DS-06 | Not started | — |
| DS-10 | Code and Chat | DS-03, DS-05, DS-06 | Not started | — |
| DS-11 | Projects, Library and extensions | DS-03, DS-06 | Not started | — |
| DS-12 | VPN, terminals and remote access | DS-03, DS-05, DS-06 | Not started | — |
| DS-13 | Authentication and onboarding | DS-02, DS-04, DS-05 | Not started | — |
| DS-14 | Native and mobile | DS-03, DS-04, DS-05 | Not started | — |
| DS-15 | Independent audit | DS-01, DS-02, DS-03, DS-04, DS-05, DS-06, DS-07, DS-08, DS-09, DS-10, DS-11, DS-12, DS-13, DS-14 | Not started | — |
| DS-16 | Permanent enforcement | DS-15 | Not started | — |

### Corrections to existing controls

| Task | Defect | State | Check |
| --- | --- | --- | --- |
| DS-10-TIP-ESCAPE | In Code, Escape does not close the thread title tooltip when the pointer is on the title and the keyboard focus is on Scroll to end (UI-027, WCAG 1.4.13). | Not started | At 320 and 390 px, press Escape without moving the pointer. Check that the tooltip closes and the focus and draft stay in place. Check pointer exit separately. |
| DS-14-PROJECT-FOCUS | After a person selects a project on a phone, Shift+Tab moves Browse folders under the fade (MAT-003, MAT-004). | Not started | Check both Tab directions at 320 px. Keep the focus indicator clear of the fade. Keep the selected project and access choice. |

### Coverage and evidence

Run `bun run --cwd design coverage` from the repository root to refresh the local snapshot.
Inspect the dashboard and inventory in `design/.coverage/current`. Keep durable evidence outside that ignored directory.
Record the source commit, changes since that commit and the exact test configuration with each result.
Use stable identifiers to connect a surface, its owner, its consumers, its scenarios and its evidence.
Track four measures separately. Publish the count and denominator of each measure.

| Measure | What counts | Evidence |
| --- | --- | --- |
| Discovery | Every entry point and nested surface has an owner and a reachability decision. Include optional, gated and platform-only views. | Source path, route or trigger, platform, capability, shared dependencies and task |
| Scenarios | Each applicable state and configuration has a reproducible case. | Fixture, steps, action, expected outcome and configuration |
| Design review | A reviewer checked the rendered state against the approved language. | Before and after images, reviewer, date, decision and remaining findings |
| Regression | The required checks passed on the relevant revision. | Command or run link, commit, environment, result and retained failure evidence |

For each surface, list applicable states before counting cases. Include intermediate states and recovery after failure.
Check both appearances, each registered palette, supported interface and machine typefaces, motion settings and responsive breakpoints.
Exercise keyboard and touch paths, accessible names, focus order, announcements, contrast, zoom and text clipping.
Check the supported browser engines and applicable native builds. A browser screenshot cannot certify a native interaction.
Record each exclusion with its scope, reason, reviewer, evidence and condition for review.
Keep unavailable environments and missing permissions visible as outstanding checks.
Use [human checks](../need-human-testing.md) for work that needs a person.

### Checkpoints and handoff

1. Fetch `origin/dev` at the start of each cycle and before integration. Record its SHA and the worktree revision.
2. Compare the inventory with the previous checkpoint. Track additions, removals, renames and changes to shared dependencies.
3. Add missing scenarios and affected consumers to the backlog. Reopen stale reviews and results. Preserve earlier evidence.
4. Select unblocked work. Record the owner, branch, scope, dependency and next action before leaving a task.
5. Run the affected checks. Record failures before correcting them. Keep tests and approved references intact.
6. Obtain the required approvals for integration, significant decisions and external changes. Check the combined candidate through the merge train.
7. Verify the integrated commit on `origin/dev`. Refresh coverage if the target moved. Record outstanding work and the next checkpoint.

Use one recovery check every 30 minutes during migration. Skip a cycle when the owner is active.
Check incoming work every two hours. Run the regression matrix nightly, summarise progress daily and audit all surfaces weekly.
Record schedule changes and verify the next run. Do not run overlapping workers on the same task.

The initial inventory base is `62d78a6837c23c81c6a50fd10e9233c814651cab`.
DS-01 must check the palette-specific phone highlight against UI-001.
DS-03 must compare the inset navigation marker with the width in NAV-002.
Record resolutions against the applicable specification and approved design.

Close migration only at a recorded, current `origin/dev` SHA.
Every surface must be accounted for. All applicable scenarios, required gates and visual reviews must pass.
Resolve unexplained regressions and untracked additions. Verify all approved integrations and review every exclusion.
Stop migration recovery at that checkpoint. Keep monitoring drift and reopen coverage when a new change invalidates evidence.

## Original design decisions

### Answers to the open questions (2026-11-13)

| Row | Answer |
|---|---|
| D1 | Drop 700. The app ships Plex Sans 200, 400 and 500; `weight-bold` is removed and its uses move to `weight-medium`. Under OpenDyslexic, light maps to regular and medium to bold |
| D2 | IBM Plex Mono everywhere, the terminal included, with a Nerd Font symbols-only face after it so shell prompt glyphs still draw |
| D5 | One display size on every top-level page, Settings included |
| D6 | The small-caps section head is enough on long forms; the rows under it carry the rest. Changed by R-279 (2026-11-20): the head and each label are in sentence case, not in capitals |
| D9 | The devices grid uses hairline tiles, not raised cards |
| D12 | The resolve entrance plays on first load and on a route change, never when a list re-renders in place |
| D13 | Sign-in shows the particle doors, a still mark under reduced motion |
| D15 | Glass stays on hold; the material tokens remain, unused |
| D17 | The client keeps the existing whole-device write and sends it per change (debounced for text); no new hub function, so no new command or MCP tool (CMD-030) |
| D18 | Keep the status word column on wide windows (UI-003: a word with every status) |

## Operator ruling (2026-11-13)

| ID | Ruling |
|---|---|
| UR-7 | The design of the marketing site (`anima-site`, built 2026-11-13) is the new design language of the app. Where it conflicts with an earlier design decision (UI-*, NAV-*, the redesign direction, UR-1 to UR-6, the Phase 1 philosophy), the site's language wins. This document lists each conflict and the proposed change, for approval one by one. |

## 1. The site's language

The site uses the app's own Graphite palette, so colour does not move. What is new is how the
interface is drawn.

| Trait | The site | The app today |
|---|---|---|
| Page ground | `surface-sunken` (#16181B); content sits directly on it | `surface-base` window, `surface-raised` cards |
| Grouping | Hairline rows: a `border-subtle` line between rows, no card fill | Raised cards and tables ("surfaces, not borders") |
| Display type | IBM Plex Sans **200** (Light), large, tracking −0.03 em | 700 for titles; 400 and 700 only |
| Labels | Small caps: 10.5 px, weight **500**, tracking +0.14 em, uppercase, `text-tertiary`, Plex Sans (never mono). The application does not take this trait (R-279): its labels are in sentence case, `text-sm`, weight 500, `text-secondary`, tracking +0.01 em | Sentence-case labels |
| Section head | Icon, a 28 px rule, then the label | Bold title, no icon (UI-026) |
| Machine text | IBM Plex Mono | Fira Code |
| Icons | Carbon (outline, 16 px), brand marks from Simple Icons; used widely, always beside a word | Nerd Font glyphs, four places only (UI-014, UI-026) |
| Corners | 4 px everywhere; straight-edged | 4, 6, 10 px |
| Accent | nord8, sparingly; frost ramp (nord10 → nord7) for the logo and ordered series | nord8 |
| Quiet text | A fourth text tier, `text-quiet` (#5C6169), for decoration only | Three tiers |
| Planned | nord15 (purple) marks what is not built yet | — |
| Motion | `ease-enter` (0.2, 0, 0, 1); content resolves from a short blur and a few px of rise; rows nudge right on hover | Springs and the same ease |
| Logo | The doors mark, frost blue to cyan, veering right | `logo.png` |
| Never | Glows, all-caps monospace, heavy shadows, rounded pills for containers | — |

## 2. Spec delta (each needs a yes or a change)

| # | Requirement | Today | Proposed | Open question |
|---|---|---|---|---|
| D1 | UI-010, UI-019, `weight-*` | Plex Sans 400 and 700 only, so OpenDyslexic keeps the hierarchy | Add `weight-light` 200 (display titles) and `weight-medium` 500 (labels, emphasis). Bundle Plex Sans Light and Medium. Under OpenDyslexic, light maps to 400 and medium to 700 | Keep 700 at all, or drop it for 500? |
| D2 | UI-011, `font-mono` | Fira Code | IBM Plex Mono for machine text; one family with the interface face | The terminal: Plex Mono too, or keep a Nerd Font mono for glyphs in shell prompts? |
| D3 | UI-014, UI-016, UI-022 | Nerd Font glyphs, one class-name table | Carbon icons as inline SVG components, brand and OS marks from Simple Icons; one name table stays (`$lib/icons`). The Nerd Font Propo files remain only for OpenDyslexic text | — |
| D4 | UI-026 | Icons in four places | Icons also lead section heads, key-value labels and detail lists. Still never in place of a word; status still pairs icon and word (UI-003) | — |
| D5 | Page title | `text-2xl` 1.5 rem, bold | New `text-display` 2.25 rem, weight light, tracking −0.03 em, for the `h1` of top-level pages only (Devices, Live sessions, Settings). Detail pages use the detail bar's title instead (D16) | Size on dense pages (Settings)? |
| D6 | Section titles | Bold, larger than body | Section head = icon + rule + small-caps label; the section's content carries the hierarchy | Is a small-caps head enough on long forms? |
| D7 | `tracking-*` | −0.01, 0, +0.01 em | Add `tracking-tight` −0.03 em (display) and `tracking-label` +0.14 em (small caps) | — |
| D8 | `radius-*` | 4, 6, 10, 999 px | `radius-sm` 2, `radius-md` 4, `radius-lg` 4; `pill` only for status dots | — |
| D9 | Philosophy 3, `elevation-1` | Surfaces, not borders: raised cards | Ground is `surface-sunken`; lists and key-value groups are hairline rows; `surface-raised` only for inputs, menus, dialogs and the session view | Devices grid: hairline tiles or keep cards? (mockup shows both) |
| D10 | Colour roles | Three text tiers | Add `text-quiet` (decoration only, never the only carrier of information, exempt from 4.5:1 like `text-tertiary` today) and `planned` (nord15) | — |
| D11 | `chart-*` | Series colours | Withdrawn: the device pages' charts and meters are already right and stay as they are (operator, 2026-11-13). The mockup's frost-ordered lines are illustration only | — |
| D12 | Motion, 5.7 | Springs, fades | Add the "resolve" entrance: opacity, 4 px rise, 6 px blur to none, `duration-base`, `ease-enter`; no blur under reduced motion. Rows nudge 6 px on hover | Page transitions too, or first load only? |
| D13 | Logo, NAV and sign-in | `logo.png`, 24 px block | The vector doors mark. Sign-in shows the particle doors mark behind the form (a still mark under reduced motion) | Particles on sign-in: yes or too much? |
| D14 | Content width, density | `content-form` 44 rem | Unchanged. Row height 44 px for list rows, 36 px for dense tables | — |
| D16 | Detail page header, §6 and every detail page | Back link, large title, badge, a row of buttons, a warning banner, then tabs | The detail bar (operator chose it for the device page, 2026-11-13, over a statement title and an identity column; then for every detail page: devices, sessions, and later projects, builds and runs). One line: the breadcrumb "Devices / name" is the title (OS mark, `text-xl` medium, not `text-display`), then the combined status as a word (DEV-006), the address in mono, and on the right one split button to connect (the default protocol, with the others and "Set up RDP" behind its arrow), Edit and More. The status's reason is one sentence under it with a Review link, not a banner. The bar and the tabs pin together while the page scrolls; once pinned, the reason folds away (no animation under reduced motion) and stays on the status as a tooltip. The Health list drops its Status row, since the bar carries it. Each detail page fills the same slots: its parent list in the breadcrumb, its own status, one mono identifier, its main action as the split button, Edit and More | — |
| D17 | Device settings tab, §7 and the device form | Five bordered accordion cards (General, SSH, RDP, VNC, Files and clipboard, plus Sessions), labels above full-width inputs, green "Credential stored" text with an empty password field, a red VNC block, Cancel and Save always at the bottom, the check defaults as a footnote | Draft, for the operator's notes. One column (46 rem) of related groups, each with a section head, plus a sticky "On this page" index on wide windows. **Device**: name, address, kind, operating system, tags (chips), MAC address, as settings rows (label and hint left, control right). **Monitoring**: metrics source as a segmented control; the check defaults become a row with "Open Checks". **Connections**: one hairline row per protocol (name, summary such as "Port 22 · okita · password", an on/off switch); a row opens to its fields. A protocol that is not set up shows "Set up" instead of a switch. A stored secret is a row ("Stored, in the hub, encrypted", Replace, Remove), not an empty field. The SSH host key and the last test result ("Passed 2 min ago · 41 ms") sit in the SSH row. The VNC warning is one inline sentence in the warning colour. **Sessions and files**: session limit as a stepper; upload, download, copy and paste as pairs of switches. Every change saves as it is made (operator, 2026-11-13): there is no Save or Cancel. Switches, segmented controls, steppers and tags save at once; text and selects save on leaving the field or Return, so a half-typed value never saves. Beside the label, "Saving…" turns into "Saved" and fades; a value the hub refuses stays unsaved, with its input outlined and one line under the fields saying why. A secret is the exception: Replace opens its own field with "Save password" and Cancel. One quiet line at the top of the tab says how saving works. The macOS Remote Login button shows only for a Mac | Does the hub need a per-field write (PATCH) for this, or does the client send the whole device each time? |
| D18 | Devices list, §6 | A label, title and subtitle, then a separate "Needs attention" list, a toolbar with a status segmented control, then the table or cards | Draft, for the operator's notes. The light display title with Add device on its right. Under it, one count line that is also the status filter: "12 devices · 1 down · 2 with a warning · 1 unknown · 8 up"; a count filters on click and again to clear. One quiet toolbar between hairlines: search, Tags, Site on the left; Sort (Status, problems first; Name; Uptime, lowest first) and List or Grid on the right. No separate attention list: sorted by status, the list has two groups, "Needs a look" and "Up". A problem row puts its reason, how long ago, and the fix ("Open checks", "Review key") where an up row shows CPU, memory and disk, and carries a 2 px status edge. Columns: status word, OS mark with name and host, 24-hour uptime, last 50 checks, meters or reason, connect as icon buttons (SSH, VNC or RDP, Wake) in a fixed-width column so every row lines up. Each meter is an icon and a word over its value and a thin bar: CPU (Carbon `chip`), Memory (`sim-card`), Disk (`vmdk-disk`, the root volume; the tooltip names how many drives) and, only for a device with a GPU, VRAM (`spyre-accelerator`). Carbon has no RAM or GPU icon; these are the closest. A meter over 85% turns its icon and value the warning colour. Below 1100 px each device takes two lines (name; status or host and uptime) with the meters or reason on the right; on phones the right column goes and the reason moves to the second line. Grid view uses hairline tiles with the same groups; a problem tile shows its reason and, if the device reports them, its meters too | Keep the status word column on wide windows, or let the edge and the group carry it? |
| D15 | Materials, 5.6 (MAT-001 to MAT-010) | Translucent chrome, panel and overlay with background blur | On hold: the mockups use opaque surfaces only. The sidebar and the pinned tab bar sit on `surface-sunken`; sign-in is `surface-raised` with a hairline; menus are `surface-overlay` with a `border-strong` edge and a shadow. Frosted glass was tried and taken out (operator, 2026-11-13); the spec's material tokens are not removed, only unused for now | Bring glass back later, and where? |

Unchanged: the Graphite and Nord palettes, the light appearance, every contrast rule (UI-002,
UI-004, UI-005, UI-024), control heights (UI-013), the 4 px grid (UI-012), tabular figures (UI-025),
HelpTip (UI-028), button tones (UI-029) and the empty, loading and error states (UI-030).

## 2a. Planned surfaces the tokens must serve

Source: operator rulings of 2026-11-13 in the Coolify integration sessions, recorded on branch
`claude/fixes-integration` (local) in `docs/plans/extensions-plan.md` (Sections 2.8, 3.3, 4.2, 4.2.2, 4.15) and
`docs/plans/projects-and-builds-plan.md`. Planned, not built; listed so Phase B does not add
tokens that are about to be orphaned or miss ones that are about to be needed.

| # | Change | Token consequence |
|---|---|---|
| P1 | The top-level Builds item leaves the navigation; build status moves to projects (BLD-080 is being changed) | Add no Builds-only layout tokens. The mockup still shows the Builds item; it goes when this lands |
| P2 | A "running now" area at the bottom of the navigation, above Settings: builds in progress and live sessions. Reminders also sits there; order undecided | A compact row (smaller height, tighter spacing, `text-xs` or `text-sm`, truncation), a status mark legible at that size, a "live" motion with a reduced-motion form, an empty state that takes no space. Inside the bar's material: no second blur (MAT-009) |
| P3 | One shared status set across builds, sessions, deployments, workflow runs and devices | Status roles named for the state, not the page: queued, running, succeeded, failed, degraded, unknown (today's `up`, `down`, `degraded`, `unknown` map onto it; `queued` and `running` are new). Always with a word (UI-003) |
| P4 | Weekly charts on project cards; usage charts and budget meters for the Model gateway | None new: reuse the device pages' charts and metric bars as they are (`chart-series-1` to `-6`, `chart-axis`, `chart-grid`, `chart-threshold`, and the bars' over-threshold step for "near limit") (operator, 2026-11-13) |
| P5 | Project page with tabs and dense lists of pull requests and workflow runs, each with "Synced 2 min ago · Stale" | Dense row height (D14), a stale marker that reuses `degraded` |
| P6 | Navigation groups shown only when their extension is on | The bar's length varies; the bottom group must not depend on a fixed count |

## 2b. Theme authoring and installation

Draft for review, 2026-11-15. This proposal extends the palette model in UI-005, UI-023, UI-024, UI-032 and TOK-011.

- Add **Settings > Themes** beside **Extensions** and **Integrations**. Show the built-in and imported themes. Preview changes before applying them. Keep a reset to Graphite available. Keep the selected theme and the System, Light or Dark choice on the device.
- Give authors a documented JSON template and token reference. A theme contains an identifier, name, author, licence and token schema version. Its values override an allowlist of semantic design tokens. Start with colour roles and light and dark variants. Accept theme files through the same validation for local preview and installation. The file contains typed values only. The client reads no scripts, CSS rules, fonts or remote assets from it.
- Use Graphite values for roles the theme omits. Validate every resolved appearance against the existing contrast rules. Continue to honour high contrast and other system accessibility preferences. Refuse an invalid theme and show which token pairs failed. If a stored theme becomes invalid, use Graphite.
- Give authors a preview of real controls and states on the Specimen page. Include text, focus, selection, status colours, charts and destructive actions. Decide the exact schema, additional token types and public distribution after testing the import and preview flow.

### Theme references

| Software | What the operator or author can do | Idea for Anima |
| --- | --- | --- |
| Obsidian | Browse themes in Appearance. Authors ship a stylesheet and manifest. Users can layer CSS snippets. [Appearance](https://obsidian.md/help/appearance), [Build a theme](https://github.com/obsidianmd/obsidian-developer-docs/blob/main/en/Themes/App%20themes/Build%20a%20theme.md). | Give themes their own Settings section. Use token overrides for small changes. |
| VS Code and Zed | Preview themes in a picker. Override individual roles. VS Code can export the current colours. Zed also offers a theme builder. [VS Code](https://code.visualstudio.com/docs/configure/themes), [Zed](https://zed.dev/docs/themes). | Preview before apply. Let authors start from an existing theme. |
| Blender and KiCad | Blender saves and installs XML theme presets. KiCad packages colour themes through its Plugin and Content Manager. [Blender](https://docs.blender.org/manual/en/4.4/editors/preferences/themes.html), [KiCad](https://dev-docs.kicad.org/en/addons/index.html). | Support a private file before a public gallery. |
| Chrome and Firefox | Browser themes declare colours and image slots in a manifest. [Chrome](https://developer.chrome.com/docs/extensions/mv2/themes), [Firefox](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/manifest.json/theme). | Use a schema with a known list of keys. |
| Home Assistant and JupyterLab | Home Assistant lists public theme variables with light and dark defaults. JupyterLab tells extension authors to reuse shared CSS variables. [Home Assistant](https://contributors.home-assistant.io/marketplace/reference/theme-variables/), [JupyterLab](https://jupyterlab.readthedocs.io/en/stable/developer/css.html). | Document the roles themes can override. Use those roles in extension surfaces. |
| GNOME | Libadwaita exposes system appearance, accent and high contrast to applications. GNOME Shell has a separate User Themes extension. [Libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/styles-and-appearance.html), [Shell themes](https://extensions.gnome.org/extension/19/user-themes/). | Keep accessibility preferences independent of theme selection. |
| KDE Plasma and Hyprland | Plasma lets the operator select which parts of a Global Theme to apply. Hyprland exposes separate controls for borders and decoration in configuration. [Plasma](https://docs.kde.org/stable_kf6/en/plasma-workspace/kcontrol/lookandfeel/), [Hyprland](https://wiki.hypr.land/configuring/core/config-options/). | Keep the palette choice independent of other appearance controls. |
| WordPress, Shopify and Odoo | WordPress has JSON style variations. Shopify and Odoo expose colour palettes in their site editors. [WordPress](https://developer.wordpress.org/themes/global-settings-and-styles/style-variations/), [Shopify](https://help.shopify.com/en/manual/online-store/themes/customizing-themes/theme-editor/color-settings), [Odoo](https://www.odoo.com/documentation/19.0/applications/websites/website/web_design/themes.html). | Test named colours on actual controls and content. |
| Windows Terminal | Named JSON colour schemes can apply to a profile. [Colour schemes](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/color-schemes). | Give each colour role a stable name. |
| Figma, Slack and Grafana | Figma offers System, Light and Dark for its own interface. Slack has personal theme choices. Grafana supports preference defaults at several levels. [Figma](https://help.figma.com/hc/en-us/articles/5576781786647-Change-themes-in-Figma), [Slack](https://slack.com/help/articles/205166337-Change-your-Slack-theme), [Grafana](https://grafana.com/docs/grafana/latest/administration/organization-preferences/). | Distinguish device preferences from shared defaults. |
| Nextcloud and Node-RED | Nextcloud can set branding for the instance. Node-RED packages editor themes as plugins and selects them in server configuration. [Nextcloud](https://docs.nextcloud.com/server/stable/admin_manual/configuration_server/theming.html), [Node-RED](https://nodered.org/docs/api/ui/themes/). | Use a client preference for personal palettes. |

## 3. Phases once approved

| Phase | What | Gate |
|---|---|---|
| A | This document and the mockups; operator decides D1 to D14 | Operator approval |
| B | Tokens: weights, `text-display`, tracking, radius, `text-quiet`, `planned`, chart order; spec text for every approved row | `bun run gates`; design tests |
| C | Fonts and icons: bundle Plex Sans Light/Medium and Plex Mono (pinned in `fonts.lock.json`); replace the Nerd Font icon table with Carbon and Simple Icons; update every icon call site | Gates; a screenshot pass of every page |
| D | Primitives: page header (display title), section head, row list, key-value row, small-caps label, the resolve entrance | Specimen route review |
| E | Shell and pages: sidebar, sign-in, Devices, device page, Live sessions, Settings. The app's `/specimen` route opens with the mockup's Specimen screen, section for section: label and display title, Type, Colour, Icons, Controls, Corners, Motion with a replay (operator, 2026-11-13); the component lanes follow below it | `reviewer-interface` per page; `/specimen` side by side with the mockup's `#specimen`; operator look |
| F | `motion-audit`, screen-reader check, full gates. The motion audit of the client (2026-11-20, on the layout of Phase H) builds its fixes on the branch `ui/motion`: rows, tiles and group titles of the Devices list fade in and out where they stand (Reorder, 5.7.3); the change between List and Grid cross-fades; the loading skeleton takes the geometry of the list of Phase H (MOT-007); a value of the list's usage cross-fades (MOT-008); a bar's fill obeys the Settings choice of reduced motion (MOT-043); a live change of status does not move the rows while the pointer is on the list, and they move to their new places when it leaves. The report is outside the repository, given to the operator; the look in a desktop window is HT-072. The screen-reader check is not started | Operator approves the merge |
| H | The layout of the Devices list (R-278): rows of one height, one form of the usage with its words in the column head, the name on the free width with a short IPv6 address, the reason and the time of a problem under its status, a status with no fill, a quiet "+ VNC". The mockup devices-v2 changes in the same commit. State: built on the branch `ui/devices-list-layout`; the look in a desktop window with real devices is HT-071 | `bun run gates:fast`; pictures of the list and the grid before and after, with a device that is down |
| G | Labels in sentence case (R-279): no label of the client is in capitals or has the wide tracking. The column heads, the day heads and the section labels are `text-sm`, weight 500 and `text-secondary`; the head of a group of rows ("Needs a look 1") has the text colour. The component `QuietLabel` replaces `SmallCaps`. Each mockup loses its capitals in the same commit. State: built on the branch `ui/no-capitals`; the look in a desktop window is HT-073 | `bun run gates:fast`; pictures of the Devices list before and after |
| I | The icons of the Devices list (R-393, R-395): each metric of a row has its icon and its word again; a Pop!_OS mark (Simple Icons) and a mark of Anima OS (our drawing; he chooses one of three candidates), in the text colour (UI-014). The mockup devices-v2 changes in the same commit. State: Not started in this plan; a branch `devices/metric-labels` exists and has no claim. The look in a desktop window is HT-155 | `bun run gates:fast`; pictures of the list and the grid before and after |
| J | Brand marks in their real colours (R-543): each mark of a brand (a program in Hosting, a publisher of a model, an operating system in Devices, the makers of the programs in Code, GitHub) is drawn in its own colours, not in the text colour. The colour mark of Lobe Icons (MIT) where it has the brand, else the colour mark of the Iconify set `logos` (CC0), else the Simple Icons shape in the brand colour of Simple Icons; a mark whose colour is only black or white keeps the text colour, so it shows in both appearances. A colour mark that is under 3:1 on a surface in an appearance sits on a light or dark tile there (UI-014). The Devices list names each distribution of the distro.watch rankings (2026-11-26) by its os-release `ID`, and Anima OS has our own mark `anima:os` (R-543). UI-014 changes in the same commit; the mockups that draw a brand mark change too | `bun run gates`; a screenshot pass of Hosting, Devices and Code in both appearances. State: Built on the branch `ui/brand-colour` (`6e4160236`, 2026-12-01); the screenshot pass waits for HT-226 |

## Settings tasks (operator, 2026-12-02)

The operator asked for separate settings menus, search as in Zed, collapsible lists,
a clear account row and a return from command-line approval. The operator also
asked to edit settings in a file in the user configuration folder. These tasks
serve work-plan priority row 4.1 and SET-004 to SET-006. The implementation must
record the file scope in Section 7 of the specification before it changes code.

| Task | Content | Needs | State |
| --- | --- | --- | --- |
| SET-NAV | Show one settings section at a time, with search, collapsible navigation and device details; correct the account row, make App and tools easy to find, and add a return from command-line approval. Correct the misleading local missing-VNC-server and unsupported-RDP-installer errors; do not change the Linux VNC setup owned by LVS. Update the settings mockup. No new hub API, command or MCP action: this changes access to existing actions (CMD-030) | Nothing | Built in `3b9aa10d7`; client checks passed; Mac stages passed; full Linux gates await the recorded environment prerequisites; HT-228 remains Open |
| SET-FILE | Store local preferences in a documented file in the user configuration folder; validate edits and keep the file and graphical controls consistent. Include notification defaults and retention for explicit hub addresses, using the existing APIs, commands and MCP operations. Local appearance is exempt under CLI plan Section 6. The format and apply behavior are in [the file guide](../procedures/settings-file.md) | Nothing | Built in `3b9aa10d7`; client checks passed; Mac stages passed; full Linux gates await the recorded environment prerequisites; HT-228 remains Open |

## Session end tasks (operator, 2026-12-09)

The operator asked in chat that a remote desktop tab whose connection stops no longer
shows an empty page with only the reason and Reconnect. It must keep the last picture
of the remote display, faded and softened, with the reason and Reconnect over it, as
the desktop of Omarchy dims the content behind a popup. This task serves RA-007 and
RA-088 of the specification.

| Task | Content | Needs | State |
| --- | --- | --- | --- |
| SES-END | When an RDP or VNC tab stops after it showed a picture, keep the last picture of the remote display under the end panel, dimmed with the scrim (MAT-003), with the reason and Reconnect of RA-007 in the middle on a solid card (MAT-008: no material in a session view). The picture is kept only in the memory of the tab, and the next picture replaces it. SSH tabs are out of scope | Nothing | Built on the branch `ui/ses-end-last-frame` (`frame/` in `sessions/view/remote`, the `over` card of `EndedPanel`, the `see` form of `ConnectionPanel`); jsdom tests in `frame/last-frame.test.ts`. The look is HT-378 (Open) |

## 3a. Motion audit tasks (2026-11-23)

The record is `docs/research/motion/client-2026-11-23.md`. Each task obeys reduced motion (MOT-040, MOT-041) and uses only `$lib/motion/` and the tokens. Hosting and Code belong to other sessions now: their rows name the owner, and this plan does not build them.

| Task | Content | Needs | State |
| --- | --- | --- | --- |
| MA-1 | The name of a device in a List row (`DeviceTable`) and in a phone row (`PhoneRows`) travels to the title of its page, as a Grid card does (`sharedItem`, `device-name:<id>`). Back travels it home. Under reduced motion: no travel | Nothing | Built (2026-11-23, branch `ui/ma-1-shared-row-name`): the List row, the phone row and the phone page title carry the key. Measured in Chromium: the name flies from the row to the title in about 600 ms (`spring-move`) at 1280 and 390 px; no copy under reduced motion |
| MA-2 | Settings holds its place while it loads: a late section ("Devices on the link") does not push the sections under it, and the skeleton of Notifications takes the geometry of its rows (MOT-007). Acceptance: CLS under 0.01 at 390 and 1280 px with a 400 ms API delay, in both motion modes | Nothing | Built (2026-11-23, branch `ui/ma-2-settings-holds`): the sections from "Devices on the link" on wait hidden in their places until the link list and the two notification loads answer, 2 s at most. Measured in Chromium with a 400 ms API delay: CLS 0.309 to 0.002 at 1280 px and 0.534 to 0 at 390 px, in both modes. The rest, 0.002, is the side index, which gains the "Devices on the link" entry |
| MA-3 | On a phone the status tally of Devices keeps its line from the first frame, so search and the list do not move 44 px when the devices come; the counts fade in place | Nothing | Built (2026-11-23, branch `ui/ma-3-phone-tally-line`): the tally line has the height of one touch target from the first frame. Measured in Chromium at 390 px with a 400 ms API delay: CLS 0.026 to 0 in both modes. The counts appear in place, with no fade of their own |
| MA-4 | On a phone the skeleton of the device page's detail block takes the height of the loaded block (310 to 511 px today) | Nothing | Built (2026-11-23, branch `ui/ma-4-phone-head-waits`): while the device loads, a phone shows a waiting phone head (`PhoneHeadWaiting`, the rows and heights of `PhoneHead`) and the phone tabs, not the desktop bar. Measured in Chromium at 390 px with a 400 ms API delay: the head is 118 px and the panel starts at 177 px from the first frame to the loaded page (before: 154 px desktop bar, panel 160 to 177 px) |
| MA-5 | Hosting overview: a block moves 20 to 39 px when its data comes. Owner: the Hosting screens (serveros-hosting-ui session); not built by this plan | The owner of Hosting | Not started |
| MA-6 | Code: `ChatHeader` and `ChatColumn` animate `padding-inline-*` with a spring (layout on each frame); use a transform or no animation. Owner: [agent-threads.md](../proposals/agent-threads.md) (the Threads session); not built by this plan | The owner of Code | Not started |
| MA-7 | Apply the answer to OD-MOT-1 | OD-MOT-1 | Not started |
| MA-8 | Roll changed digits in live readings and counts (MOT-008). Keep signed-in pages mounted across navigation, preserve controls and scroll position, and reconcile changed rows (DEV-002, DEV-003, SET-004, HSE-016, PRO-001). | Nothing | Built in `d85188059` |

| Decision | Question | Recommendation |
| --- | --- | --- |
| OD-MOT-1 | Under reduced motion the opacity fades of 150 to 200 ms (`duration-fast`, `duration-base`) stay; only movement and scale stop. Does "reduce" also make the fades instant? | Keep the fades: a short fade moves nothing, and it shows that the content changed (MOT-041) |

## Devices map (D18, 2026-12-14)

The operator approved the integrated preview for implementation on 2026-12-14. This task
extends the Devices list and its [approved mockup](../mockup/devices-v2/index.html).

| Task | Work and acceptance | State |
|---|---|---|
| D18-ATLAS | Put one 3D map behind the desktop Devices page. Enable it on first use. Keep the title, controls, list or grid and Logs stationary while the camera moves. Use one camera for globe, neighborhood and street views. Keep wheel, pinch, drag, zoom buttons and the World reset available. Keep reduced motion and the existing phone layout. | Built in `51c730fb3`. Installed desktop acceptance remains open (HT-435). |
| D18-ATLAS-LOCATIONS | Automatically place devices from their hub Site and Place (PLC-002, PLC-006). Allow a shared Site assignment, local overrides and explicit foreground location updates on the enrolled computer. Offer worldwide OpenFreeMap vector detail with informed opt-in. Keep bundled detail available offline. | Built in `721b09726`. Installed verification remains open. |
| D18-ATLAS-GROUPS | Group nearby devices automatically from their current positions. Keep groups stable across inventory sorting. Allow group names, separating devices and restoring automatic grouping. Keep zoom aggregation independent of membership and avoid overlapping pins at one point. | Built in `61cda8b1b`. |
| D18-ATLAS-REPORTS | Operator request, 2026-12-14. Report the enrolled machine's own position automatically after permission, through authenticated daemon pushes. Store one current fix per device with accuracy and expiry. Share group overrides on the hub, batch edits atomically and refresh other clients. Extend K1, K2 and K8 for these functions only. | Built in `fb9dfe320` under R-883. Installed verification remains open. |
| D18-ATLAS-COVERAGE | Operator instruction 2026-12-14. Complete device placement for unattended and cloud machines, including approximate network location with consent. Support background updates and Windows and Android reporting. Share position and category overrides on the hub. Classify by machine and hosting evidence with a distinct hub role. Offer worldwide detail through a same-origin map route with offline reuse. Extend K1, K2, K7 and K8 as needed for these changes. Reserve installed device validation for nightly. | Built in `b332cfb14` and `07479e945`. Installed validation remains in HT-435. |
| D18-ATLAS-AUTO | Operator instruction 2026-12-15. Default approximate placement for enrolled devices, hub opt-out, precise location optional. Extend K1, K2 and K8. | Built in `41e52776c`. Installed validation remains in HT-435. |
| D18-ATLAS-NODE | Operator request 2026-12-23. Diagnose and repair automatic approximate location reporting for newly enrolled Anima OS nodes under D18-ATLAS-AUTO and K8. Preserve opt-out and manual pins. | Local candidate on `fix/atlas-node` (`70e2c6818`). Isolated lookup and direct transport negotiation. HT-435 installed checks, review and release pending. |
| D18-ATLAS-RESOLVE | Operator instruction 2026-12-17. Extend K1, K2 and K8. Resolve measured, verified cloud, trusted physical network, site and approximate reports. Keep pins separate. Show capability, consent, accuracy and last known positions. Test withdrawal, movement, upgrades and confined AnimaOS nodes. | Built on `feat/atlas-resolution` in anima.ing (`774a49b11`) and anima-cloud (`1b59f310d`). Implemented automatic previews, native and cloud reports, corroborated network evidence, retention and atomic pin removal. The full CI gates, 14 changed-path gates and 18 Atlas browser tests passed. ROL-070 remains advisory. The old migrator refuses newer history. HT-435 installed qualification, merge and release approval remain open. Keep existing pins until verified and approved. |
| D18-ATLAS-DENSITY | Operator instruction 2026-12-15. Make cards and rows compact over the globe and keep the standard inventory when the map is off. | Built in `e16ebcd07`. |
| D18-ATLAS-CENTRE | Operator instruction 2026-12-23. Give the globe the page: one panel holds the title, filters and inventory, the map tools and Logs float over the map, and the world view faces the devices. Layout only, the colours stay. The phone layout does not change. | Built on `design/devices-screen`, not merged. |

Build D18-ATLAS in this order.

1. Keep the existing Devices read and enrolled-link identity. Mark the matching device as
   This Mac or This computer. Type coordinates or pick a point to save a named
   pin on the hub. A device with no position stays in the inventory.
2. Add the map layer and location controls to the existing route. Aggregate nearby positions
   on the globe. Show the status counts that exist and include state names in the spoken
   label. Open a group at neighborhood scale and split it into sites. Selecting a site moves
   the camera. Filtering the inventory to that site is a separate action.
3. Bundle Natural Earth world geometry and attributable OpenStreetMap regional and street
   geometry for the Bay Area and Hong Kong. Reveal the detail in stages, including street
   names and raised buildings. The same inventory must work when 3D rendering is unavailable.
4. Update the Devices mockup. Check the default, list and grid, position storage, status
   counts, camera drill-down and return, and stationary inventory in automated checks. Record
   native trackpad, WebView and reduced-motion checks in the human test register.

### Automatic device groups

Use a stable device ID order and a 50 m radius around each group anchor. Recompute from
current positions when devices move. At smaller scales combine pins for display only.
Locations lists the individual groups even at identical coordinates. Edit groups saves
exceptions on the hub in a single transaction. Clients refresh on focus and every 15 seconds while visible. A common name groups machines within 1 km of the
anchor so a travelling machine still appears in its actual region. Keep separate opts
out. Use automatic removes the exception. These controls never change a network site.

### Location sources and coverage

D18-ATLAS-LOCATIONS extends the original offline build. Read the existing Places and
site memberships on open and window focus. Use the coordinates of the top-level place.
D18-ATLAS-REPORTS adds the enrolled machine’s own report. Use the shared manual pin, a measured location, the shared site, then an approximate region, in that order.
The hub stores one observation per device and drops it after five minutes. A withdrawal
clears the coordinates, retaining the time until expiry to reject older submissions.
The daemon token binds the observation to its enrolled device. An unchanged batch
without a location leaves the previous observation to expire.

On Mac, Windows or Linux allow system location in Set location. While signed in,
the app samples every minute across screens and hands reports to the local daemon.
On iOS and Android enable sharing from Devices. A visible native session can continue
in the background while the system permits. Disable sharing to send a withdrawal.

On Unix, ANIMA_LOCATION_GPSD=1 enables gpsd over loopback port 2947. For an
unattended daemon, ANIMA_LOCATION_CLOUD=1 reads known region names from cloud-init
and environment hints. ANIMA_LOCATION_NETWORK=1 or the desktop background checkbox
also permits an HTTPS lookup of the public egress address via IP Guide when no known
region is available. The estimate refreshes every three minutes. VPNs can move the
estimate. Regional estimates never establish co-location automatically. A measured
fix takes priority. Without a usable source, pin or site the device stays unmapped.

The hub role is separate from cloud server, local server, workstation or mobile.
Hardware, OS, tags and report source suggest the category. Set location allows
category changes with or without a pin. Use `anima device placement ID --category
server --name Lab --latitude 53.35 --longitude -6.26` for a complete replacement.
Omitted fields return to automatic. Personal positions remain outside MCP.

Use `anima device map` with a personal login to read the shared state. Use
`anima device group ID... --name NAME` to group, `--separate` to split or omit both
to reset. The MCP tool `anima_device_group` edits groups without reading positions.
Creating a shared place (100 m radius)
and assigning a site are separate explicit hub writes. Neither changes the device network.

Desktop and browser users can opt into worldwide detail. OpenFreeMap sees the
requested tiles and the desktop IP or the IP of the browser's hub. The browser uses
a same-origin authenticated relay. The local cache keeps up to 512 tiles or 64 MiB
where storage is available. Turning detail off removes the cache. Unvisited offline
areas have bundled detail only. Building geometry depends on OpenStreetMap coverage.

## Four client screens and Device Storage

Version 1.0, 2026-12-16. The operator approved implementation of the four screens and Storage. The review used `dev` at `6599566ca`
and the second interactive workspace study, including the corrected Projects entry.
This section owns the layout and delivery order. The [design specification](../spec/design-spec.md),
[Projects and Builds plan](projects-and-builds-plan.md) and
[Hosting plan](hosted-applications-plan.md) own the behaviour and permissions of the functions.

The four screens are device detail, Projects, Builds and Logs. Storage belongs to
device detail. Leave the Devices globe, Hosting pages, global navigation and release
automation unchanged. Use the current app shell, type, colours, icons and Logs drawer.
The study's comparison switch, sample readings, simulated actions and preview navigation
are for design review only.

### Delivery order

Each row is a separate unit of work. Start with WS-01. Then take the device and Logs
path and the Projects and Builds path independently. A dependent row can use a fixture
in a test. Release it only with its real data source and the stated fallback.

| Task | Result | Depends on | State | Commit |
| --- | --- | --- | --- | --- |
| WS-01 | Record the four reference screens and navigation paths. Test the existing shell at desktop and narrow widths. | Layout review | Client built | `c456cdc20` |
| WS-02 | Device Overview with aligned charts, health, check history and interval selection. | WS-01 | Client built | `c456cdc20` |
| WS-03 | Storage by drive and mount, with a treemap, accessible table and Docker breakdown. | WS-02 | Client built | `c456cdc20` |
| WS-04 | Attribute usage to specific folders and to Docker on a particular mount. | WS-03, MET-037 prerequisites and verified mount evidence | Built | `382b1911d` |
| WS-05 | Full Logs view with filters, timeline, event details, live follow and export of the selection. | WS-01 | Filtered export built | `382b1911d` |
| WS-06 | Complete interval counts, incident drill-down from device charts and return to the original selection. | WS-02, WS-05, interval reads | Reads wired | `f6c67b3d8` |
| WS-07 | Project activity counts and grid-first browsing with restore on return. | WS-01, daily counts | Built | `382b1911d` |
| WS-08 | Open a project's full Git history from its card. Draw the parent graph and preserve the other project tabs. | WS-07 | Client built | `c456cdc20` |
| WS-09 | Inspect changed files and bounded diffs. Link commits to verified build records. | WS-08, commit detail and build identity reads | Built | `382b1911d` |
| WS-10 | Release list, platform stages and selected job output. Share applicable parts with project builds. | WS-01, check A4 before implementation | Client built | `c456cdc20` |
| WS-11 | Join both navigation paths and qualify the four screens together. | WS-02 through WS-10, or record each outstanding dependency explicitly | Nightly pending | `c456cdc20` |

### Implementation evidence, 2026-12-16

[Reference screens](../mockup/client-workspaces/index.html). R-894
resolves OD-W65. See HT-447 for native qualification.

- WS-04 uses the [K8 storage observation](../../contracts/daemon-push.md#optional-storage-observation-met-037-ws-04).
  The default is automatic discovery. Use Edit folders in Storage to choose a subset,
  pause or restore automatic measurement on the hub (R-892).
  Browse folders lists directories from the online daemon. Adding a subfolder
  replaces its selected ancestor and vice versa to avoid double counting.
  Pause retains the selected folders. Resume restores the previous mode. The hub
  keeps labels for offline editing. Browse needs an online daemon.
  Save selection applies the checked IDs. No local setup is needed (R-891-browser).
  `anima device storage-folders DEVICE_ID` takes folder IDs from the metrics read,
  `--off` or `--automatic`. The Storage panel refreshes the report once per minute. Only measured folders on the
  selected mount count toward used space. Docker figures stay separate. Read it with
  `anima device metrics DEVICE --json` or `anima_device_metrics`.
- WS-06 uses the same filters for the stored event bins and the list, with an exclusive
  end time. The chart link opens a ten-minute window. Live counts refresh every 15 seconds.
  CSV follows every page with the same filters and a fixed end time. Use `anima event list --since START --until END --timeline`
  or set `timeline` in `anima_events_search`.
- WS-07 batches four visible repositories at a time. The hub follows a pinned head
  through all pages from the last 28 UTC days. Stale data, a missing page or a page
  without progress marks the result partial. Use `anima repo commits REPO --activity`
  or set `activity` in `anima_commits_list`. The old hub preview remains page-limited.
- WS-09 reads file changes only for the selected SHA. It verifies the SHA in the reply,
  applies the file access rule and redacts patches before clipping them. Up to 30 files,
  8 KiB per patch and 64 KiB total. Binary and unavailable patches keep the forge link.
  Use `anima repo commits REPO --ref SHA --diff`. MCP cannot read file contents.
  The build link checks project ID, full repository name and full SHA against all
  pages of project jobs. Desktop component tests cover the release selector and output.

### First check the data

Check [the hub schema](../../contracts/schema.graphql) again before starting each row.
Start the missing reads during WS-01. For each new function, record the contract change
with its owner and obtain the required ruling before changing a frozen contract. Follow
CMD-030 in order through hub API, command, MCP where permitted, then client. Keep current
permissions and redaction. Layout work that uses existing reads can proceed separately.

| Use | Current evidence | Required work or fallback |
| --- | --- | --- |
| Resource history | `Device.metrics` supplies labelled series. This schema lists HOUR, DAY and WEEK. | Use recorded timestamps and units. Show longer ranges only when served. A missing sample remains missing. |
| Disk space | `Storage.report` gives measured folder sizes and an optional Docker mount. | Never add Docker totals to physical use. Keep unknown or overlapping folders out of the breakdown. |
| Card activity | `CommitConnection.activity` supplies UTC dates, counts and a partial flag. | A partial read cannot establish zero activity. |
| Git graph and files | `Commit.parents` and `Commit.diff` provide graph edges and selected changes. | Keep the forge link for omitted excerpts. |
| Build state | Release jobs and project work jobs have different identities. `BuildJob` exposes stage timestamps. `attempts` counts leases that ended without a report. | Read actual stage times and preserve unknowns. Verify repository, full commit and target before linking. Do not derive an attempt number from the lease count. |
| Time intervals | `EventConnection.timeline` aggregates the filtered interval independently of paging. | Label loaded-only coverage when counts are unavailable. |

### WS-01 and WS-11. Shell and navigation

- Use the current routes and update their mockups and comparison records with the
  layout changes (PLN-019). Start from [the mockup index](../mockup/README.md).
  Keep the existing lists, commands, shortcuts, deep links and permission checks.
- Give the main content the available width. Put the selected item's details alongside it
  when both fit. Let long lists and long output scroll independently. On a narrow screen,
  open details in a separate view with a Back action. Restore focus to the originating item.
  Preserve the current phone navigation. Let actual content width determine the switch.
- Save selection by stable ID. Restore filters, sort order, chart interval and scroll position
  on Back. Keep private search text, event messages and file contents out of URLs. Ignore
  late responses after switching selection or hub. Handle empty, loading, stale, disconnected,
  unsupported, permission denied and removed items without clearing unrelated content.
- Check the layout at 1512 × 900, 1280 × 800, 1024 × 800, 820 and 430 px wide.
  Repeat with the navigation expanded, Logs open, long labels, both themes, larger text,
  keyboard only and reduced motion. No selected row, critical action or chart label may
  sit under the Logs drawer. Charts have text or table equivalents.

### WS-02 to WS-04. Device Overview and Storage

Start in `apps/client/src/lib/metrics`, its `storage` folder and the device detail route.
Keep connection actions, checks, containers, sessions, Logs and settings available.

1. Align CPU, memory, GPU and disk activity on one time axis. Keep GPU and drive
   labels. Retain the other metric choices. Respect MET-003, MET-009, MET-025 and
   MET-028. Hover or use the keyboard to compare readings. Pin a time, clear it or
   change the range. Use the same instant across charts with different sample rates.
   Show the gap when there is no valid reading. Use the existing colour tokens (D11).
2. Show health, availability and recent check transitions with their own periods.
   Select a failing check to open its history. Open Logs with the device ID and
   selected time interval. Use an actual outage record for duration when available.
   A nearby event alone does not establish a cause.
3. Keep the Storage summary and per-drive rows after Metrics (MET-026 to MET-031).
   Open the full Storage panel from there. Show drive and mount selection, capacity,
   used and free space, and the last reading. For a mount without a known drive, use
   the mount path. Distinguish unmounted, stale, unavailable and genuinely empty.
   Never add usage across mounts that might share a file system.
4. Reuse the Hosting Storage interaction. A treemap tile and its table row select
   the same item. Show bytes, share, path when available and a breadcrumb back.
   Use measured bytes for area. Keep small items reachable in the table. If only
   used and free space are known, draw those two regions. For incomplete coverage,
   mark the remaining used space as unclassified. Never invent a Models or Projects total.
5. Drill into Docker images, containers, local volumes, consumers and build cache via
   the existing read (HOST-020). Show Docker's reported totals separately from physical
   file system use. Do not count shared layers twice or add children to their parent.
   Show estimates separately from free space. An unused volume can contain data.
   Exclude volumes from the cleanup estimate. Review remains read-only on this screen.
6. For WS-04 use MET-037's discovered folders, hub selection, limits and sampling schedule.
   Keep the measurements off the metrics sampling path. Do not accept an arbitrary path
   from the hub. Keep incomplete, nested, cross-mount or ambiguous measurements outside
   the area calculation. Only attach Docker to a mount when evidence supports it.

Pass when switching drives during a refresh cannot mix their readings, the table
reconciles to each measured capacity within rounding, and a machine without Docker
still has a useful Storage view. Cover Linux drives, macOS mounts, Windows daemon
readings, a monitor-only device, multiple GPUs and a disconnected device.

### WS-05 and WS-06. Logs

Use `apps/client/src/lib/events` and its existing panel feed for the page, drawer and
device tab (LOG-009 to LOG-011). Keep one subscription per active feed.

1. Show a severity histogram above the filtered event list and the selected event
   beside it. Support the hour, day and week ranges, source, device, severity and text.
   Give dragging a keyboard alternative. Clearing the interval keeps the other filters.
2. Use half-open UTC intervals and local labels with a time zone. Use stable event
   IDs to join pages and live entries. Preserve Live, Paused, the new-event count,
   search shortcut and a reader's scroll position. Reconnect across a page boundary
   without duplicates. Freeze a selected interval while new events arrive.
3. Show nearby events for the same device. Use explicit check identity and recorded
   transitions for an incident. Keep other events labelled as nearby. Arrow keys move
   between events while the list has focus. Return to the pinned device interval.
4. Export only the authorized, redacted selection. State its time range and coverage.
   Quote CSV fields, neutralize spreadsheet formulas and handle multiline messages.
   Keep job output separate from the system event log.

Pass when bucket counts reconcile with the filtered pages for a fixed interval, including
equal timestamps, a daylight saving change, delayed arrivals, reconnects and a device
with no events. Check the exact scope of the export against those same event IDs.

### WS-07 to WS-09. Projects

Use `apps/client/src/lib/projects`, its `history` and `detail` folders, and
`/projects/[slug]`. Preserve the extension switch, groups, selection, sorting, filters,
left-out repositories and confirmation of discovered resources (PRO-004).

1. Open Projects in **Grid** on first use. Keep List available. Each card has a
   28-day Git activity graph, total, repository name, language and deployment state.
   Use real daily counts for both the card and inspector. Count unique full SHAs per
   repository on the default branch, by committed date, in 28 labelled UTC days
   including today. Identify the included repositories on multi-repository projects.
   Exclude left-out repositories. Mark today as partial. Distinguish zero, unavailable
   and incomplete days. Cache by hub, access scope, repository, ref and window.
2. Clicking the card or pressing Enter opens **that project's full Git log**. Use
   the existing History tab route with an explicit tab selection. Keep Overview,
   Work and Code links. Choose a repository within a multi-repository project.
   Keep each repository's graph separate. Back restores the grid or list, its
   filters, scroll and keyboard focus, including after a return from Builds.
3. Page history by ref. Carry parent lanes across page boundaries, merge by full SHA
   and show an unresolved edge until its parent loads. Support author, message and
   SHA search with clear coverage. A default-branch read cannot be labelled all branches.
   Use a verified union of refs for that option or show the selected ref only.
   Avoid fetching checks per commit or walking each repository on grid load.
4. Inspect changed files, additions, deletions and on-demand diff excerpts by
   repository, SHA and parent. Specify the parent for merges. Respect access changes,
   binary files, truncation and forge rate limits. Link to an associated build only
   when its identity is verified. Return to the same commit.

Pass with a 152-commit example across pages, two branches with a merge, a repository
with no commits and two repositories with matching short SHAs. Verify the 28-day
total against that window alone. Changing the search or branch cancels stale results.

### WS-10. Builds

Check A4 in the Projects and Builds plan before starting. It schedules removal of
the desktop builder and standalone view after the replacement release path works.
Build the target progress and output views as reusable components. Use them in the
current desktop route while BLD-080 applies. When A4 takes effect, retain the
project-level workflow and follow its routing. Do not create a second release system.

1. In `apps/client/src/lib/builds/view`, keep the newest release first and its earlier
   attempts accessible. Place the release list beside the selected targets. Show Claim,
   Build, Upload and Publish only where those states exist. Read available stage times
   from the job. Distinguish skipped, queued, no compatible builder, failed, cancelled,
   in progress and published. Keep the failure visible when another target is building.
2. Selecting a target opens its log. Preserve line sequence, redaction, live follow
   and pause on scroll (BLD-081). Resume after reconnect. Allow search, an errors-only
   filter and download of the redacted log with coverage indicated. Clear the previous
   subscription before changing jobs. Provide a link to the related project when known.
3. Keep New release and cancellation behind the existing capability checks, validation
   and confirmation. Retain version and target rules, the full main commit and audit
   trail (BLD-001 to BLD-003, BLD-082). The mockup's simulated completion and retry
   do not authorize writes. Use only a supported retry for that job type. Otherwise
   show the failure and the permitted recovery path. Never resubmit a released target.
4. In `apps/client/src/lib/projects/builds`, use project job records and their own
   placement, state and authorization. Map only fields that have the same meaning.
   Never infer an Anima desktop release from a project name or short SHA.

Pass with mixed Linux, macOS and Windows results, a missing builder, a cancelled
target and log replay during selection changes. Verify that opening a commit, viewing
a log and returning cannot start a build. Use synthetic builders for these checks.

### Completion evidence

- For each row, add unit tests for its data rules and run the affected client checks.
  Test new reads with the hub and exercise the matching command and MCP surfaces where
  applicable. Include old-hub responses and denied reads. Record query counts for
  a large project grid, a long history and a busy log. Bound rendering and fetching
  by the visible page. Do not load patches, checks or directory scans for every card.
- Run Chromium and WebKit acceptance tests with the synthetic hub. Capture the grid,
  selected commit, failed target, pinned charts, drive, Docker detail and incident.
  Test both full paths from their starting screen and back with filters in place.
  Require the repository gates and attach evidence to each task as it lands.
- Roll out one screen at a time. Keep the existing read or table usable when a new
  capability is absent. Back out a screen independently without changing data or
  cancelling jobs. Record native checks in [human testing](../need-human-testing.md)
  for the nightly build, including real drive identity, keyboard and trackpad input,
  reconnects and long-running job output. Keep unfinished rows open until verified.

## 4. Risks

- **OpenDyslexic.** It has two weights. The light display title and the medium labels must still
  read as a hierarchy in it; Phase D tests every layout in both faces (UI-019 stays).
- **Hairline rows on light.** Thin lines carry the grouping; `border-subtle` must still separate
  rows in the light appearance and under `prefers-contrast: more` (`border-strong`).
- **Icon swap size.** Every icon call site changes in one lane; the name table keeps it mechanical.
- **Light display weight at small sizes.** 200 is only for the page title (2.25 rem and up).

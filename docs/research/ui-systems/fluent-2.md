# Fluent 2

## What it is
Microsoft's design system, with guidance on [fluent2.microsoft.design](https://fluent2.microsoft.design/) and Figma kits. Its web code is Fluent UI React v9 (`@fluentui/react-components` 9.75.3, [npm](https://registry.npmjs.org/@fluentui/react-components/latest)), styled with Griffel (CSS-in-JS). Source values here are from `master` at 5c5f859 (2026-12-21). It looks like compact Office: white and grey layers, one blue, 4px corners, soft two-part shadows.

## Theming
- Two layers: global tokens hold raw values; alias tokens name their purpose ([tokens](https://fluent2.microsoft.design/design-tokens)).
- A theme is one flat object. `createLightTheme(brand)` and `createDarkTheme(brand)` build it from a 16-step brand ramp (10 to 160) ([source](https://github.com/microsoft/fluentui/tree/master/packages/tokens/src)).
- `FluentProvider` writes every token as a CSS custom property on a class, so subtrees can be re-themed ([source](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-provider/library/src/components/FluentProvider/createCSSRuleFromTheme.ts)).
- Shipped: web light and dark; Teams light, dark and high contrast, plus two V21 variants ([themes](https://github.com/microsoft/fluentui/blob/master/packages/tokens/src/themes/index.ts)). Web components also carry `forced-colors` rules.
- A custom theme is a new brand ramp. Switching means passing another theme object.

## Tokens
Web theme, from [alias files](https://github.com/microsoft/fluentui/tree/master/packages/tokens/src/alias). Some source comments quote older brand hex; these follow [brandColors.ts](https://github.com/microsoft/fluentui/blob/master/packages/tokens/src/global/brandColors.ts).

| Token | Light | Dark |
|---|---|---|
| colorNeutralBackground1 | #ffffff | #292929 |
| colorNeutralBackground2 / 3 | #fafafa / #f5f5f5 | #1f1f1f / #141414 |
| Background1 Hover / Pressed / Selected | #f5f5f5 / #e0e0e0 / #ebebeb | #3d3d3d / #1f1f1f / #383838 |
| colorNeutralForeground1 / 2 / 3 | #242424 / #424242 / #616161 | #ffffff / #d6d6d6 / #adadad |
| colorNeutralStroke1 / 2 | #d1d1d1 / #e0e0e0 | #666666 / #525252 |
| colorNeutralStrokeAccessible | #616161 | #adadad |
| colorBrandBackground | #0f6cbd | #115ea3 |
| colorBrandForeground1 | #0f6cbd | #479ef5 |
| colorStrokeFocus2 | #000000 | #ffffff |
| colorStatusSuccessForeground1 | #0e700e | #54b054 |
| colorStatusWarningForeground1 | #bc4b09 | #faa06b |
| colorStatusDangerForeground1 | #b10e1c | #dc626d |

Status names map to shared hues: success is green, warning orange, danger cranberry ([mapping](https://github.com/microsoft/fluentui/blob/master/packages/tokens/src/statusColorMapping.ts)). The neutrals are pure grey.

## Type, shape and density
- Faces: Segoe UI (web), Segoe UI Variable (Windows), San Francisco (Apple), Roboto (Android). Web ramp (size/line): 10/14, 12/16, 14/20 body, 16/22, 20/28, 24/32, 28/36, 32/40, 40/52, 68/92 ([fonts.ts](https://github.com/microsoft/fluentui/blob/master/packages/tokens/src/global/fonts.ts)). The site lists 20/26 for Subtitle 1; code says 20/28. iOS body is 17/22, Android 16/24 ([typography](https://fluent2.microsoft.design/typography)).
- Spacing: 2, 4, 6, 8, 10, 12, 16, 20, 24, 32px.
- Radius in code: 2, 4, 6, 8, 12px and up; strokes 1 to 4px. The [shapes page](https://fluent2.microsoft.design/shapes) differs (Large 8, X-Large 12): 4px default, 2px under 32px, none at screen edges.
- Heights: inputs 24/32/40; buttons work out to the same from padding, line and border; table rows 24/34/44 ([table source](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-table/library/src/components/TableCell/useTableCellStyles.styles.ts)).
- Phone: touch targets 44 (iOS, web), 48 (Android) ([layout](https://fluent2.microsoft.design/layout)).
- Elevation: shadow 2, 4, 8, 16, 28, 64, each an ambient plus a key layer; ambient/key alpha .12/.14 light, .24/.28 dark ([source](https://github.com/microsoft/fluentui/blob/master/packages/tokens/src/utils/shadows.ts)).

## Motion
Durations 50, 100, 150, 200, 250, 300, 400, 500ms; named accelerate, decelerate and ease curves ([source](https://github.com/microsoft/fluentui/tree/master/packages/tokens/src/global)). Buttons transition colour in 100ms. Under reduced motion the motion library defaults to 1ms unless an animation supplies its own alternative ([source](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-motion/library/src/hooks/useAnimateAtoms.ts)).

## Components
The site lists 47 web components: 26 for React and Web Components, 21 React only ([list](https://fluent2.microsoft.design/components/web/react/)). Relevant here: Drawer, Nav, Tree, List, Toolbar, Message bar, Toast, Skeleton, Persona, Popover. Table and DataGrid code is in the [repository](https://github.com/microsoft/fluentui/tree/master/packages/react-components/react-table).

## What makes it recognisable
- The input focus line: a 2px brand underline growing inside a 1px box ([source](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-input/library/src/components/Input/useInputStyles.styles.ts)).
- Stepped neutral backgrounds with a subtle (transparent until hovered) control style.

## Worth taking
1. **Numbered surfaces with full state sets.** Define surface-1 to 3, each with hover, pressed and selected in both themes. Replaces ad hoc hover mixing, especially between panes. Note dark hover lightens while pressed darkens.
2. **Two border roles.** Faint strokes for dividers, a separate `stroke-accessible` for edges that must be seen (inputs, checkboxes). A quiet ruled table can stay faint without losing controls.
3. **Three row densities** (24/34/44) as one attribute: 24 for control-room panes, 34 for the desktop table, 44 on phone. Row actions appear on hover or focus-within ([row source](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-table/library/src/components/TableRow/useTableRowStyles.styles.ts)); on phone they must stay visible.
4. **Status token set per meaning:** background, foreground, border, each per theme, aliased to a hue. An attention-first page can tint its one block from these without new colours.
5. **Two-colour focus tokens** (inner and outer) plus `forced-colors` rules per component, so focus stays visible on accent fills and over remote-screen content.

## Avoid
- The alias list's size: hundreds of tokens, inverted and brand variants included. Keep a few dozen.
- Pure neutral greys and Segoe; both would erase a cool-grey Plex identity.
- Treating the site as the spec: radius and type values disagree with code.

## Licence
`fluentui` code is [MIT](https://github.com/microsoft/fluentui/blob/master/LICENSE): copying is allowed with the copyright and licence notice. Fonts and icons referenced by Fluent UI React are under separate [asset terms](https://aka.ms/fluentui-assets-license): Segoe and Office/Fabric icons are only for apps that work with Microsoft services. Do not use them. [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) is a separate MIT repository. Microsoft's trademarks are not covered.

## Not found
- A density mode or setting; only per-component sizes.
- An end-user theme picker.
- A dated release note for the design guidance (`/whats-new` returns 404).
- Control heights for native platforms. Figma kits were not opened.
- Rendered heights were not measured.

## Sources
- https://fluent2.microsoft.design/ pages: design-tokens, color, typography, layout, shapes, elevation, material, motion, components/web/react
- https://github.com/microsoft/fluentui (packages/tokens, packages/react-components)
- https://github.com/microsoft/fluentui-system-icons
- https://registry.npmjs.org/@fluentui/react-components/latest
- https://aka.ms/fluentui-assets-license

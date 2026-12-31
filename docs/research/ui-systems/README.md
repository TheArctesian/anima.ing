# How 40 libraries, design systems and competitors theme their interfaces

Researched 2026-12-23, one agent for each system. Checkers opened the sources of 199 key facts: 196 held, and 3 were corrected in the pages below. Other statements were not checked a second time. Values of closed products are often not public; each page lists what was not found.

## What repeats across them

1. **Derive the theme from a few inputs.** Linear, Warp, the Codex app and Ant Design build surfaces, borders and secondary text from a base, an ink, an accent and a contrast level.
2. **Give each status a fill, a text colour and a tint, for each mode.** Komodo uses one value for both modes, and its yellow is about 2:1 on white. Libraries such as shadcn/ui have no warning or success token at all.
3. **Leave healthy things uncoloured.** Dokploy's next version, Beszel's lesson and Home Assistant's quiet and loud tones point the same way. This answers notes D2 and D3.
4. **State is a word and a shape, never only a dot.** Carbon, Geist and Warp do this; Portainer, NetBird and RustDesk do not.
5. **Density is one switch, apart from light and dark.** Carbon, Ant Design, Primer and React Aria drive it from a control height. Touch enlarges the hit area, not the drawing.
6. **Borders are ink at low strength,** so one token works on every surface (Radix, Codex, shadcn/ui).
7. **Chrome is dimmer than the work.** Linear and Tailscale step the navigation back and remove lines before adding them.
8. **An approval is an object with a consequence.** Bits UI, Conductor and T3 Code name the action, the target and the next step, and rank waiting items first.
9. **A silent machine is not at zero.** Komodo and Netdata mark missing data as missing.
10. **A terminal may keep its own theme** inside a light window (Carbon, UniFi, Termius).

## What to avoid

Glass over dense content, status shown only by a dot, large corners and 50 px rows in a dense tool, text under 12 px, two token systems side by side, and a green accent that also means healthy.

## Licences

Ideas are free to use; code and token files are not always. NetBird, Grafana, Warp and RustDesk are AGPL; Netdata, Komodo and Unraid are GPL; Umbrel is non-commercial. Linear, UniFi, Termius, Conductor, the Codex app and LM Studio are proprietary. Read the page of a system before copying anything from it.

## The systems

| System | Kind | What makes it recognisable |
|---|---|---|
| [shadcn/ui](shadcn-ui.md) | component library | Grey neutrals with near-black primary buttons, colour kept for destructive and charts; surfaces edged by a faint foreground ring, with medium-weight small text. |
| [shadcn-svelte](shadcn-svelte.md) | component library | Flat greyscale with near-black primary buttons and hairline borders, plus owned source whose geometry can be swapped by style. |
| [Bits UI and Melt UI](bits-ui.md) | component library | Attribute-driven styling with no visual identity, plus (new, experimental) agent safety declared in markup through data-agent-confirm, -secret and -hidden. |
| [Skeleton](skeleton.md) | component library | Mode-paired shade names such as surface-200-800 used everywhere, and whole-look swapping by one data-theme attribute, down to type and corner shape. |
| [Base UI](base-ui.md) | component library | The library has no look; the demos are square monochrome with inverted highlight and a hard offset shadow. |
| [Radix Primitives, Themes and Colors](radix.md) | component library | A 12-step colour scale where each step number means a job, and hairline alpha-ring surfaces that sit correctly on any background. |
| [React Aria and Adobe Spectrum 2](react-aria.md) | component library | Pill buttons beside generously rounded surfaces on pure neutral greys, and one scale factor that enlarges the whole interface for touch. |
| [Ark UI and Zag (has a Svelte version)](ark-ui.md) | component library | The data-scope/data-part anatomy and complete separation of behaviour from appearance; it has no visual identity of its own. |
| [Mantine](mantine.md) | component library | The variant-by-colour grid (filled, light, outline and more for any 10-step ramp) and uppercase bold pill badges with a dot variant. |
| [HeroUI](heroui.md) | component library | Very round controls on flat near-neutral surfaces separated by faint shadow rings, with variants named by intent (primary, secondary, tertiary, danger) and one primary per context. |
| [MUI](mui.md) | component library | The touch ripple, and elevated Paper with uppercase medium-weight buttons on 4px corners. |
| [Ant Design](ant-design.md) | component library | Blue primary with pale blue selection and roomy pale-header tables; the same 32 px control height and 14/22 text everywhere, all derived from a few seeds by formula. |
| [Chakra UI](chakra-ui.md) | component library | A single colorPalette prop recolours any component, and components share one variant vocabulary (solid, subtle, surface, outline, ghost, plain). |
| [Vercel Geist](geist.md) | company design system | Each colour step number means the same job in every scale. Black-and-white restraint, with colour only for state, action or data and always with a second cue. |
| [GitHub Primer](primer.md) | company design system | Flat bordered boxes and ruled tables with shadow mostly kept for floating layers, and a fixed colour grammar: blue for links and focus, green for the primary action, purple for done. |
| [IBM Carbon](carbon.md) | company design system | Square controls with IBM Plex and a strong blue on neutral gray, plus depth from named surface layers that alternate (light) or step lighter (dark). |
| [Linear](linear.md) | company design system | Navigation chrome is dimmer than the work, with structure from small surface steps and faint borders. One generator builds every theme from base, accent and contrast. |
| [Microsoft Fluent 2](fluent-2.md) | company design system | The input focus line, a 2px brand underline growing inside a 1px box; and stepped neutral surfaces with subtle controls that are transparent until hovered. |
| [Google Material 3 and Material 3 Expressive](material-3.md) | company design system | Large shapes that change on interaction with bouncy springs, and a whole palette tinted from one computed source colour. |
| [Apple Human Interface Guidelines and Liquid Glass](apple-hig.md) | company design system | Two layers, with floating glass for controls and navigation over plain content. Mostly monochrome chrome, with accent filling only the one prominent action. |
| [Tailscale (admin console and apps)](tailscale.md) | competitor product | Warm greys against a single periwinkle accent, and machine facts (name, IPv4, IPv6, full domain) made to be copied. |
| [NetBird (dashboard)](netbird.md) | competitor product | Orange on blue-grey near-black with roomy ruled tables and uppercase headers, plus the Control Center node graph of access. |
| [Ubiquiti UniFi (Network and Site Manager)](unifi.md) | competitor product | One bright blue over a single-hue cool grey ramp with dense 13px UI. White layers separated by shadow in light, lightness steps in dark. |
| [Portainer](portainer.md) | competitor product | An always-dark graphite sidebar that collapses to icons with tooltips. Rounded table cards with search, bulk actions and column settings in the header. |
| [Coolify](coolify.md) | competitor product | The card-and-well (tinted outer box with title, inset content panel), and tactile buttons and sidebar icon tiles with a 2px bottom edge on a purple-black sidebar in default dark. |
| [Dokploy](dokploy.md) | competitor product | Released: stock shadcn. Canary: stark monochrome black/white with hairlines, tiny status dots and uppercase micro-labels. |
| [Komodo](komodo.md) | competitor product | An entity header band tinted by the resource's state with a large same-coloured icon, and upper-case state pills on a faint tint of their own colour over monochrome bordered boxes. |
| [Beszel](beszel.md) | competitor product | Rounded cards under a floating bordered nav bar, and a systems table where each metric is a number beside a short green, yellow or red bar. |
| [Netdata (Cloud and agent dashboard)](netdata.md) | competitor product | Charts with an anomaly-rate ribbon and header menus (Nodes, Instances, Dimensions, Labels) that filter, regroup and show each item's contribution and anomaly rate, set in green-tinted neutrals. |
| [Grafana (and its Saga design system)](grafana.md) | competitor product | Titled, bordered panels tiled on a darker canvas, with orange marking brand and selection. |
| [Home Assistant](home-assistant.md) | competitor product | Tile and card grid with round state icons whose colour carries meaning, over flat grey with a bright blue primary and user-made themes. |
| [Unraid](unraid.md) | competitor product | Orange-to-red gradient on buttons and logo with spaced uppercase labels. A strong header band, inverted against the page in white and black themes, with optional user banner and custom colours |
| [Umbrel (umbrelOS)](umbrel.md) | competitor product | A photographic wallpaper showing through glass surfaces, with the accent taken from it, and a macOS-like dock and home grid with pill controls. |
| [Termius](termius.md) | competitor product | The terminal's colour theme spreads into the surrounding interface, so a session reads as one surface and a host can be told by colour. Browser-style tabs and tiles with coloured OS badges frame it. |
| [Warp](warp.md) | competitor product | The whole interface is derived from background, foreground and accent, so any terminal palette restyles it; commands and output are grouped into blocks, with failed ones tinted red. |
| [RustDesk](rustdesk.md) | competitor product | A two-way home screen (your ID, set large beside a 2px blue bar, on the left; connect out on the right) and a distinct hashed colour for each peer behind its OS logo. |
| [T3 Code](t3-code.md) | competitor product | Each thread row carries one status chosen in a fixed priority order (approval, input needed, guest request, connection, working, failed, plan ready, completed), each with its own colour, and only work in progress pulses. |
| [Conductor (coding agents)](conductor.md) | competitor product | Dot-matrix status marks, bar charts and meters, and warm quiet chrome where a tinted header bar states the next step (for example "Ready to merge" with its button). |
| [OpenAI Codex app (desktop)](codex-app.md) | competitor product | A quiet near-monochrome shell where colour means links, selection, diffs and skills, paired with a thread and review pane where you comment on an agent's diff in place. |
| [LM Studio](lm-studio.md) | competitor product | The model is always named and switchable where you type, and one mode switch turns a plain chat into a parameter console. |

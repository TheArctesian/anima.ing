# Thank you

Anima is built on the work of thousands of people who share their code. This page thanks the
open-source projects that Anima copies from, learns from and runs on.

The licence notices that the law requires are in the files that this page links to, and in the
lock files of each package. This page is a thank-you on top of them, not a replacement for them.

## Projects we learned from

| Project | What Anima takes from it |
|---|---|
| [T3 Code](https://github.com/pingdotgg/t3code) | The Code screens and the agent threads: their layout, their behaviour, their words and their motion. Notice: [LICENSE-T3Code.txt](apps/client/src/lib/code/LICENSE-T3Code.txt). |
| [Coolify](https://github.com/coollabsio/coolify) and [Sentinel](https://github.com/coollabsio/sentinel) | Designs and read-only shell commands for the management of a server. Ideas only, no code. |
| [Unsloth](https://github.com/unslothai/unsloth) | The design of the model screens, and the idea to move part of a model to system memory, from its offload planner. |
| [ServerOS](https://github.com/serveroshq/panel) | Ideas for the first read-only scan of a server. Ideas only, no code. |
| [TailRemote](https://github.com/LewisOrton/tailremote) | How a remote screen stays fast and reachable over a mesh network: reconnect with back-off, the relayed path shown with what to check, the notice of a weak network, the display woken at each connection, Wake-on-LAN through a peer on the same network, and its test bench of slow networks; from its full history also dead keys, click counts and side buttons on macOS, the owner of a local connection, upload names that Windows changes, sharp pixels at a fractional scale and its security policy. Ideas only, no code. |
| [Warpgate](https://github.com/warp-tech/warpgate) and [OpenScreens](https://github.com/burakgon/OpenScreens) | The container images of the gateway lab: xrdp and TigerVNC from Warpgate, and x11vnc, wayvnc and the security set-ups of TigerVNC from OpenScreens. Test files only; Anima does not ship them. Notice: [NOTICE](crates/anima-gateway/tests/lab/NOTICE). |
| [Portainer](https://github.com/portainer/portainer) and [Dokploy](https://github.com/Dokploy/dokploy) | How to run containers and Compose files on a machine, and how to show them. |
| [Proxmox VE](https://www.proxmox.com) | How a machine that is a server should behave. |
| [Open WebUI](https://github.com/open-webui/open-webui) | The list of chat functions that the Chat screen measures itself against. |
| [Uptime Kuma](https://github.com/louislam/uptime-kuma), [Termix](https://github.com/Termix-SSH/Termix), [Nexterm](https://github.com/gnmyt/Nexterm) and [Pangolin](https://github.com/fosrl/pangolin) | Ideas for bringing in the hosts and monitors that a person already has, and for showing access rules. |

## Code, icons and fonts that Anima ships

Each of these has its licence notice beside the files that use it.

- [OpenScreens](https://github.com/burakgon/OpenScreens) by Burak Goncu, whose canvas and touch input show a Mac on the iPhone: [notice](apps/desktop/remote-display/ios/Display/LICENSE)
- [rootshellVNC](https://github.com/kitknox/rootshell) by Rootshell LLC and Kit Knox, the engine under it: [notice](apps/desktop/remote-display/ios/Engine/LICENSE)
- [Lucide](https://github.com/lucide-icons/lucide) icons: [notice](apps/client/src/lib/code/icons/LICENSE-Lucide.txt)
- `@pierre/diffs`: [notice](apps/client/src/lib/code/panel/diff/LICENSE-PierreDiffs.txt)
- `@pierre/trees`, which includes code from [headless-tree](https://github.com/lukasbach/headless-tree): [notice](apps/client/src/lib/code/panel/tree/LICENSE-PierreTrees.txt)
- [Carbon](https://github.com/carbon-design-system/carbon) icons: [notice](apps/client/src/lib/icons/LICENSE-Carbon.txt)
- [Lobe Icons](https://github.com/lobehub/lobe-icons) brand marks in colour: [notice](apps/client/src/lib/icons/LICENSE-LobeIcons.txt)
- The [Bazzite](https://github.com/ublue-os/bazzite) logo: [notice](apps/client/src/lib/icons/LICENSE-Bazzite.txt)
- The [Hardcover](https://github.com/hardcoverapp/hardcover-docs) logo: [notice](apps/client/src/lib/icons/LICENSE-Hardcover.txt)
- Monochrome [Font Logos vectors](https://github.com/Lukas-W/font-logos/tree/d3bf5d299e54595db1b19681a0cc57ab10454857/vectors): [Unlicense notice](design/brand/upstream/LICENSE-font-logos.txt). The AOSC source also records its [CC0 dedication](https://creativecommons.org/publicdomain/zero/1.0/) by the Anthon OS project.
- The [ChimeraOS logo](https://github.com/ChimeraOS/chimeraos/blob/89b58ba69f52b4723a7bff472b9445b8b220c91f/assets/logo.svg) in monochrome, based on the [Shimmer adaptation](https://github.com/slaughterhousesoftware/shimmer/blob/5fc1fdd5712b3d46d7a5442b89daa6a48c74b536/Glimmer/Assets.xcassets/HostLogo-chimeraOS.imageset/logo.svg): [MIT notice](design/brand/upstream/LICENSE-ChimeraOS.txt)
- [SVG Logos](https://github.com/gilbarbara/logos) by Gil Barbara and [Simple Icons](https://github.com/simple-icons/simple-icons) brand marks and brand colours (CC0-1.0, no notice required)
- [IBM Plex](https://github.com/IBM/plex): [notice](apps/client/src/styles/fonts/LICENSE-IBMPlex.txt)
- [OpenDyslexic](https://github.com/antijingoist/opendyslexic): [notice](apps/client/src/styles/fonts/LICENSE-OpenDyslexic.txt)
- [Nerd Fonts](https://github.com/ryanoasis/nerd-fonts): [notice](apps/client/src/styles/fonts/LICENSE-NerdFonts.txt) and [Symbols Nerd Font notice](apps/client/src/styles/fonts/LICENSE-SymbolsNerdFont.txt)

## What Anima runs on

- **The hub:** [Rust](https://github.com/rust-lang/rust), [Tokio](https://github.com/tokio-rs/tokio),
  [axum](https://github.com/tokio-rs/axum), [async-graphql](https://github.com/async-graphql/async-graphql),
  [SQLx](https://github.com/transact-rs/sqlx), [PostgreSQL](https://www.postgresql.org),
  [rustls](https://github.com/rustls/rustls), [russh](https://github.com/Eugeny/russh) and the
  [Model Context Protocol Rust SDK](https://github.com/modelcontextprotocol/rust-sdk).
- **The applications:** [Tauri](https://github.com/tauri-apps/tauri), [Svelte](https://github.com/sveltejs/svelte),
  [SvelteKit](https://github.com/sveltejs/kit), [Vite](https://github.com/vitejs/vite),
  [xterm.js](https://github.com/xtermjs/xterm.js) and [Motion](https://github.com/motiondivision/motion).
- **Remote screens and networks:** [Apache Guacamole](https://github.com/apache/guacamole-server),
  [FreeRDP](https://github.com/FreeRDP/FreeRDP), [Tailscale](https://github.com/tailscale/tailscale),
  [tailcat](https://github.com/tailscale/tailcat) (with a small patch, in `link/third_party/`), [Headscale](https://github.com/juanfont/headscale) and
  [Go](https://github.com/golang/go). [OpenH264](https://github.com/cisco/openh264) by Cisco makes the video of a remote screen
  ([notice](crates/session-video/LICENSE-OpenH264)), through [openh264-rs](https://github.com/ralfbiedert/openh264-rs) by Ralf Biedert.
- **The tools that check each change:** [Bun](https://github.com/oven-sh/bun),
  [cargo-nextest](https://github.com/nextest-rs/nextest), [sccache](https://github.com/mozilla/sccache),
  [Playwright](https://github.com/microsoft/playwright) and [Vitest](https://github.com/vitest-dev/vitest).

These are the largest parts. Each crate, package and module in [Cargo.lock](Cargo.lock),
[bun.lock](bun.lock) and [link/go.mod](link/go.mod) helps too, and each keeps its own licence.

## Did we miss you?

If Anima uses or learns from your project and it is not on this page, or if this page says
something wrong about it, tell us at stephen@anima.ing or open a pull request. We want to get it
right.

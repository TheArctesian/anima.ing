# System VPN

On a desktop, open **Extensions → System VPN** as the hub operator. Choose **Quick Connect** or an online Link node. The first connection enrolls this desktop if needed. Existing enrollment stays intact. The operator never handles a pairing code or SSH session. Update the hub, desktop and exit devices together. Use only networks you administer.

The hub requests a temporary exit for the caller’s enrolled key using the target’s authenticated reverse stream. The desktop passes the reply to Link on standard input. Revoking either device ends the lease. The exit accepts public destinations. There is no hosted VPN account.

## Desktop service

- macOS and systemd Linux release builds carry the route helper and a SHA-256 verified sing-box 1.14.9 archive. Approve the OS installation prompt on first connection. Linux requires polkit, iproute2 and TUN. The installer uses launchd or systemd. It assigns the control socket to the installing account. The routing service runs independently of the UI and starts idle. When an app update carries a newer service, the next connection that you start replaces the idle one and asks for the OS approval again. If you refuse, or do not answer in 90 seconds, the installed service connects. A connection that the app starts (after a pause, at startup, on Wi-Fi, for a rental) never asks. An approval that comes while a VPN is up changes nothing. The routing engine handles TCP inside its own process, so a firewall that refuses incoming traffic (for example UFW) needs no rule. No order or hub credentials go to the service.
- Run `sh deploy/exits/pack-windows.sh` to prepare the Windows service kit under `link/bin/windows-exit`. Install once as administrator for the intended user with `install-windows.ps1 -RouterSha256 <digest>` using the router digest from a trusted build for the machine architecture. The app connects through a local named pipe. Support for Intel and ARM needs Windows host verification. The app does not replace the Windows service.
- Anima OS includes the service in the appliance image for the admin user. The existing Link unit serves as an exit. The route helper alone does not add a console VPN screen.
- The iOS and Android Link libraries expose exit open, statistics and close calls. The phone UI stays disabled until native packet routing and OS permission flows are in place.

For an offline macOS or Linux build, set `ANIMA_EXIT_ARCHIVE` to the absolute path of the pinned target archive. Debug builds omit both embedded binaries unless this variable is set and can reuse an installed service. Release builds download the archive at build time if necessary. Build from the repository root with the Go toolchain on PATH.

## Choose a connection

Use **Nodes** to connect or switch, **Locations** to browse by city and **Add node** to choose a rental location. **Profiles** distinguishes **Workstation**, **Local server** and **Cloud server**. The app matches Link addresses to the Devices inventory and recognizes rented servers by their generated names. Unmatched nodes default to Workstation. Change a node’s type in **Profiles** on this computer. A hollow circle marks a location where you can rent a cloud server.

**Profiles** lets you select a preferred node, measure connected peers and choose the fastest measured exit, mark trusted backups, or assign approximate map locations. Measurement uses authenticated Link round trips without changing routes. Latencies expire after a day. Stream counts indicate current activity. They do not measure CPU or bandwidth saturation.

**Quick Connect** shows its choice. If the saved node is unavailable it can use a direct peer or another online node. It never rents a server. **Switch** requests the next exit before replacing the peer inside the same adapter. **Locations** lets you star a country or city. Cities without coordinates remain searchable.

Closing the main window while connected keeps the app in the tray. Use the tray to connect, pause for 5, 15 or 60 minutes, or disconnect. A pause restores ordinary routing until Anima can resume the same node. The app must be running and signed in to resume. Disconnect from the tray also works without hub access.

## VPN settings

Disconnect before changing settings. Preferences and recent node keys are stored locally per hub.

- **Kill switch** defaults on. Peer loss blocks tunneled traffic. If the desktop quits or crashes the routing service keeps the adapter and refuses new traffic until reconnection or explicit disconnect. Reopen Anima and use **Disconnect VPN** in the tray to release it. Service failure, routing engine failure and reboot are outside this guarantee. There is no persistent firewall rule. With this option off, peer loss releases the adapter.
- **Auto-reconnect** defaults on. The signed-in app requests a new offer for the same node and backs off to one attempt per minute. If enabled, trusted failover can select a marked backup after repeated errors. The hub must remain reachable. If the hub depends on the failed route, disconnect first.
- **Startup**, **Wi-Fi**, **notifications** and **trusted failover** are opt-in. Startup refers to opening the app. Wi-Fi rules require the OS to report a network name. Hidden or redacted names cannot trigger them. A trusted name does not authenticate an access point.
- **Split tunneling** accepts up to 32 IP addresses or CIDR ranges and 32 exact process names. Matching traffic uses the normal connection even while blocked. Zero-length prefixes are rejected. Process matching depends on the OS and may include helper processes. Link transport is always exempt to avoid a loop.
- **DNS** defaults to 1.1.1.1. A public TCP DNS server can be selected. The port 53 rule precedes user exclusions. **Check routing** reports service and interface state. It cannot prove the absence of DNS or IPv6 leaks.
- **Show public IP** is off by default. If enabled, a request to api64.ipify.org goes through the selected exit when the peer connects. Failed lookups never retry directly.

The graph and counters show recent rates and payload totals for the current peer. Switching or reconnecting starts a new measurement. Protocol overhead and bypass traffic are excluded.

## Rent or manage an exit

Open **Extensions → System VPN**. Extensions opens in a grid by default. System VPN opens on the globe with a floating panel on wide screens. On small screens use **Show map**. City markers show geography. They do not guarantee available capacity. **Locations** checks managed availability through the signed-in Anima account. This read cannot purchase a server.

For a hosted Hub with an approved, current offer, select **Review server**. Check the region, resources, maximum charge and automatic removal time. **Start VPN server** places one order. If the app closes, return to **Orders** on this device to recover its status. The app saves the order reference before sending the request. If the result is unclear, refresh the existing order. Quick Connect never purchases a server.

When the exact enrolled peer is online, select **Connect to server** and allow the operating system prompt. A matching display name is insufficient. To remove the server early, disconnect, select **Remove server** and confirm. Closing the app or disconnecting alone leaves the server running until removal. Availability without an approved offer is view only.

Anima Cloud is the managed service. Its infrastructure supplier is not a separate extension and the managed flow requires no supplier credentials. Existing direct orders remain under **Orders → Manage direct orders**. Only use **Browse direct rentals** for a rental billed to your own supplier account. Choose a city, select a plan and enter an API key or use the optional OS credential store. Check the displayed rate before accepting charges. The monthly limit applies to one plan. The app checks the rate again before purchase. Estimated costs use the monthly list price divided by 672 and whole elapsed hours. This is not an account spending cap. Taxes, extras and provider billing adjustments are excluded.

**Rent and connect** verifies the signed Linux x86-64 Link release matching this desktop. The guest receives a one-use hub invite in cloud-init, checks the binary digest, joins the hub and starts Link as an unprivileged systemd service. The key stays out of the guest and order file. The hub must be reachable before the invite expires. Anima watches for the new node for five minutes while signed in, including on other screens.

**Charges continue until the instance is deleted**, even if setup fails. With a saved key you can select expiration or automatic deletion on disconnect, pause or switch. Disconnect cleanup requires a previously observed connection. Use a lifetime for abandoned orders. Cleanup runs only while the app is running, online and signed in to that hub. The app retries failed cleanup. Keep the local order records and key until removal is verified.

For a lost reply, check **Orders** on the original desktop. An automatic lookup uses the original order label. Reusing an order name cannot purchase another instance. Manual deletion requires the matching instance ID, and the provider tag, region and plan must match the recorded order. Verify deletion with the supplier and revoke the retired Link device on the hub.

## Follow a managed exit from scripts

Sign in to the same Anima account as the app with `anima billing login`. The CLI uses that account independently of the currently selected Hub. Discover the current offers and use the revision from the result to recheck an exact offer.

```sh
anima cloud resources --workload vpn --model managed --json
anima cloud resources --workload vpn --offer "$OFFER" --revision "$REVISION" --json
anima cloud status "$REQUEST" --json
```

Find the last command under **Follow in the CLI** in the app's order. Use the existing reference after a lost response. Discovery lists only published capacity. A monthly estimate and an available plan do not authorize spending. A fresh review and owner confirmation in the app are required. The `owned` and `byoc` filters describe enrolled resources only.

For MCP, explicitly start `anima mcp --toolsets cloud --read-only` to expose `anima_cloud_resources` and `anima_cloud_status`. Include other desired toolsets in the same comma-separated list. The tools read the local operator's account even when the Hub uses its own API key. Enable them only for an agent trusted with that account's capacity and order summaries. They do not return an approval, a peer key or a credential. An agent cannot purchase, terminate or change routing with these tools. Leave out the Cloud toolset to keep both tools disabled.

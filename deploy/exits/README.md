# System VPN

On macOS or Linux, open **Extensions → System VPN** as the hub operator. Select **Quick Connect** or choose **Connect** on an online node. **Profiles** lets you choose a preferred node and mark existing nodes on the globe using approximate city locations. Quick Connect shows the node it will use and falls back to a direct peer or another online node when the preferred node is offline. It never rents a server. **Switch** requests the next exit before stopping the current connection. The adapter stays up during a switch. Approve the operating system prompt. If this computer has no Link enrollment, the app joins it to this hub. Existing enrollment stays intact. Update the hub, desktop and exit devices together. Older devices can appear online without understanding exit requests.

The hub uses the target's authenticated reverse stream to request a temporary exit for this computer's enrolled key. The desktop passes the private reply to Link over stdin. Revoking either device ends the lease. Only use this with nodes whose network you administer. The operator can use a running desktop or server Link as an exit without someone at the remote keyboard.

The desktop downloads sing-box 1.14.9 from GitHub and verifies its pinned SHA-256 before running it. Linux needs polkit, iproute2, curl and a working TUN device. The fixed profile routes IPv4 and IPv6 internet traffic and sends DNS to Cloudflare through the exit. Link transport is exempt to avoid a routing loop. The desktop allocates temporary loopback SOCKS ports. The exit accepts only public destinations.

## VPN settings

Disconnect before changing **Settings**. Preferences are saved locally for this hub.

- **Kill switch** is enabled by default. If the Link peer drops, the running adapter holds VPN routes and rejects tunneled traffic. Disconnecting, quitting the desktop or losing the adapter releases this protection. It does not install persistent firewall rules. With the switch disabled, losing the peer restores ordinary routing.
- **Auto-reconnect** is enabled by default. While signed in, the app requests a fresh connection to the same node, backing off to one attempt per minute. The hub must remain reachable. If the only path to the hub is through the failed tunnel, disconnect to restore ordinary routing before reconnecting.
- **Split tunneling** lets up to 32 comma- or space-separated IP addresses or CIDR ranges use the normal network, including while blocked. Prefix length zero is rejected. The port 53 DNS rule takes priority.
- **Show public IP** is off by default. Enabling it sends a request to api64.ipify.org through the selected exit when a peer connects. An unavailable result does not trigger a direct lookup.

The connection panel shows elapsed time, transfer rates and payload totals for the current peer. Switching or reconnecting starts a new measurement. Protocol overhead and bypass traffic are excluded.

## Rent or manage a Vultr node

Choose a city on the Devices globe or search by country or city under **Locations**. Opening System VPN requests the live region list from Vultr. The globe uses bundled map geometry. Cities without map coordinates remain available in the list. Choose a plan, keep or edit the generated order name, supply the Vultr API key, check pricing and accept charges. Choose **Rent and connect**. Keep System VPN open for automatic connection. Check the order on the same computer if provisioning stalls. Reusing an order name looks up the original order.

Before purchase the app verifies the signed Linux x86-64 Link release for the desktop version. Vultr receives a one-use hub invite in cloud-init, which checks the binary digest, joins the guest and starts Link as an unprivileged systemd service. The API key stays out of the guest and the order file. The hub must be reachable from the guest before the invite expires.

**Billing continues after disconnect and even if setup fails.** To remove the server, open **Orders**, enter the order name and API key, check the order and confirm deletion with the displayed instance ID. Verify removal in Vultr and revoke the retired device on the hub.

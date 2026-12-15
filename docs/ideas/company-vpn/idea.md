# Company VPN from Anima

- From the operator, 2026-12-14.
- Source is the chat about reusing an existing company VPN.
- Status is Framed.
- Serves an Extensions workflow. The work plan row is not confirmed.
- The extensions plan can own the entry point. The VPN plan can own checks that concern the Anima network.
- Effort is S for a companion launcher and L for a native VPN client. Start with the launcher.

## The idea

Add an optional Company VPN extension to Anima. Start on macOS with an **Open VPN app** action. The operating system opens the installed company app. The company app keeps sign-in, region selection, device registration, and tunnel controls. People can use the company's existing VPN servers without setting up a second fleet.

## Evidence

- A local source review on 2026-12-14 found that the company app uses WireGuard on its Azure servers. The client creates its private key on the device. The company API registers the public key and returns tunnel settings. Its native VPN controls are available on macOS, iOS, and Android.
- On 2026-12-14, macOS located the installed companion app by bundle identifier. The app contained its own packet tunnel system extension. Apple gives each app access to the VPN configurations it creates. A tunnel owned by Anima would use an Anima provider with its own identifiers, entitlement, and signing. [Apple tunnel configuration](https://developer.apple.com/documentation/networkextension/netunnelprovidermanager), [Apple deployment guide](https://developer.apple.com/documentation/technotes/tn3134-network-extension-provider-deployment).

## Overlap check

- On 2026-12-14, the extensions plan covered extension entry points and host-rendered commands in Section 3.4. Its first command contract covers navigation inside Anima. Launch of a companion app would need a built-in, fixed desktop action.
- The VPN plan covers status, enrolment, and routes for Anima's own device network (VPN-001 to VPN-014). The company VPN is a separate connection. No task for this companion appeared in the ownership table, plan register, or deferred list.

## Narrowest version, and when to stop

- Start with a single macOS action in an optional extension. Use the installed app's bundle identifier for the launch. Show a clear message if the app is missing. A future link can open the VPN page directly if the companion app adds a route for it.
- On a signed Mac build, check that the action opens the correct app and that the same Anima session stays reachable while the company VPN connects and disconnects. The company tunnel supplies default IPv4 and IPv6 routes, so check the Anima hub and an active device session during both transitions.
- If the operator needs in-Anima controls, first consider a small local interface in the companion app for status and user-initiated actions. Keep company authorization and private keys in that app. A standalone Anima client would need a new sign-in and device-enrolment flow against the existing company API, plus signed native tunnel implementations.

## Open question

- Should the first version open the installed company app, or must it connect and disconnect inside Anima?

## Reviews

- 2026-12-14. Checked both applications' source and Apple's configuration model. Live routing and tunnel coexistence remain to be tested.

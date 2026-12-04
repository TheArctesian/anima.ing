---
kind: Proposal
state: Approved
evidence: 2026-11-29 adds Section 6.14 and Section 8.4, HMD-088 to HMD-091, HM-D32, and tasks HM-T55 to HM-T57: the Anima.ing-owned quantities of a game-style usage meter (presentation in agent-threads.md Section 4.20). Proposed, not approved. No R-nnn. HM-D32 is open; recommendation B (first Usage visit, no amendment of HMD-037). Approved: R-163 (operator, 2026-11-18) approves HMD-001 to HMD-036, and each of HMD-037 to HMD-041 and HMD-043 to HMD-050 has its ruling; approved does not mean built. The move of this document to `docs/plans/` (PLN-018, stage 3) is not done yet: it changes the links in 15 code files and in `contracts/schema.graphql`, so it needs the full gates and a commit of its own. Direction decided before (HM-R1 to HM-R9, operator, 2026-11-16). R-127 names task HM-T1 (the first-run screens of Sign in, with a stand-in cloud). R-128 approves HMD-037 (the first run is only the sign-in). R-129 makes the account the only way into a hosted hub and approves HMD-038 to HMD-041; HM-T2 to HM-T4 build the hub and client side. R-130 approves HMD-043 (the real cloud client in the shell, HM-T6) and HM-T7 (the hosted mode on a pool hub). HM-T1 to HM-T3, HM-T6 and HM-T7 are built and merged to main (operator, 2026-11-17: "Yes, merge it"); HM-T4 is built in the private repositories. HT-022, the first real sign-in, is Passed (operator, 2026-11-17), so HM-T1 to HM-T7 are Done. HM-R6: a free hub sleeps. HM-R7: Apple Pay and Google Pay. HM-R8: no staff access to hubs. HM-R9: WorkOS AuthKit (decides HM-D3). R-159 decides HM-D4 (a second factor is required before the first device with remote access) and HM-D7 (no review by a person from outside); R-163 approves HMD-001 to HMD-036 with the text of the revision (Section 6.7 gives what is built: 15 Built, 5 Changed, 16 Not built) and decides HM-D14. HMD-051 is proposed. R-164 decides HM-D15 (a free hub sleeps after 15 minutes with no connected device and is deleted after 60 days with no sign-in). Open: HM-D2, HM-D8, HM-D11 and HM-D13. HMD-075 to HMD-087 (Section 6.13, the relay of a hosted hub) are approved (R-454, 2026-11-25, relayed by Anima Company & Legal Bot); HM-D21 to HM-D28 are decided; tasks HM-T43 to HM-T54 are approved. R-667 (2026-12-03) approves the texts of HM-T43. HM-T43 and HM-T44 are Done and HM-T53 is In progress; the other tasks are not in `dev`. R-670 (2026-12-03) reverses HM-D21: free hosted hubs also use the relay of Anima.ing, with a monthly allowance. The new requirement texts are proposed (HM-D34); HM-D35 to HM-D38 are open. R-671 (2026-12-03) decides HM-D30; the texts of the key check are approved as written (HM-D39).
---

# Proposal: the hosted mode as the default first run

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: the business planning session of 2026-11-16, after the operator tried release 0.2.0 on a
second Mac (report of the S12 packaging session).
Version: 25. Date: 2026-12-03. Version 2 added HM-R6 (a free hub sleeps) and the cloud design of the
business vault (Section 3, fact 5). Version 3 added HM-R7 (Apple Pay and Google Pay), HM-R8 (no
staff access to hubs), HMD-030 and HMD-031. Version 4 adds HM-R9 (WorkOS AuthKit, which decides
HM-D3), the device-code sign-in of Section 4.1 and HMD-032 to HMD-036. HM-D4 is not ruled.
Version 25 (2026-12-03) records R-674, which changes the answer to HM-D36: the hub in the application uses no public relay before the person picks it, and once the relay of Anima.ing works for free hubs, a signed-in person gets it with no question. HMD-099 and changed sentences of HMD-075 and HMD-087 are proposed; HM-D41 is open. The words were given first-hand in the chat of the session that records them.
Version 24 (2026-12-03) records that the link moves a hub to the relay that it is given (HM-T46), and adds task HM-T58 (the move events in the event list of the hub) and the open decision HM-D33. It adds no requirement and approves nothing.
Version 23 (2026-12-03) records R-672, the answers to HM-D34 to HM-D38: the default-relay texts are approved; free hosted hubs keep the public relays until the relay counts and slows each hub (new tasks HM-T66 and HM-T67, in the private pool service); no choice of HUB-009 is preselected; the setting of HUB-007 is `ANIMA_LINK_RELAY`; a self-hosted hub is registered by a free account, with one allowance for each account. The contract text of HMD-092 is written, and the operator approved it as written (HM-D40). The words were given in the chat of the orchestrating session and relayed, not first-hand in the session that records them.
Version 22 (2026-12-03) records R-671, which decides HM-D30: the relay of Anima.ing admits only known keys and is not opened before the check works. Section 6.13.6 gives HMD-093 to HMD-098, a new contract text and tasks HM-T59 to HM-T65, which the operator approved as written the same day (HM-D39). The word was given in the chat of the orchestrating session and relayed, not first-hand in the session that records it.
Version 21 (2026-12-03) records R-670, which reverses HM-D21: a free hosted hub also uses the relay of Anima.ing, with a monthly allowance. HMD-075, HMD-076, HMD-080, HMD-084 and HMD-087 get proposed new texts and HMD-092 is proposed; none of these texts is approved (HM-D34). HM-D35 to HM-D38 are open. The words came through two relays. The same ruling gives the person a choice of three when a self-hosted server cannot be a relay (HUB-009, proposed).
Version 20 (2026-12-03) records R-667: the three texts of HM-T43 are approved as written, and HM-T43 is Done. The read `linkRelay` is in `contracts/hosted-relay.graphql`, not yet in `schema.graphql`. The word was given in the chat of the orchestrating session and relayed, not first-hand in the session that records it.
Version 19 (2026-12-03) records the review of the relay path (HM-T44): the answers are in [security-findings.md](../security-findings.md), a failure case of two relay nodes that are not meshed is in Section 6.13.2, and the evidence for HM-D30 and HM-D31, which stay open. It adds no requirement.
Version 18 (2026-11-28) adds the open decisions HM-D29 to HM-D31 and a note on HMD-009, from the mesh VPN sweep of 2026-11-28 (the note "Ideas from Mesh VPN" of the business vault). It adds no requirement and approves nothing.
Version 17 (2026-11-25) records R-454: HMD-075 to HMD-087 and tasks HM-T43 to HM-T54 are approved, and HM-D21 to HM-D28 are decided. The words were given in the chat of Anima Company & Legal Bot at about 10:59 AM ET and relayed by that bot, not first-hand in the session that records them. HM-D21 and HM-D23 went against the recommendation: only a paid hosted hub uses the Anima.ing relay, and both relay nodes run on the pool host itself, so they do not give a second location or a second failure domain.
Version 16 (2026-11-24) adds Section 6.13 (the relay of a hosted hub: HMD-075 to HMD-087, proposed), the open decisions HM-D21 to HM-D28 and tasks HM-T43 to HM-T54 (Section 8.3). The request was relayed by another agent; no ruling is recorded.
Version 15 (2026-11-23) amends HM-T33 for an explicit Linux lingering offer (R-447). The earlier installer is merged; real logout and reboot checks remain open.
Version 14 (2026-11-21) adds Section 8.1, the design of task HM-T33 (the one-line installation of a computer with no application), with four choices made overnight.
Version 13 (2026-11-20) records R-304: HMD-073 is approved in form B (the page asks the account, the hub is told nothing), and task HM-T39 builds the half of the client.
Version 12 (2026-11-20) has the new text of HMD-073 in two forms and Section 6.12, for one answer of the operator.
Version 11 (2026-11-20) records the approval of HMD-052 to HMD-072 and HMD-074 (R-266) and the decision of HM-D19 (R-267); HMD-073 is to be written again.
Version 10 (2026-11-20) adds Section 6.11 (the row `Hub`: its metrics and its use; HMD-071 to HMD-074, proposed), the open decision HM-D19 and tasks HM-T34 to HM-T36.
Version 9 records R-239 (a hosted hub in a browser at `hub.anima.ing`; HM-D17 decided) and R-240 (HM-D18 decided: the link runs as a unit too), the proposed requirements HMD-058 to HMD-070 (Sections 6.8 and 6.9), the list for one approval (Section 6.10) and tasks HM-T24 to HM-T33.
Version 8 records R-206 (the desktop application includes the daemon; HM-D16 decided), the proposed requirements HMD-052 to HMD-057 (Section 6.8), tasks HM-T16 to HM-T23, and the open decisions HM-D17 and HM-D18.
Version 7 holds the approval of HMD-001 to HMD-036 (R-163): the approved text is in Sections 6.1 to 6.6, HM-D14 is decided and HMD-051 is proposed.
Version 8 clarifies HMD-022: with no chosen hub, the desktop app opens the account sign-in screen before a token read, including on an older Linux installation.
Version 6 adds Section 6.7 (the revision of HMD-001 to HMD-036 for approval), R-159 and the open decisions HM-D14 and HM-D15.
Version 5 adds the task table of Section 8, task HM-T1 (R-127), HMD-037 (R-128), HMD-038 to HMD-041 with tasks HM-T2 to HM-T4 (R-129), and HMD-043 with tasks HM-T6 and HM-T7 (R-130).
Status: the header of this document holds the state (PLN-020). History: Draft. The direction is decided by the operator (Section 2). The requirements
HMD-001 to HMD-041 and HMD-043 to HMD-050 are approved (Section 6; R-163 for HMD-001 to HMD-036; no requirement has the number HMD-042); HMD-052 to HMD-072 and HMD-074 are approved (R-266); HMD-073 is approved in form B (R-304); HMD-051 is proposed; HMD-075 to HMD-087 (Section 6.13) are approved (R-454).
Map: [work-plan.md](../work-plan.md). Parent plans: [one-click-plan.md](../plans/one-click/one-click-plan.md)
Section 1.3 (the hosted mode) and item S6 (first run), and [other-operators.md](other-operators.md)
(OD-W2). This proposal serves row 4.17 of [priorities.md](../plan/priorities.md): tier 1
(operator, 2026-11-16).

Note (operator, 2026-11-17, R-130): the operator will use only the hosted version, and his
self-hosted hub can go away later. This changes no requirement.

## 1. Purpose

A person installs Anima and signs in. They install nothing else. Anima makes a hub for the
account, and each computer where the person signs in joins that hub through the link.

The operator's words (2026-11-16):

1. "I want Tailscale bundled into the install or whatever else the user shouldn't have to install
   anything else also dangrous cuz if i tell them to install tailscale then they might just build
   their own"
2. "in theory I am equiv to a VPS user so for them I wouldn't mind building it in such that it
   works with just sign in. So I sign into my account and it signs up this infa can cordinate with
   the verecl site which I have planned to do SSO and all the rest of the sign up"
3. "The default behaviour should be the paid one lets figure that out first before we do self
   hosted support"

This proposal plans the hosted mode before the self-host mode (ruling HM-R1). It does not plan
the business: prices, costs and legal terms are in the business vault, and this file gives only
the facts that the build needs.

## 2. Operator rulings (2026-11-16)

| ID | Question | Ruling | Effect |
| --- | --- | --- | --- |
| HM-R1 | Which mode is the default on the first run? | The hosted mode. Plan it before self-host support. | "Sign in" is the primary choice of the first run (S6). |
| HM-R2 | Is a sign-in to the Anima.ing account sufficient for a new device to join the hub? | Yes. | This changes OR-5 of the one-click plan: for a hosted hub, the account directory gives access. Section 5 gives the risk and the controls. |
| HM-R3 | When does a person pay? | A small hosted hub is free below a usage line. A person pays above it. | Each account is a cost from its first minute. See HM-D1. |
| HM-R4 | What does a hosted hub run on at the launch? | The shared pool ([shared-pool-hosting.md](shared-pool-hosting.md)). | The pool must be built and reviewed before the launch. This replaces "one VPS for each customer" in Section 1.3 of the one-click plan. |
| HM-R5 | Does the launch wait for split custody (OI-3 of the one-click plan)? | No. Launch, then build split custody. | The sign-up page must say what a hosted hub can read (HMD-015). |
| HM-R6 | How does a free hub cost less than the paid hubs earn (HM-D1)? | A free hosted hub sleeps when no device of the account is connected. A hub that is always on is the paid step. | Section 6.5. The checks, the notifications and the metrics history stop while a free hub sleeps. |
| HM-R7 | Which payment methods does the checkout take? | Apple Pay and Google Pay on mobile devices, as well as cards (operator, 2026-11-16). Stripe charges a wallet payment the standard card rate. | HMD-030. The business vault note "Hosted Architecture" (HCL-032 to HCL-036) has the facts. |
| HM-R8 | May Anima.ing staff log into a customer's hub for support? | No. Hub access is offered only on a plan with a support tier that includes it, for example Enterprise, after the customer opts in (operator, 2026-11-16). | HMD-031. |
| HM-R9 | Which identity service does the sign-in use (HM-D3)? | WorkOS AuthKit (operator, 2026-11-16: "lets get the single sign on with workos"). Sign-in is the default; self-host stays the other choice. | Section 4.1 and Section 6.6. The application signs in with the device authorization flow of AuthKit. |

## 3. Facts (2026-11-16)

1. The desktop application holds the hub, its PostgreSQL, the gateway and `anima-link`. On
   2026-11-16 the operator saw the update in the application work on a second Mac. The release
   record in [releases.md](../procedures/releases.md) holds what is released.
2. The first run shows "Sign in" as the primary choice, then "Join a hub" and "Create a hub on
   this computer" (task HM-T1). The screens of "Sign in" work only with a stand-in cloud
   (`VITE_ANIMA_HOSTED=stand-in`). Without it, the client calls a stub that refuses each call, so
   the first run says "Sign-in refused".
3. The server stack cannot use the link. `deploy/compose.yaml` runs no `anima-link` service and
   the link mode of the hub is off. A hub on a server is thus available only through Headscale
   and the Tailscale client. A hosted hub needs this correction. The self-host mode needs the same
   correction, so the hosted work pays for most of it.
4. A hosted hub that uses only the link needs no Headscale. The pool proposal has Headscale in
   each instance, and one relay port for each address is one of its open problems. With the link,
   one relay for each pool host is sufficient.
5. No account directory, no billing and no pool exist. The site has only a waiting list. The
   design of the cloud is in the note "Hosted Architecture" of the business vault (HCL-001 to
   HCL-036, not approved, not in this repository). The operator decided three points of it: the
   cloud is the private repository `anima-site` on Vercel; its API and its sign-in pages are on
   `cloud.anima.ing`; the open-source client holds only the calls to it, with an override for a
   self-host person. That note has a table of jobs for long operations, one token for each hub,
   a heartbeat from the hub each 60 seconds and an idle stop for rented computers. It has no
   sign-in from the application, no device grant, no call that makes a hub, and no sleep. This
   proposal adds them. "The directory" in this file is that cloud.
6. The memory that one hub uses is not measured. All costs of a hosted hub are estimates.
7. WorkOS AuthKit, read on 2026-11-16 from <https://workos.com/pricing> and
   <https://workos.com/docs/authkit/cli-auth>:
   - It is free for the first 1,000,000 monthly active users, then $2,500 for each further
     1,000,000. Enterprise single sign-on and directory sync are $125 for each connection a month
     (1 to 15 connections). A staging environment is free.
   - It includes email and password, social sign-in, passkeys, multi-factor authentication, magic
     auth and enterprise single sign-on. The list of social providers, TOTP and how to require
     multi-factor authentication for each user are not checked.
   - For an application that cannot get a browser redirect, AuthKit gives the device
     authorization flow (RFC 8628): the application sends only its client ID, shows a code,
     and polls until the person signs in. The response holds an access token and a refresh token.
     The application must replace the stored refresh token after each exchange. The lives of the
     tokens and how to end the sessions of a user are not checked.
   - A custom domain for the sign-in pages is $99 a month. What it covers is not checked.

## 4. The flow

### 4.1 First device

1. The person starts Anima. The first run shows "Sign in" as the primary button. "Join a hub"
   and "Create a hub on this computer" stay as secondary choices (S6 owns the layout).
2. The application makes a device key. It starts the device authorization flow of AuthKit
   (HM-R9) and opens the system browser at the sign-in page. It shows the same short code, so the
   person can check that the browser page belongs to this sign-in.
3. The person signs up or signs in with AuthKit: email, Google, GitHub or a passkey (the
   providers are not decided), with the second factor of HMD-006.
4. The application polls AuthKit until the sign-in is complete, and receives a WorkOS access
   token and refresh token. It keeps the refresh token in the key store of the system (HMD-034).
5. The application sends the access token and the public device key to the cloud
   (`cloud.anima.ing`). The cloud checks the token with WorkOS. If the account has no hub, the
   cloud starts the make-a-hub job; if the free hub sleeps, it starts the wake job. The
   application shows the progress (HMD-023).
6. The cloud signs a device grant and returns it with the link address of the hub. The grant
   names the account, the hub and the device key. No deep link and no custom address scheme are
   necessary.
7. The application connects to the hub through the link. The hub checks the grant and adds the
   device key to its list.
8. The application shows the device list. The first step that it offers is "Add this computer".

### 4.2 Each other device

Steps 1 to 3 and 5 to 8 of Section 4.1. The hub is there already, so there is no step 4.

### 4.3 What the person never does

- Install Tailscale, Docker or a database.
- Type an invite, a server address or a relay address.
- Make a second password for the hub. The account is the operator account of a hosted hub.

R-128 (operator, 2026-11-17: "It should just be signing into your account") makes this section a
requirement:

R-129 (operator, 2026-11-17: "SSO will be the only way", for hosted hubs only) gives the method:

- **HMD-038.** A hosted hub must have no way in other than the Anima.ing account. It must refuse `login` and `signInBrowser`. Its one operator account must have a password that no person knows. Approved (R-129).
- **HMD-039.** A hosted hub must make a link invite and a one-time claim only for a caller that sends the key of `ANIMA_HOSTED_CLOUD_KEY_FILE`. The hub must keep only the hash of a claim. A claim must work once, until its invite expires, and a new claim for a device must end its open claim. Approved (R-129).
- **HMD-040.** A hosted hub must give a login token for a claim only to the device of its link that has the name of the claim, through the link. The cloud must never receive the token of a device. Approved (R-129).
- **HMD-043.** The application must do the WorkOS device sign-in and the calls of the cloud (`POST /v1/hub`, `POST /v1/hub/access` of `cloud.anima.ing`) in the desktop shell. The WorkOS tokens and the device code must not reach the web view, and the refresh token must be in the key store of the system (HMD-034). The client ID is the production client of WorkOS unless the build sets `ANIMA_CLOUD_CLIENT_ID`; with an empty one the sign-in must say that it is not available. The device name must come from the computer name, so that it stays the same across sign-ins. A missing or refused hub token of a hosted hub must lead to the account sign-in, which first renews the session with the stored refresh token. Approved (R-130).
- **HMD-041.** When a device of a hosted hub must sign in again, the application must go to the first-run choices, not to the hub password page. A device that is already on the link must get a new claim and no second invite. Approved (R-129).

- **HMD-044.** When the application opens a hosted hub, at the sign-in and at each start, it must add the computer it runs on to the devices of the hub with no question and no step of the person, unless a device of the hub already has the link address of this computer as its host. The device has the name of the computer, the kind `workstation`, the operating system, and the link address of the computer as its host, in the site `Link`. It has no check until the hub can reach a device through the link (HM-D11). The hub is in the device list by HMD-045. Approved (R-136).
- **HMD-045.** A hosted hub must be a device of its own device list. At each start it must add the device when no device has the host `localhost`: the name `Hub`, the kind `hub`, the operating system Linux, in the site `Link`, with one PUSH check that the hub itself reports as Up while it runs. The device has no SSH, RDP or VNC, and no session reaches the container of the hub. A device that a person renamed stays; a device that a person deleted is added again at the next start. The metrics of the hub are not part of this requirement. Approved (R-137).
- **HMD-046.** The device of HMD-045 must show the metrics of the hub (processor, memory, disk), read by the daemon in the container of the hub. The hub enrols that daemon at its start with no step of a person. The row must show the Linux distribution of the hub, and must not offer to add SSH, RDP or VNC. Approved (R-142).
- **HMD-047.** A hosted hub must keep one check for each device whose host is the link address of a computer on its link: the check is Up while the computer is connected to the link and Down when it is not. The application adds the device of HMD-044 with this check. The hub must not report Down for the time that the hub itself slept or did not run. This check opens no port of the computer. Approved (R-143).
- **HMD-048.** A hosted hub must be able to open a TCP connection to a local port of a computer on its link. The computer keeps streams open to a port of the hub link; the hub link asks for one local port on a stream; the computer connects to that port on its own loopback address only, and only when the port is in its list of open ports. The checks that use TCP, SSH (terminal, files, metrics), VNC and RDP of the hub must use this path for a host that is a link address. Checks that need ICMP or UDP are not possible on this path, and the hub must say so. Approved (R-143).
- **HMD-049.** The list of open ports is kept on the computer, and the hub cannot change it. It can hold port 22 (SSH), port 5900 (VNC) and port 3389 (RDP) on Windows or Linux. On Apple Silicon macOS, port 3389 requires explicit local opt-in and the running bundled host. Link authenticates the desktop bundle on the connected local socket before admitting the port or a stream (MRDP-004, R-451). During machine setup, SSH and VNC are selected by default. RDP is selected by default on supported systems except the bundled macOS host, which requires opt-in (R-449, R-451). RDP and VNC are not selected on a machine without a graphical desktop (X server or its platform equivalent). Setup offers a compact row for each protocol, with its current readiness, a default selection and an immediate Enable action for supported servers (R-448). The action prepares only that protocol. Each row shows progress and its result; a saved selection is not evidence of readiness. The person can turn each protocol off at any later time. The running device link closes existing streams for that port and refuses new ones. Re-enabling a port allows fresh connections. Restart and upgrade preserve explicit saved off choices. OS3-R8 of the OS plan is the explicit appliance exception: Anima OS includes authenticated loopback SSH/RDP servers and initializes ports 22 and 3389 once, preserving later local choices. The application must let the person turn a port on or off in one or two clicks, and must say which system setting the port needs (Remote Login, Screen Sharing, Remote Desktop). OS3-R12 permits owner-initiated installation of OpenSSH when the local SSH switch is turned on, using the operating system’s administrator prompt and a loopback-only listener. Existing SSH configuration is preserved. Setup installs or configures supported session servers with the operating system's permission prompt (R-449). Where the operating system prevents automatic setup, the application opens the relevant setting and verifies readiness. Unsupported protocols show the reason. Approved (R-143, amended by R-449).
- **HMD-050.** The link program of the computer (`anima-link join`, `device`) must be built for Windows on amd64 and arm64, and the Windows application must carry it. This part is not tested on a Windows computer until one is available; the plan says "built", not "works". Approved (R-143).

- **HMD-037.** On a device of a hosted hub, the first run must be only the sign-in to the account. After "Sign in", the application must not show or ask for an invite, a hub address, a relay address, or a hub password or TOTP code, and must not send the person to "Join a hub" or to the hub sign-in page. After the sign-in, one answer of the cloud must give all that the application needs to join the hub and to use it as a signed-in device. The application must join with it and must not show it. Approved (R-128).

## 5. The account as the key (HM-R2)

HM-R2 makes one sign-in sufficient. Thus a person who gets into the account gets into the hub,
and, until split custody is built, the hub can open a session to each device. Section 3.1 of the
one-click plan gave this as the lesson from Relay. The controls below decrease the risk. They do
not remove it.

| Control | Requirement |
| --- | --- |
| A second factor on each account | HMD-006 |
| A grant is for one device key, and it has a short life | HMD-004 |
| Each new device makes a notice on all joined devices and an email | HMD-007 |
| The owner can remove a device from any joined device | HMD-008 |
| The hub, not the directory, holds the list of device keys | HMD-005 |
| An optional setting: a joined device must approve each new device | HMD-009 |

The free mode and the self-host mode keep OR-5: no directory can give access to those hubs.

## 6. Proposed requirements

HMD-001 to HMD-036 are approved (R-163, operator, 2026-11-18: "Approve both"), with the text of the revision of Section 6.7. Approved does not mean built or checked: Section 6.7 gives the mark of each requirement. HMD-051 is proposed and not approved. The cloud side of each requirement
is built in the private repository (fact 5); this repository holds the client and the hub side.

### 6.1 Account directory and site

- **HMD-001.** The site must let a person make an account with single sign-on. Approved (R-163).
- **HMD-002.** An account must own zero or more hubs. The directory must give the hubs of an account only to that account. Approved (R-163).
- **HMD-003.** When a new account has no hub, the directory must make one hosted hub for it without a step from the person. Approved (R-163).
- **HMD-004.** The directory must ask a hosted hub for a device invite and a one-time claim only for a signed-in account, and only for the hub of that account. The claim names one device and stops when its invite expires (HMD-039). Approved (R-163).
- **HMD-005.** A hosted hub must admit a device only with an invite and a one-time claim that the cloud asked for with the cloud key of that hub (HMD-039, HMD-040). The link of the hub must keep the list of its device keys (LNK-004). Approved (R-163).
- **HMD-006.** An account must have a second factor (a passkey, TOTP, or the second factor of the sign-on provider) before the first device with remote access is added to its hub. The sign-in stays one step. HM-D14 defines "remote access". Approved (R-163).
- **HMD-007.** When a device joins, the hub must send a notice to each joined device, and the directory must send an email to the account. Approved (R-163).
- **HMD-008.** The owner must be able to remove a device from each joined device and from the site. The hub must close the open sessions of that device. Approved (R-163).
- **HMD-009.** The owner must be able to set that a joined device approves each new device. The default is off (HM-R2). Approved (R-163).
  - **HMD-009:** A note from the mesh VPN sweep of 2026-11-28; it changes no text (HM-D29 asks for the new text). Seven of the 18 tools hold a new device in a queue for an owner. Sources: gravitl/netmaker@26c04fa `schema/pending_hosts.go:16-30`, `controllers/hosts.go:1975-2100` (pending hosts, outside `pro/`; Apache-2.0, port; the switch that turns it on is a flag of the paid licence); firezone/firezone@eb27367 `elixir/lib/portal_api/controllers/client_controller.ex:226-285` (an approval that the owner can remove; Elastic License 2.0: idea only) and the reason list of `rust/libs/connlib/tunnel-proto` (Apache-2.0, copy).
- **HMD-010.** The directory must never hold a device credential, a session or a record of a hub. It passes the invite and the one-time claim of HMD-004 to the device and must not keep them. Approved (R-163).

### 6.2 Hosted hub

- **HMD-011.** The server stack must run `anima-link`, and the hub must run in link mode (Section 3, fact 3). A hosted hub must have no public port other than the relay. Approved (R-163). R-241 adds the public path of the observability extensions (SEC-008; [extensions-plan.md](../plans/extensions-plan.md) Section 4.17.6): on a hosted hub it goes through the relay, so the relay stays the one public port [NEEDS CLARIFICATION: OD-OBS19]. Not approved (task OB1).
- **HMD-012.** A hosted hub must run without Headscale and without the Tailscale client. Approved (R-163).
- **HMD-013.** The pool must make a hub in less than 60 seconds. The application must show the progress. Approved (R-163).
- **HMD-014.** A hosted hub must have its own data, keys and backup. One hub must never read the data of a different hub. Approved (R-163).
- **HMD-015.** Before the first hub is made, the site must tell the person in plain words what a hosted hub can read (the table "What a hosted hub can read" of [other-operators.md](other-operators.md)). The text must not say or imply that a person reviewed the isolation of the hubs. Approved (R-163).
- **HMD-016.** The person must be able to export the hub and to move it to a self-host hub or a hub on their computer. Approved (R-163).

### 6.3 Usage line and payment

- **HMD-017.** Each hosted hub must show its use against its limits (the "Your hub" card of [shared-pool-hosting.md](shared-pool-hosting.md) Section 2). Approved (R-163).
- **HMD-018.** Above the usage line, the hub must ask the person to pay. It must slow down; it must not delete data. Approved (R-163).
- **HMD-019.** Payment is on the site, through Stripe. The application must show the plan and open the site for a change. The checkout takes Apple Pay and Google Pay (HMD-030). Approved (R-163).
- **HMD-020.** An account must have no more than one free hub. Approved (R-163).
- **HMD-021.** A free hub with no sign-in for 60 days must be paused. The directory must warn the person by email before it deletes a paused hub. Approved (R-163).
- **HMD-051.** The hub of a paid account whose payment failed must be deleted 30 days after the first failed payment. The account must get warning emails before the deletion. Proposed, not approved: R-159 (e) holds the answer of the operator, and no ruling approves this text. HMD-018 is for a hub above the usage line, which is a different case.
- **HMD-030.** On a mobile device, the checkout must offer Apple Pay and Google Pay first, and a normal card form when no wallet is available (HM-R7). The page of the checkout must be on `cloud.anima.ing`. Card and wallet details must never reach the directory or its logs. Only Stripe identifiers may. Approved (R-163).
- **HMD-031.** The staff tools of the directory must show account, billing and job data only. Staff must not open a session on a customer's hub or read its content (HM-R8). Access to a hub is allowed only on a plan with a support tier that includes it, after the customer opts in, and the hub must write each access to its audit log. Approved (R-163).

### 6.4 First run

- **HMD-022.** "Sign in" must be the primary choice of the first run. The other choices must stay available. The first screen follows frame 1 of the mobile mockup: the doors, the title, "Sign in", then "Sign up" and "Join a hub" side by side under it. The other ways (an invite, a hub address, a hub on this computer) are on the page behind "Join a hub" (operator, 2026-11-17: "1st option is sign in ... the paste invite ... should be split into two buttons, sign up or join a hub"; the line under the title is removed). With no saved hub address, the application must open this screen. The startup decision must not depend on a token for the default hub: a token from an older installation must not skip this screen (operator, 2026-11-19: the Linux app must open to the sign-in screen, as on macOS). Approved (R-163).
- **HMD-023.** The application must show one state for each step of Section 4.1, and a clear error with a retry for each failure. Approved (R-163).

### 6.5 Sleep and wake of a free hub (HM-R6)

- **HMD-024.** The pool must stop a free hub when no device of the account was connected for 15 minutes. A stopped hub must use disk only. Approved (R-163).
- **HMD-025.** When a person opens the application or signs in, the cloud must start the hub of the account. The application must show "Your hub is starting" until the link connects. Approved (R-163).
- **HMD-026.** A free hub must start in less than 30 seconds. Measured for a hub with no device only (HM-D8). Approved (R-163).
- **HMD-027.** The cloud, not the hub, must decide to stop a hub, from the heartbeat of the hub and the state of the link. A hub that sends no heartbeat must be stopped by the pool. Approved (R-163).
- **HMD-028.** While a free hub sleeps, a daemon on a device must wait and try again without an error to the person. The application must say in plain words that checks, notifications and history need a hub that is always on. Approved (R-163).
- **HMD-029.** A paid hub must never sleep. When a person pays, the hub must stay on from that moment without a move of data. Approved (R-163).

### 6.6 Sign-in with WorkOS AuthKit (HM-R9)

- **HMD-032.** The application must sign in with the device authorization flow of WorkOS AuthKit, as a public client. The application must hold only the client ID: no WorkOS API key and no client secret. Approved (R-163).
- **HMD-033.** The cloud must accept a WorkOS access token only after it checks the signature (RS256 only), the issuer (`iss`), the client (`client_id`) and the expiry. The expected values of `iss` and `client_id` are read from one real Production token first. The cloud must find the account by the WorkOS user ID, not by the email address. Approved (R-163).
- **HMD-034.** The application must keep the WorkOS refresh token in the key store of the system, never in a file or a log (LOG-007). It must replace the stored token after each exchange, and it must delete the tokens when WorkOS refuses one. Approved (R-163).
- **HMD-035.** The WorkOS API key must be only in the private cloud (HCL-014). The open-source repository must hold only the client ID and the `ANIMA_CLOUD_URL` setting (HCL-002). Approved (R-163).
- **HMD-036.** When the owner removes a device (HMD-008) or signs out on the site, the cloud must end the WorkOS sessions of that device and refuse its refresh token. How WorkOS ends one session is not checked. Approved (R-163).

### 6.7 What is built of HMD-001 to HMD-036 (2026-11-18)

The operator asked for a revision of the list before he approved it (2026-11-18: "B: revise first"), and
approved the revision with R-163 ("Approve both"). Sections 6.1 to 6.6 hold the approved text. This table is the
record of the comparison: each requirement against the code on `main` (3dc5beae), the private plans of the
site and of the pool service, and the rulings R-127 to R-159. The text changed for HMD-004, HMD-005, HMD-006,
HMD-010, HMD-013, HMD-015, HMD-025, HMD-026 and HMD-033.

The marks: **Built** (the function exists; the evidence says what is not checked), **Changed** (a ruling
replaced the design; the evidence says what is built of the new design), **Not built**. An approved requirement
is not built by its approval, and a mark is not a result of a live check: only an entry of
[need-human-testing.md](../need-human-testing.md) is. Count: 15 Built, 5 Changed, 16 Not built. Change a mark
in the commit that builds the requirement.

| Requirement | Mark | Evidence |
| --- | --- | --- |
| HMD-001 | Built | The site signs a person in with WorkOS AuthKit and makes the account at the first sign-in (private site, sign-in and callback routes). HT-022 Passed. |
| HMD-002 | Built | `POST /v1/hub` of the site gives only the hub of the signed-in account; the private service refuses a hub of a different account (its plan, T9 and T23). An account has zero hubs or one hub: more than one is not built. |
| HMD-003 | Built | The first `POST /v1/hub` of an account makes its hub on the plan `free`, with no card and no step (private site plan, HUB-D1). HT-022 Passed. |
| HMD-004 | Changed | R-129 and R-130 replaced the signed grant of 5 minutes: the cloud asks the hub for a link invite and a one-time claim (`hostedDeviceInvite`), with the cloud key of that hub. Built: `crates/hub/src/fleet/link/graphql/hosted.rs`, `claims.rs` (HM-T2, 921ee045); HMD-039 holds the hub side. |
| HMD-005 | Changed | The same rulings. The hub gives a login token only for the claim, to the device of its link that has the name of the claim (`claimDeviceToken`, HMD-040). The link keeps the device keys (`link/devices/`, LNK-004). HT-022 Passed. |
| HMD-006 | Changed | R-159 (HM-D4): "C: required later". Not built: no code asks for a second factor. |
| HMD-007 | Not built | No notice to the joined devices and no email when a device joins: none is in the hub, the client or the private plans. |
| HMD-008 | Not built | Built in part: the owner removes a device of the link from the client, and the hub link closes its streams (`revokeLinkDevice`, LNK-004). Not built: removal from the site. |
| HMD-009 | Not built | No setting and no approval step exist. |
| HMD-010 | Built | The cloud never receives the token of a device (HMD-040), and the private service keeps no invite and no claim (its plan, ACL-022). The cloud passes the invite and the claim to the device one time. |
| HMD-011 | Built | A hub of the pool runs `anima-local-hub` with the link and the hosted mode (HM-T7, 9babe035). Not checked: a scan of the open ports of a pool host. |
| HMD-012 | Built | The same image: the link is the only path, with no Headscale and no Tailscale client (HM-T7). |
| HMD-013 | Built | Measured on the first pool host on 2026-11-17: about 10 seconds from a make to a ready hub (HM-D8). The application shows the progress (HM-T1, HMD-037). The person makes the hub from the application, so the site shows no progress. |
| HMD-014 | Built | Each hub is one isolated instance with its own data, its own keys and limits (private service plan, ACL-003, T5). Not built: a backup of each hub. Not reviewed by a person (HM-D7, R-159). |
| HMD-015 | Not built | The site has no such text. R-159 (HM-D7) adds a limit to the text. |
| HMD-016 | Not built | A self-hosted hub has a backup and a restore on a second server (FND-006; HT-024 is Deferred, R-169). A hub of the pool has no export. |
| HMD-017 | Not built | No card "Your hub" and no limits. HM-D2 is open. |
| HMD-018 | Not built | No usage line exists (HM-D2). R-159 (e) is a different case: a paid account that is past due. |
| HMD-019 | Not built | Built in part, in the Stripe sandbox only: the site saves a card and opens the customer portal (private site, Stripe plan). Not built: the application does not show the plan and does not open the site for a change. Not checked: Apple Pay and Google Pay, and the live mode. R-159 (f) is the move to live; the private plans own it. |
| HMD-020 | Built | An account has one hub: `POST /v1/hub` gives the hub that exists and makes no second one. |
| HMD-021 | Not built | No pause and no deletion of a free hub that is not used. R-164 (HM-D15) confirms the rule; the private plan of the pool service owns the build. |
| HMD-022 | Built | HM-T1 (a428809e, 6659c3c7); HT-022 Passed. The Linux startup correction with no chosen hub is built on `fix/linux-start-sign-in` (`665fb16a`), not merged (2026-11-19). Its local AppImage showed account sign-in in a virtual X11 display without `LD_PRELOAD`; 4,835 client tests, client lint and type checks, and Clippy passed. The full gates stopped at `builder::tests::carried::tree::s12_d_1_the_work_folder_is_made_anew_with_mode_0700_and_a_planted_link_is_not_followed` (`BuilderError::Bundle`, under the machine's umask 002). The operator tested sign-in and resume on the local preview. HT-045 Passed (2026-11-19). |
| HMD-023 | Built | HM-T1: one state for each step, and an error with a retry (`apps/client/src/routes/welcome/hosted/`). |
| HMD-024 | Not built | The private service does not sleep a hub by use (its plan, T7: not started, with an open decision for what "use" is). R-164 (HM-D15) says what "use" is: a device connected on the link. |
| HMD-025 | Changed | Built: `POST /v1/hub` wakes a hub that sleeps, and the application shows "Your hub is starting" (HMD-037). The start is one instruction to the private service; there is no job table. |
| HMD-026 | Built | Measured on the first pool host on 2026-11-17: a wake in 0.2 seconds for a hub with no device (HM-D8). Not measured: a hub with devices, and many hubs on one host. |
| HMD-027 | Not built | The private service stops a hub only on an instruction of the site, and no heartbeat exists (its plan, ACL-018, T7). |
| HMD-028 | Not built | No text in the application says what needs a hub that is always on. The wait of a daemon while its hub sleeps is not tested, because no hub sleeps by use. |
| HMD-029 | Not built | No hub sleeps by use, and no path changes a hub from free to paid yet (private site plan, HUB-C1). |
| HMD-030 | Not built | Built in part: the card form is a page of Stripe, so card details do not reach the directory. Not built: a checkout on `cloud.anima.ing` that offers the wallets first. Not checked: Apple Pay and Google Pay. |
| HMD-031 | Not built | No staff tool exists. No path lets staff open a hub. |
| HMD-032 | Built | `apps/desktop/src-tauri/src/cloud/workos.rs`: the device authorization flow with the client ID only (HM-T6, 0518056e). HT-022 Passed. |
| HMD-033 | Changed | R-159 (d): "A: add the checks". Built in the private site: the signature, the subject and the expiry, and the account by the WorkOS user ID. Not built: the checks of `iss` and `client_id`, and RS256 only. The site work is in the private repository. |
| HMD-034 | Built | `apps/desktop/src-tauri/src/cloud/session.rs`: the refresh token is in the key store of the system (HM-T6). HT-022 Passed. |
| HMD-035 | Built | This repository holds the client ID (`ANIMA_CLOUD_CLIENT_ID` at build time) and `ANIMA_CLOUD_URL` only. |
| HMD-036 | Not built | No removal of a device from the site (HMD-008), and no code ends the WorkOS sessions of one device. |

Of HMD-051 (proposed): the site sleeps the hub of an account that is past due (private site plan, HUB-D2). The
deletion after 30 days and the warning emails are not built.

HM-D15 (a free hub that is not used: HMD-021, HMD-024) is decided by R-164. Open:

- HM-D2 (the usage line: HMD-017, HMD-018) and HM-D8 (the numbers of HMD-024 and HMD-026).
- HM-D11 and HM-D13; no requirement of this list waits for them.

### 6.8 The daemon of a computer at a hosted hub (R-206; the text is approved, R-266)

R-206 decides that the desktop application includes the daemon, and R-240 the four points that it left open. The text of each requirement below is proposed by the session that recorded the rulings. His words cover the substance; the exact text is in the list for one approval (Section 6.10). Section 7.1 has the facts.

- **HMD-052.** The desktop application for macOS and the AppImage for Linux must carry `anima-daemon`, built from the commit of the application and signed as the other programs of the bundle. A local build (`trial-bundle.sh`) must carry it too. Approved (R-266).
- **HMD-053.** When the application opens a hosted hub, at the sign-in and at each start, it must enrol the daemon for the computer it runs on and install it as a unit of the user: a `LaunchAgent` on macOS, a systemd user unit on Linux. It must not ask for an administrator password. It must do nothing when the daemon of this computer is installed and enrolled at this hub. When a step fails, the device of this computer must say which step failed, with a button that tries again; the application must not try again by itself more than once for each start. Approved (R-266).
- **HMD-054.** The daemon of HMD-053 must reach the hub only through the Unix socket of the link of this computer (K8 Section 1, R-172). The link of HMD-058 must make the socket. The daemon must send nothing to a TCP port. Before each request the daemon must check the peer of the socket (K8 Section 1): its own user, and on macOS the Developer ID signature of the team of the release. Approved (R-266); the check of the peer was added by R-317 (made overnight by the orchestrator, not yet confirmed).
- **HMD-055.** When the application starts and the daemon that it carries is newer than the installed one, it must replace the installed copy and start the unit again, with no new enrolment. It must never install an older daemon over a newer one. Approved (R-266).
- **HMD-056.** When the person signs out of the hosted hub on a computer, or turns the daemon off in Settings, the application must stop and remove the unit, remove the copy of the daemon and the token of the daemon, and revoke the daemon at the hub. When the hub cannot be reached, it must still remove what is on the computer and say that the hub still lists the daemon. Approved (R-266).
- **HMD-057.** The installation of HMD-053 must turn on only what the daemon reports today: the metrics, the tool inventory (CAP-029) and the use counts of the AI agent programs (AIS-018, counts only). It must turn on no collector source: a source that reads the text of a file stays off until the person turns it on, with one of the three folder modes of COL-006 (R-166). The first run must say in one sentence what the daemon reports. Approved (R-266).
- **HMD-058.** On a computer that is signed in to a hosted hub, the link of the computer must run as a unit of the user (a `LaunchAgent` on macOS, a systemd user unit on Linux) that starts at the login, so that the daemon reports while the person is logged in and the application is closed (R-240 a). The application must use that link and must not start a second one. The installation, the update and the removal of the unit must follow HMD-053, HMD-055 and HMD-056. No administrator password. Approved (R-266).

### 6.9 A hosted hub in a browser at `hub.anima.ing` (R-239; the text is approved, R-266)

R-239 holds the eight answers of the operator. [hosted-web-hub.md](hosted-web-hub.md) has the options, the flow and the lists for the other repositories. The text of each requirement below is proposed; the exact text is in the list for one approval (Section 6.10).

- **HMD-059.** `https://hub.anima.ing` must be the one address of the hosted hubs in a browser. It must show nothing of a hub to a browser that is not signed in: it must send that browser to the sign-in of the Anima.ing account and take it back after the sign-in. Approved (R-266).
- **HMD-060.** After each sign-in and each sign-up at the account site, the site must send the browser to `hub.anima.ing`, unless the request names a page of the account to come back to. Approved (R-266).
- **HMD-061.** The gateway at `hub.anima.ing` must only route: it finds the hub of the account and passes the browser to it. Each hub must set and check its own browser session (form A1). A hub must make a browser session only on a request of the cloud for the account of the hub, signed with the cloud key, as it makes an invite of a device. This is a second form of the way in by the account; HMD-038 stays: the hub has no password that a person knows. Approved (R-266).
- **HMD-062.** A browser session of a hosted hub must end after 30 minutes with no request and at the latest 12 hours after the sign-in. The account page must list the open browser sessions and must be able to end each one. The sign-in must limit the attempts. At first the sign-in is by password or by the sign-on provider, with no second factor (R-239, answer 2). HMD-006 stays: when it is built, it applies in a browser as in the application. Approved (R-266).
- **HMD-063.** With a session of the gateway, the browser must show one of: "Your hub is starting" while the hub is made or wakes; the hub; a page for a paused or a deleted hub with one button; the hub with the notice to pay for an account that is past due; a page with plain words and "Try again" when no session of the hub can be made. Approved (R-266).
- **HMD-064.** An open browser session must count as use of the hub for HMD-024, and a browser sign-in as a sign-in for HMD-021. Approved (R-266).
- **HMD-065.** Browser access must be part of each hosted plan, the free plan too. Approved (R-266).
- **HMD-066.** A browser may be the first sign-in of an account. The hub is then made on that visit, and its first page must offer the application. Approved (R-266).
- **HMD-067.** Before a person other than the operator can use `hub.anima.ing`, these must be true: the review of the security of the gateway and of the browser session of the hub is done and its findings of the class "must correct" are corrected; HMD-062 is built; the gateway keeps no body of a request and gives the staff no session (HM-R8). A second factor at the browser sign-in is a later step; it is not a condition of this requirement. Approved (R-266).
- **HMD-068.** The connection of a hub to GitHub must be made once for the account: after it, each device and each browser of the account uses it, and no second sign-in to GitHub is asked for it. The callback of Connect GitHub is `<the hub's public origin>/connect/github/created`, and its setup address is `<the hub's public origin>/connect/github/installed`. For a hosted hub the public origin is the hub's own address, `https://<hub id>.hub.anima.ing` (anima-cloud AC-D45). An App that was made while each hub was at `https://hub.anima.ing` keeps those addresses: the door sends a browser that opens a page at `https://hub.anima.ing/connect/github…` on to the address of its own hub, with the path and the query kept, after a sign-in at the account site if the browser has none (anima-cloud ACL-048). Only a page load (a GET that navigates) is sent on; each other request at `https://hub.anima.ing` gets the answer 401. The App has no webhook and no OAuth callback; a webhook needs a route of the door first. Approved (R-266); changed by the operator's ruling "An address per hub" (AC-D45 of anima-cloud, recorded in R-304).
- **HMD-069.** The pool tells a hub its public origin (anima-cloud ACL-049): its own address, `https://<hub id>.hub.anima.ing`, which the hub gets as `ANIMA_PUBLIC_ORIGIN`. `https://hub.anima.ing` shows no hub; it sends a signed-in person to the hub of that person. Approved (R-266); changed by the operator's ruling "An address per hub" (AC-D45 of anima-cloud, recorded in R-304).
- **HMD-070.** A hub that runs in the link mode with no public origin of its own must refuse to start the Connect GitHub flow, with words that say that this hub has no address for a browser, and must make no ticket. (Until HMD-069 is true for a hosted hub, and for the hub of the one-click installation.) Approved (R-266).

### 6.10 The list for one approval (answered, R-266)

Answered on 2026-11-20: "Approve all but HMD-073". HMD-052 to HMD-072 and HMD-074 are approved as written. The card named two numbers for his eye, the 30 minutes with no request and the 12 hours of a browser session (HMD-062); he changed neither. HMD-073 is not approved: R-267 changes it. The table below is the list as it was put to him.

His words (R-206, R-239, R-240) decide the substance of each requirement below. The rules ask for his approval of the text before a task is built from it (PLN-007). One answer can approve all: "Approve HMD-052 to HMD-074 as written", or the same with the numbers that he wants changed.

| Requirement | In one line | The ruling that covers its substance | A point of the text that is not his word |
| --- | --- | --- | --- |
| HMD-052 | The application carries `anima-daemon`, the local build too | R-206 | None |
| HMD-053 | Enrolment and installation at the sign-in, a unit of the user, no administrator password, no question | R-206, R-240 b | At most one try again for each start |
| HMD-054 | The daemon reaches the hub only through the socket of the link | R-206 (A names the socket), R-172 | None |
| HMD-055 | The daemon is updated with the application, never to an older one | R-206 | "Never an older one" |
| HMD-056 | Removal at the sign-out and by the switch in Settings | R-240 b (the switch) | The removal at the sign-out; what occurs when the hub cannot be reached |
| HMD-057 | Only metrics, tool inventory and use counts; no collector source; one sentence | R-240 b (the sentence), R-166 | The list of what is turned on |
| HMD-058 | The link runs as a unit of the user | R-240 a | Lingering is not turned on, on Linux |
| HMD-059 | One address, always a sign-in | R-239, his words on the flow | None |
| HMD-060 | The site sends the browser to `hub.anima.ing` after a sign-in or a sign-up | R-239, his words on the flow | The exception for a named page of the account |
| HMD-061 | The gateway routes, each hub checks its own session | R-239 (1) | The cloud key as the proof of the request |
| HMD-062 | The life of a session, the list of sessions, the limit of attempts; no second factor at first | R-239 (2) | The numbers 30 minutes and 12 hours. The orchestrating session told him that these protections stay; he did not object |
| HMD-063 | The pages for each state of the hub | R-239, the flow | The words of each page |
| HMD-064 | A browser session counts as use and as a sign-in | R-239 (7) | None |
| HMD-065 | Each hosted plan, the free one too | R-239 (4) | "The free one too" is the reading of the orchestrating session of his words "all hosted plans"; it told him so |
| HMD-066 | A browser may be the first sign-in | R-239 (8) | None |
| HMD-067 | What must be true before other people use it | R-239 (2), (3) | The list of conditions |
| HMD-068 | GitHub is connected once for the account, and it works on a hosted hub | R-239 (6) | The two requirements are the reading of the orchestrating session of his words; it told him so |
| HMD-069 | The pool sets the public origin of each hosted hub | Follows from HMD-068 | All of it |
| HMD-070 | A refusal with plain words until then | Not his word. A step for the days before the gateway exists, so that no ticket goes to the old hub | All of it. It changes K-E1 by one refusal |
| HMD-071 | The daemon of the hub reports only figures of its container | His words on the hub's row; HMD-046 (R-142) | The whole text: it is the way to meet HMD-046 with nothing of the server in it |
| HMD-072 | The disk is the bytes of the data of the hub, with no total | The same | It changes HMD-046 in one point: no disk percentage on the row |
| HMD-073 | What the row shows, and that the plan and the hours are on the account page | The same; HM-D19 is open | All of it |
| HMD-074 | The hub learns nothing of another hub or of the server | The rule that the orchestrating session gave | All of it |

### 6.11 The row `Hub` of a hosted hub: its metrics and its use (HMD-071, HMD-072 and HMD-074 approved, R-266; HMD-073 approved in form B, R-304)

The operator, 2026-11-20, first-hand to the orchestrating session, after the metrics of his Mac came back: "and the hub that should have metrics (and usage maybe more importantly as well)". The row `Hub` of a hosted hub shows no metrics today.

What exists:

- HMD-046 (approved, R-142) asks for the processor, the memory and the disk of the hub on that row, "read by the daemon in the container of the hub"; its task HM-T10 is not started.
- The daemon reads six files of `/proc`, `df` and `lsblk`. In a container these can show the server and not the hub: the memory and the processors of the server, its drives, its network counts. The pool session read its records for this section (2026-11-20; nothing was run on a server): whether a hub sees its own figures in `/proc` was never checked; the memory limit of a hub is a hard limit of its container; the processor of a hub has no hard limit that the container can read (it has a count of processors that it may use, and a share under load); the quota of the disk is enforced, but the file system that the hub sees is the one of the whole pool, so its total and its free space are not those of the hub, and the free space moves when other hubs write.
- The pool and the account site already hold the plan of a hub, and the sums of its hours awake and asleep with the amount for each month. The hub holds none of it and asks the pool nothing.

Proposed requirements. They change how HMD-046 is met, not what it asks for, except in one point: the disk.

- **HMD-071.** The daemon in the container of a hosted hub must report only figures of that container. Memory: the use of the container against its own limit. Processor: the processor time of the container against the count of processors that the container may use, and against a hard limit where the container has one. It must not send a figure of the server: no memory or processor count of the server, no load average, no list of drives, no network count of an interface of the server. Approved (R-266).
- **HMD-072.** For the disk, the hub must report the bytes of its own data (its database and its files), which it measures itself. It must not report the total or the free space of the file system: they are those of the pool, and the free space shows what other hubs do. Approved (R-266).
- **HMD-073.** The row `Hub` must show memory as used of its limit and the processor as a share of the processors that the hub may use. The page of the hub must show, besides those: the size of the data of the hub (HMD-072); what the hub keeps (the count of devices, the count of checks, the days of history); and, for the account and the month of now: the name of the plan, the disk that the plan counts as used against the limit of the plan, the hours awake and asleep, and the amount so far. "Data of your hub" (what the hub measures) and "disk used of the plan" (what the quota counts) are two figures and must not be mixed; with no used figure from the pool, the page shows the limit and no percentage. The figures of the account are for the account and the month, not for one hub; an account has one hub today. Beside the amount the page must say: "So far this month, before tax. This is an estimate, not a bill. Your invoice arrives after the month ends." On a plan that is not charged the page must show the hours and "Nothing is charged on this plan" in the place of an amount. For an account that owes, the page must point to the account page and must not show what is owed as part of this month. The page must show the time of the figures. When the figures of the account cannot be read, the page must say "Not available just now" in their place, and the rest of the page must show; with no sign-in of the account it must say so in their place. The page must take the figures of the account from the account, not from the hub: in the desktop application through a route of the account site, with the sign-in of the account that the application holds; in a browser at the address of the hub through a path of the gateway on the same origin, for the account of its session. Both must give the answer of the pool with no change and in one form, which the contract defines once. The hub holds no figure of the plan, of the hours or of an amount. The figures must be those of the account of the hub only, read-only; nothing of another account or of the server. A fault of the hub must not be able to change what the account is charged: the amount to pay comes from the usage record of the pool, which no hub reads. Approved in form B (R-304); the text of form A of Section 6.12 is not part of it.
- **HMD-074.** A hosted hub must learn nothing about another hub or about the server through its metrics. A test must give the daemon the files of a server beside those of a container and show that no figure of the server is in a batch. Approved (R-266).

What "use" of the hub can mean, for the question HM-D19:

| Meaning | Where it is today | Where it would show |
| --- | --- | --- |
| Use against the limits of the plan: memory, processor, the size of the data | Nowhere; HMD-071 and HMD-072 give it | The row `Hub` and its page |
| The hours awake and asleep (R-164: a free hub sleeps), and the amount for the month | The pool has the sums for each account and month; whether the account page shows them is for the session of the site | The account page |
| The use of the AI agent programs on his computers | The page Agent usage | Agent usage; the page of the hub could link to it |
| What the hub keeps: the count of devices and checks, the days of history | In the hub, not shown as one figure | The page of the hub, if he wants it |

### 6.12 HMD-073: the two forms, for one answer of the operator (2026-11-20)

R-267: he selected "Hours and amount on the hub's page", on a card that said "The hub must be told billing figures". The orchestrating session asked for the design with the least exposure and for the alternative in which the hub is told nothing. The sessions of the pool and of the site answered on 2026-11-20; nothing of this is built in any repository.

Facts from those two sessions:

- The pool computes the amount: it meters, prices and makes the invoice. It already has, for an account and a month, the seconds awake and asleep and the amount before tax. The site holds none of these figures and does not call that answer yet.
- The pool knows the disk limit of a hub. The bytes that the quota counts as used are probably in a listing that the pool already reads; that was never read on a server with the quota, so it is not verified.
- In form A the pool can push to each running hub at make, at wake and on a timer; a sleeping hub gets figures at its wake. The person is the administrator inside the container of the hub, so "in memory only" is a rule for the program, not something that can be enforced there; that is acceptable because the figures are their own.
- In form B the gateway can answer a path on the same origin for the account of its session, and the site can add one route for the application, in the pattern of its two existing routes. The request names no account and no hub, so nothing of another account can be asked for.
- In both forms the charge is safe: it comes from the usage record of the pool.

| | Form A: the hub is told | Form B: the hub is told nothing |
| --- | --- | --- |
| What he selected | This one | The alternative |
| Where a figure of money is | In the pool, and a copy in the memory of each running hub | In the pool only |
| A faulty or changed hub | Can show a wrong amount under the name of the business; the person cannot tell | Cannot: the figure comes from where the invoice comes from |
| How old the figures are | Up to 15 minutes; none after a restart until the next push; the page shows their time | Read when the page opens; a short cache |
| A hub that sleeps | Has no figures until it wakes | The account can still be shown what it used |
| The command line and an MCP tool | Can read the figures from the hub, as each other figure | Cannot, unless they sign in to the account, which they do not do today (OD-25) |
| What is new | A call of the pool to the hub (K1, the hosted contract), a timer in the pool | A route of the site for the application, a path of the gateway for the browser, one answer form for both, one more read for the token of the gateway |
| A client with no sign-in of the account | Sees the figures | Sees none, which is right for a hub that is not hosted |

The disk: HMD-072 (approved) says that the hub reports the bytes of its own data with no total. With the limit of the plan on the page, two figures are shown and must not be mixed: "data of your hub" (what the hub measures: its database and its files) and "disk used of the plan" (what the quota counts, the system of the hub included, against the limit). The second comes from the pool in each form. So HMD-072 stays as it is for the first figure, and the row `Hub` still shows no percentage of a file system. A percentage of the plan is shown only on the page, from the figure of the pool. This is true only if the pool can read the used bytes; if it cannot, the page shows the limit and the data of the hub, and no percentage.

Recommendation of the session that wrote this, with the sessions of the pool and of the site: form B for all the figures of the account, the disk of the plan too. The pool session's point: the disk figures can travel by B as well, so nothing forces a figure into the hub. Form A is buildable and safe for the charge; what it buys is one source for each client, the command line too, and a hub that could warn near its disk limit with no page open. A mixed form (B for the hours and the amount, A for the two disk figures only) gives that warning and keeps money out of the hub; it costs both sets of new parts.

The one question for him: "HMD-073 in form A, as you selected (the hub is told), in form B (the page asks the account, the hub is told nothing), or mixed (the hub is told only its two disk figures)?"

Answered on 2026-11-20 (R-304): "The page asks the account (Recommended)", form B. HMD-073 in Section 6.11 has the approved text.

### 6.13 The relay of a hosted hub (approved, R-454; 2026-11-25)

State: approved (R-454). Nothing of this section is built yet. The operator's words were given
in the chat of Anima Company & Legal Bot on 2026-11-25 at about 10:59 AM ET
(America/New_York) and were relayed by that bot, not first-hand in the session that records
them. HM-D21 to HM-D28 are decided (Section 7). On 2026-12-03 R-670 reverses HM-D21: a free
hosted hub also uses the relay of Anima.ing. The new requirement texts below are approved (HM-D34, R-672);
a free hosted hub moves only once the relay counts and slows it (HM-T66, HM-T67). The tasks are HM-T43 to HM-T54 (Section 8,
Section 8.3). The mockup is
[hosted-relay/index.html](../mockup/hosted-relay/index.html).

**Purpose.** A hosted hub, paid or free, reaches its devices through a relay that Anima.ing
runs, not through the shared public relays of the default relay map (R-670, which
reverses HM-D21). A free hosted hub has a monthly allowance there and is slower after it. The
free hub in the application stays on the shared relays until the relay counts each hub, and the
client says so (HMD-087). HM-D36 was changed after that (R-674): the application is to ask the person
first (HMD-099, proposed). The link already lets an operator set a relay of their own (LNK-007). This
section applies that capability to each hosted hub: the pool service gives the relay,
the hub moves to it with no device that drops off, and the person can see which relay their
hub uses.

#### 6.13.1 What the code does today (read on 2026-11-24)

Read at `dev` `20db884f7` of this repository, and at the `main` of the private pool service on
the same day. Each line names its file.

| Fact | Evidence |
| --- | --- |
| `anima-link hub -relay HOST[:PORT]` saves an operator-run relay before the first start. The port is 443 when it is not given. The relay is one host name in region 900. | `link/cmd/anima-link/hub.go` (`chooseRelay`), `link/tunnel/relay.go` (`OwnRelay`) |
| `-relay` is for the first start only. When the hub has a saved relay and `-relay` names another one, the link does not start (`errRelayIsSet`). `-replace-relay` takes the new relay by force, and the devices cannot follow. | `link/cmd/anima-link/hub.go` |
| With no `-relay`, the first start takes the nearest region of the default relay map and saves it, so the address stays the same (LNK-001). The default map is Tailcat's `DefaultDERPMapURL`, `https://tailcat.dev/derpmap.json`, which names shared public relays. | `link/cmd/anima-link/hub.go` (`startHubLink`), `link/hublink/hublink.go` (`RelayMapURL`), `link/tunnel/hub.go`; Tailcat `tailcat.go` at the pinned commit `e00cdde6` |
| `relay.announce` saves the next relay and offers the next address on the notice port. `relay.switch` makes it the relay and stops the link. A device reads the notice each 5 minutes. After 3 failed pings it tries the announced address, and it moves only when the hub answers there. | `link/cmd/anima-link/relayverbs.go`, `link/hublink/notice.go`, `link/devicelink/relaychange.go`, `docs/procedures/setup/link.md` Section 6 |
| A device that was not connected while the hub announced does not know the new address. It needs a new invite or a DNS name (`-hub-name`). A DNS name shows the address, which holds the pre-shared key. | `link/devicelink/relaychange.go`, `docs/procedures/setup/link.md` Section 6 |
| At each start the hub sends a message to itself through its relay. A relay that refuses the hub is an error at start (`ErrRelay`). | `link/tunnel/hub.go` (`checkRelay`) |
| `anima-local-hub` starts `anima-link hub -state DIR -target SOCKET` with no `-relay`, and has no option for a relay. | `crates/anima-local-hub/src/members.rs` (`link`, `Pool`) |
| The relay verbs are only on the control socket of the link. The hub API, the command line, the MCP server and the client do not show the hub's own relay. They show only the relay of each relayed device (`LinkDevice.relay`). | `crates/hub/src/fleet/link/graphql.rs`, `contracts/schema.graphql` |
| The private pool service passes no relay to a hub: neither its unit of the hub image nor its launch of a hub names one, and it holds no configuration of a relay server. Its image build script only builds the programs; a relay option belongs in the unit and the launch, not in the build. | Read on 2026-11-24 in the private repository |
| Which relay each hub on the first pool host uses now. | **Not verified.** No session read the state of a live hub. Task T40 of the pool service checks it. |

#### 6.13.2 Reviews

**Scope.** In: paid hosted hubs and free hosted hubs (R-670); the relay option of `anima-local-hub`; a relay of two nodes
(HM-D22); the move of a paid hub that exists; the relay row in the client; the read of the
relay in the hub API, the command line and MCP (CMD-030); the log of the relay as a product
requirement; the steps for a self-hosted operator. Out: the free hub in the application (HM-D36); Headscale and the VPN (VPN-*); a
relay map of our own (Section 6.13.4 explains why a list of nodes is enough); the deployment
of the relay nodes, which the private pool service plans.

**Trust boundary.** Tailcat carries WireGuard tunnels. The traffic between a device and its
hub is encrypted end to end, with a pre-shared key added (Tailcat `README.md`; LNK-001). A
relay forwards packets by the public key of their destination and cannot read them. A relay
sees metadata: the node public key of the hub and of each device, the IP address and port of
each, the time of each connection, and the number and size of packets. An Anima.ing relay
thus moves this metadata from a third party to Anima.ing. The relay never gets the hub address
text, the pre-shared key or an invite. A relay that is broken into can drop or delay traffic,
and can log metadata; it cannot open a session (LNK-002 still applies on the hub). A relay
admits each client that connects unless it checks keys. The review of HM-T44
([security-findings.md](../security-findings.md), 2026-12-03) read the pinned `derper`: with
`-verify-client-url` the link of today does not start, and the pool service has no key of a
device (SF-401). R-671 (2026-12-03) decides HM-D30: the relay of Anima.ing admits only keys that it knows (Section
6.13.6).

**Failure modes.**

| Case | What occurs | Answer in this plan |
| --- | --- | --- |
| A relay node is down | Relayed devices lose the hub. A device on a direct path keeps its tunnel. A new connection needs the relay for its first packets. | Two nodes in one relay (HMD-077, HM-D22). A node has a DNS name, so a new server takes its place with no address change (HMD-078). Monitoring (HMD-085). |
| The relay is down when a hub starts | The start check fails (`ErrRelay`) and the link does not start. `anima-local-hub` starts the link again. | No change. The hub row shows the link as down. |
| The move stops between announce and switch | The next relay is saved (`NextRelay`) and is announced again at the next start. | The hub ends the move by itself (HMD-079, HMD-080). |
| The new relay does not work after the switch | The link cannot start, and no verb can run. No device moved, because a device moves only when the hub answers at the new address. | The hub goes back to its previous relay by itself (HMD-081). |
| A device was off during the whole move | It knows only the old address. A new invite through the account gives nothing when the device is on the link already. | The account gives a signed-in device the current address (HMD-082). |
| The pool host is out | Both relay nodes and the hubs on that host are down. Relayed devices of those hubs lose the hub. A device on a direct path to a hub that is still up keeps its tunnel. | The two nodes run on the pool host itself (HM-D23, R-454). They do not give a second location or a second failure domain. The decision is not changed. |
| A hub sends a flood | The relay is shared by the hubs of one pool host. One hub can slow the others. | A limit for each client on the relay (HMD-085). At the pinned version `derper` limits only the bytes that each connection sends; it has no limit of connections for each client (SF-398, SF-397). |
| The relay controller does not answer | The relay admits no new connection, also not at the start of a hub (it fails closed). A connection that is open stays. | The controller runs on the pool host beside the nodes, so it is in the same failure domain (HM-D23). It is monitored (HMD-093, proposed). |
| The hub and a device are on different nodes of one relay | They do not reach each other through the relay. | The two nodes must be a mesh, which is part of the deployment of the pool service (SF-400). The client of the relay skips a node only when its TCP connection fails. |

**Placement and risk (HM-D22, HM-D23, R-454).** The relay has two nodes from the start, and
both run on the pool host itself. That choice does not give a second location or a second
failure domain: when the pool host is down, both nodes are down, and the hubs on that host
are down too. The two nodes still let a device try the other node when one node fails and
the host stays up (HMD-077). The decision is not changed.

**Capacity.** Only relayed traffic goes through the relay; a direct path does not. The spike
measured about 4 to 9 Mbit/s at 40 ms and under 1 Mbit/s at 160 ms on a relayed path
(spike-link.md Section 8, item 9). The capacity of a
node is not measured. R-670 adds the relayed traffic of free hosted hubs to the two nodes on the pool host (SF-397).
[NEEDS CLARIFICATION: the load test of the pool (shared-pool-hosting.md) must add relayed
traffic for each hub; task T41 of the pool service sets the size of a node.]

**Monitoring.** An HTTPS check of each node from outside the pool, the expiry of its
certificate, and the number of connections and bytes for each second of each node (HMD-085).
The hub reports its own relay and an event at each relay change (HMD-079, HMD-083).

**Blast radius on shared contracts.** The link contract (LNK-007) changes in two places: a
relay can have more than one node, and a start with a different relay moves the hub in place of
an error. The application and a self-hosted hub keep today's behaviour when they give no
relay. The hub API gets one new read (`linkRelay`), and no write: a person cannot change the
relay of a hosted hub. The access answer of the account gets one new field for the address
(HMD-082). Each change of a contract needs a ruling (CON-001); task HM-T43 wrote the texts, approved by R-667. R-671 adds one more
contract, [hosted-relay-keys.md](../../contracts/hosted-relay-keys.md), approved as written (HM-D39).

#### 6.13.3 Requirements (approved, R-454; changes approved, R-672)

- **HMD-075.** A paid hosted hub must use a relay that Anima.ing runs. After the pool service
  gives a paid hosted hub its relay, that hub must not use a relay of the default relay map
  and must not fetch that map. A free hosted hub, and the free hub in the application, keep
  the shared relays of the default map, and the client discloses that (HMD-087). Approved
  (R-454, HM-D21).
  *New text, approved (R-670; HM-D34, R-672):* A hosted hub, paid or free, must use by default a relay that
  Anima.ing runs. After the pool service gives a hosted hub that relay, the hub must not use a relay of
  the default relay map and must not fetch that map, unless its owner selects the public relays
  (HMD-092). A free hosted hub has a monthly allowance of relayed bytes on that relay. Above it the
  relay must slow the relayed traffic of that hub, and must not cut it off. The size of the allowance
  is not in this repository (R-434).
  *Added by R-672 (HM-D34, HM-D36):* a free hosted hub keeps the shared relays of the default map until the
  relay counts the relayed bytes of each hub and slows a hub above its allowance (HM-T66, HM-T67). Paid hosted
  hubs move first. The free hub in the application keeps the shared relays and discloses it (HMD-087). From the
  same time, the application hub of a signed-in person uses the relay of Anima.ing with the free allowance.
  *Proposed (R-674; HM-D41):* HMD-099 takes the place of the last two sentences, about the free hub in the
  application.
- **HMD-076.** `anima-local-hub run` must take the option `--link-relay RELAY` and pass it to
  `anima-link hub` as `-relay`. RELAY is one or more `HOST[:PORT]`, with a comma between them.
  The pool service gives the option at the launch of each paid hosted hub, as it gives the
  origin (HMD-069). A free hosted hub is launched with no option. With no option, the hub and
  the link do as they do today. Approved (R-454).
  *New text, approved (R-670; HM-D34, R-672):* In place of the sentences from "The pool service gives" to
  "launched with no option": the pool service gives the option at the launch of each hosted hub, paid
  or free, as it gives the origin (HMD-069).
  *Added by R-672 (HM-D34):* a free hosted hub gets the option only from the time that HMD-075 gives.
- **HMD-077.** A relay must be able to have two or more nodes in one region (Tailcat accepts a
  list of host names). `-relay` and `relay.announce` must take the list. Two relays are the same
  relay only when their lists of nodes are the same. A device must try the next node when one
  node does not answer, with no change of the hub address. The relay of a paid hosted hub has
  two nodes from the start (HM-D22). Both nodes run on the pool host itself (HM-D23); see the
  risk line in Section 6.13.2. Approved (R-454).
- **HMD-078.** Each node of the relay of a paid hosted hub must have a DNS name and a TLS
  certificate for that name. The address of a hub must hold the name, not an IP address, so
  that a node can move to a new server with no change of the hub address. Approved (R-454).
- **HMD-079.** When the relay that the link is given is not the relay that it saved, the link
  must not stop with an error. It must start on its saved relay, announce the given relay
  (`relay.announce`), and switch at the end of the move (HMD-080). The hub must write one event
  when a move starts, one when it ends and one when it goes back (HMD-081). `-replace-relay`
  stays the way to take a relay by force. Approved (R-454, HM-D25).
- **HMD-080.** The hub must record which permitted devices read the notice of the next address.
  It must switch when each device that connected in the last 30 days has read it, or at the end
  of the announce period, whichever comes first. The announce period is 7 days. A paid hosted
  hub moves by itself when the pool service gives it the relay; the service gives it first to
  a test hub, then to the operator's hub, then to the rest of the paid hubs (HM-D25). Approved
  (R-454).
  *New text, approved (R-670; HM-D34, R-672):* In place of the sentence about the order of the move: a hosted hub
  moves by itself when the pool service gives it the relay; the service gives it first to a test hub,
  then to the operator's hub, then to the rest of the hosted hubs.
  *Added by R-672 (HM-D34):* the paid hubs move first; the free hubs from the time that HMD-075 gives.
- **HMD-081.** After a switch, if the link cannot start on the new relay three times in 10
  minutes, the hub must go back to the relay of before and write an event. The link must keep
  the relay of before until a device answers on the new relay. Approved (R-454).
- **HMD-082.** The account must be able to give a signed-in device of a hosted hub the current
  address of its hub, also when the device is on the link already. The device link must take
  that address only when it is the same hub (the same key, `SameHub`), as it takes an announced
  address. A device that missed a move then needs no new invite. The address must not be in a
  log (LNK-008). Approved (R-454, HM-D27).
- **HMD-083.** The hub must report its own relay: its name, the names of its nodes, whether it
  is the operator's relay or a shared relay, the next relay during a move and when the move
  started. The order is CMD-030: the GraphQL read `linkRelay` in the hub API, then the command
  `anima link relay`, then the MCP read `link_relay`, then a row in the client. On a hosted hub
  the row is read-only. Approved (R-454).
- **HMD-084.** The relay of a paid hosted hub must keep a log of connection events only: the
  time, the node public key, the client IP address and port, the bytes and the reason of the
  end. It must keep the log for 30 days and then delete it. It must not log a packet. The log
  is on the retention list of the pool service. Approved (R-454, HM-D24).
  *New text, approved (R-670; HM-D34, R-672):* "The relay of a paid hosted hub" becomes "the relay of Anima.ing".
  For the allowance of HMD-075 the relay also keeps, for each free hub, the sum of its relayed bytes in
  the month, and no other data.
- **HMD-085.** Each node of the relay must have a limit of connections and of bytes for each
  client, set by the operator of the relay, and must be monitored from outside the pool: an
  HTTPS check, the expiry of the certificate, and the connections and bytes of each node. A node
  that is down must send a notification to the operator. Approved (R-454).
- **HMD-086.** The operator of a self-hosted hub must be able to run their own relay. The setup
  procedure of the link (`docs/procedures/setup/link.md`) must give the steps: `derper` with a
  DNS name and a certificate, its STUN port, `-relay` of the link and `--link-relay` of
  `anima-local-hub`. Approved (R-454, HM-D26).
- **HMD-087.** The client must show on the relay row which kind of relay the hub uses: the
  Anima.ing relay, the operator's own relay, or a shared public relay. For a shared public
  relay (a free hosted hub, or the free hub in the application) it must say in one sentence
  that a public relay that Anima.ing does not run carries the relayed traffic, encrypted.
  Approved (R-454, HM-D21).
  *New text, approved (R-670; HM-D34, R-672):* In place of "(a free hosted hub, or the free hub in the
  application)": (the free hub in the application, or a hub whose owner selected the public relays).
  *Proposed (R-674; HM-D41):* in place of that parenthesis: (a hub whose owner selected the public relays,
  the hub in the application included).
- **HMD-092.** (HM-D34, R-672: approved together with its contract text,
  [hosted-relay-choice.md](../../contracts/hosted-relay-choice.md), which is approved as written (HM-D40,
  R-672).) A hosted hub must use the public relays
  of the default relay map only when its owner selects them. The choice must be in an advanced part of
  the settings. A change moves the hub as HMD-079 to HMD-081 give. This needs a write in the hub API,
  which the contract text of HM-T43 does not have (CON-001).
- **HMD-099.** (Proposed: R-674; HM-D41.) The hub in the application must use no relay of the default relay
  map until the person picks it. Before that hub first uses a relay, the application must ask, with nothing
  preselected: the public relays, shown with the warning of HUB-009, or a free hosted plan. An application that
  already uses a public relay when this is built must ask the same once, and may keep that relay until the person
  answers. The relay of Anima.ing works for free hubs once it checks keys, counts and slows each hub (HM-T64,
  HM-T66, HM-T67) and a hub can be registered (HM-D38; its texts are not written). Until then the question must say
  that a free hosted plan uses the public relays too (HMD-075). From then on, the question also offers that relay,
  with a sign-in, to a person who is not signed in, and the hub of a signed-in person must use it with the free
  allowance with no question, also when the person picked the public relays while it was not a choice. The person
  must be able to change this in the advanced settings. A change of relay moves the hub as HMD-079 to HMD-081 give.

#### 6.13.4 Why a list of nodes and not a relay map of our own

The hub address holds its relay region (LNK-001). Tailcat can also take a map from a URL of our
own (`DERPMapURL`). A map gives a choice of regions at the first start only; after that the
address names one region. A map also adds one more server that each hub and device must reach.
A list of nodes in the one region of the address gives the same redundancy with no new
server. Thus HMD-077 uses a list, and the default map stays for a hub whose owner selects it (R-670; for the hub in the application, R-674).

#### 6.13.5 The relay row (HMD-083, HMD-087)

The mockup is [hosted-relay/index.html](../mockup/hosted-relay/index.html). In short:

```text
Hub . Link
+----------------+-----------------------------------------------+-----------+
| Relay          | Anima.ing relay                               | (*) Up    |
|                | Set by Anima.ing for this hosted hub.         |           |
| Nodes          | relay-a.example.net:443, relay-b.example.net  | 2 of 2    |
| Devices        | 3 direct, 1 relayed                           |           |
+----------------+-----------------------------------------------+-----------+
During a move:  Relay  "Moving to the Anima.ing relay"  3 of 4 devices told
```

#### 6.13.6 The relay admits only known keys (R-671; approved, HM-D39)

R-671 decides HM-D30. Three things stop a relay that checks keys today (SF-401): the start check of the hub uses a new
random key; a device joins with the key of its invite and later renews its key; and the pool service holds no key of a
device. The requirements below remove them. They are approved (R-671, HM-D39). The contract text is [hosted-relay-keys.md](../../contracts/hosted-relay-keys.md). It changes only by a
ruling (CON-001).

**A new flow of data.** The public keys of the devices of a hub, of its open invites and of its start check go from the
hub to the pool service. Today no key of a device leaves the hub. HMD-097 gives what is kept and when it is deleted, and
HMD-098 what the Privacy page says. The privacy notes of the operator can follow from these two.

**What counts by it.** The map of keys to hubs is also what the allowance of a free hosted hub (HMD-075, proposed) and
of a self-hosted hub (HM-D38) counts by. The count of bytes is not part of this section: `derper` at the pinned version
writes no log of connections (SF-399).

- **HMD-093.** Each node of the relay of Anima.ing must run `derper` with `-verify-client-url` of the relay
  controller and `-verify-client-url-fail-open=false`, so that it admits only a key that the controller holds, and no key
  when the controller does not answer. The controller must run on the pool host. The pool service must not give the
  relay to any hub before the check works there with a real hub and a real device (HM-T64). The host firewall must limit
  the bytes and the connections of each source address (SF-398), and the controller must be monitored as the nodes are
  (HMD-085).
- **HMD-094.** A hub that uses the relay of Anima.ing, hosted or self-hosted, must give the relay controller
  its own public key, the keys of its permitted devices, the keys of its open invites and the key of its start check, as
  [hosted-relay-keys.md](../../contracts/hosted-relay-keys.md) gives. It must withdraw a key when its device is removed or its key expires, and when its invite is used or
  ends.
- **HMD-095.** The start check of the link must use a key that follows from the private key of the hub, by a
  one-way derivation with a label of its own, in place of a new random key. The key must not follow from the public key
  or from the address of the hub.
- **HMD-096.** The hub must have the answer of the controller that it holds a new key before that key has to
  connect: before the hub gives out an invite, answers a join, or answers a renewal of a key (LNK-005). When the
  controller does not take the key, the hub must refuse that step and say why, and the device must keep its current key.
- **HMD-097.** The controller must keep for each key only the public key, its kind, its hub (and the account,
  if one exists), the end of an invite key and the time of the last report. It must delete a key when a report leaves it
  out, when its invite ends, 30 days after the last report of the hub, and when the hub or the account is deleted. The
  retention list of the pool service must name these keys. The controller must keep no name of a device, no IP address
  and no hub address.
- **HMD-098.** The Privacy page must hold this line: "A hub that uses the relay of Anima.ing sends Anima.ing
  the public keys of the hub, of its devices and of its open invites, so that the relay admits only them. Anima.ing
  deletes a key when the hub removes it, and at the latest 30 days after the last report of the hub." The page of the
  outbound connections must hold the connection of the link to the controller (UDOC-041, UDOC-043 of
  [user-documentation.md](user-documentation.md)).

### 6.14 Game-style meter of hosted limits (proposed, 2026-11-29)

Not approved. No R-nnn. This section owns the Anima.ing-owned quantities of the meter (hosted relay and hosted compute) and the tension with the hosted first run (HMD-037). The Usage look, the styles, accessibility and the provider-card rules are owned by [agent-threads.md](../proposals/agent-threads.md) Section 4.20 (row 4.24).

**What was read.** The vault brief “Game-Style Usage Meter”. anima `origin/dev` `4ae44677e`. anima-cloud `main` `f24b4d2` (read only).

#### Metering, checked at those commits

- The pool service counts running and asleep seconds of each hub, by size and plan, and can name the disk that a hub's quota counts. That is hosted compute time and disk, for the account usage API. The client card "Your hub" (HMD-017) is Not built. The usage line (HMD-018) is Not built. HM-D2 is still open; hub memory is not measured. **Not verified** that the live pool is writing those logs, or that any client already shows them.
- No code was found that counts relayed traffic per account, in anima or in anima-cloud. The private-relay plan already recorded this gap. A relay health bar that shipped today would be fake.
- Sleep versus always-on is a plan feature, not a spending bar, unless a numeric limit exists.

The presentation may not invent a price, an allowance figure, or a refill rule. Those stay in the documents that already own them. This section only requires that a bar follow a real reading, and that a missing reading omit the bar.

- **HMD-088.** The first Anima.ing-owned usage meter is hosted relay traffic and hosted compute (the use of the hub against its limits, HMD-017). Bundled model access is included only if or when Anima.ing bundles that product. Provider quota windows are not part of this meter. [NEEDS CLARIFICATION]: OD-THR119 of [agent-threads.md](../proposals/agent-threads.md).
- **HMD-089.** A relay-traffic bar is shown only when relayed traffic is measured per account. Until then the bar is omitted. The skin may follow a monthly reset once a real allowance and a real count exist. Continuous mid-month regeneration is a pricing change and is not added here.
- **HMD-090.** A compute bar is shown only when HMD-017 can present a real reading (hub time, disk, or another numeric limit that is already measured). It is not shown as a fake bar for sleep versus always-on.
- **HMD-091.** The look choice is not inside the hosted sign-in. After "Sign in", HMD-037 still forbids an invite, a hub address, a relay address, a hub password or a TOTP code, unless a later ruling amends it. The place of the optional look choice is HM-D32. [NEEDS CLARIFICATION]: HM-D32.

#### HM-D32 (open; not a ruling)

Anima Product Ideas relayed, on 2026-11-29, "Offer the look choice during onboarding." That is not first-hand in the planning session, and it is not a ruling. R-128 / HMD-037 already says the hosted first run is only the sign-in ("It should just be signing into your account").

**HM-D32.** Where is the look choice offered? (A) One optional, skippable step after sign-in. This needs a ruling that amends HMD-037 to allow that one step, and otherwise leaves HMD-037 in force. (B) A picker on the first visit to the dashboard or the Usage page, with the same choice also in Settings Appearance. This needs no amendment of HMD-037. [NEEDS CLARIFICATION].

Recommendation: **B**. R-128 is first-hand and in force. The professional view is the default, so the person can use the product as soon as sign-in finishes. The choice is still offered early, the first time they see Usage, and it remains in Settings. Option A is available if a tighter onboarding step is wanted, but it should be asked as an amendment, not assumed.

## 7. Open decisions

| ID | Decision | Facts | Proposal |
| --- | --- | --- | --- |
| HM-D1 | How can each free hub cost less than the paid hubs earn? | Estimates: a paid Solo hub earns about $13 a month after its hardware and the payment fee. A free always-on slice costs about $2 to $3. At a conversion of 1% to 3%, one paid hub carries 33 to 99 free hubs, so a free hub must cost less than about $0.13 to $0.40 a month. | Decided: HM-R6. The free hub sleeps. |
| HM-D8 | What does a hub that sleeps cost, and how fast does it start? | The cost is the disk of the hub and its share of memory while it is on. One hub with no device, on the first pool host on 2026-11-17 (the private service's plan, T5): 308 MiB of memory and 56 MiB of disk in use, a sleep in 1.3 seconds, a wake in 0.2 seconds, and about 10 seconds from a make to a ready hub. Not measured: a hub with devices, and many hubs on one host. | Measure on one pool host in step 5. Change the 15 minutes of HMD-024 and the 30 seconds of HMD-026 from the result. |
| HM-D2 | Where does the usage line sit? | Hub memory is not measured. | Set it after the load test of [shared-pool-hosting.md](shared-pool-hosting.md). |
| HM-D3 | Which identity service does the site use? | The operator planned single sign-on on the Vercel site. | Decided: HM-R9, WorkOS AuthKit. |
| HM-D9 | Which sign-in methods does AuthKit show? | AuthKit includes email and password, social sign-in, passkeys and magic auth (fact 7). The beachhead is agentic coders. The sign-in page of the site has three doors since 2026-11-17: GitHub, Google and email. The session that built the app reports that GitHub, Google and passkeys are not on in WorkOS Production. | GitHub, Google and email with a code; passkeys offered after the first sign-in. |
| HM-D10 | Do the sign-in pages use a domain of Anima.ing, for example `auth.anima.ing`? | A custom domain is $99 a month (fact 7). Without it the browser shows a WorkOS address during sign-in. | Not at the launch. Add it when the cost is small against revenue. |
| HM-D4 | Is the second factor (HMD-006) required for each account? | Without it, one stolen sign-on session opens each device of a hub. AuthKit includes multi-factor authentication at no extra price (fact 7). | Decided (R-159, operator, 2026-11-18: "C: required later"). The sign-in stays one step. A second factor is required before the first device with remote access is added, not for each account at the sign-in. The meaning of "remote access" is HM-D14. |
| HM-D5 | In which region is the first pool host? | The priced hosts are in the EU. No US host is priced. For the build and the first tests the operator rented a cloud server in the US on 2026-11-17; the host for paying customers is not decided. | Price a US host before the launch. |
| HM-D6 | Is the directory and billing code open source? | OR-5: not open source. The operator decided the same for the cloud on 2026-11-16 (fact 5). | Decided. No change. |
| HM-D13 | Does a public client need `client_secret` to refresh a WorkOS token, and does the device request take JSON or a form? | The CLI Auth guide sends the client ID only, as a form. The reference table of the refresh grant marks `client_secret` as required, and the device reference shows JSON. The shell sends forms with the client ID only. Checked against WorkOS Production on 2026-11-17 with no sign-in: the device request as a form with the client ID only answers 200 with a device code, a user code and the page; a refresh as a form with no secret and a wrong token answers 400 `invalid_grant` "Invalid refresh token", not a refusal of the client. | The forms of the shell stay. The refresh of a real token is step 4 of HT-022. Not ruled. |
| HM-D11 | How does the device list offer "Add this computer" for a computer that reaches its hosted hub only through the link (step 8 of Section 4.1)? | The offer needs a VPN address (`apps/client/src/lib/desktop/this-machine.ts`). The link carries streams from the device to the hub only. | Add a path from the hub to the device through the link, then offer the computer by its link key. Not ruled. The operator saw the empty device list after the first real sign-in (2026-11-17: "the device doesn't auto add it should and the hub is not there as the default device"): the computer that signs in must be added with no step, and the hub must be in the list. |
| HM-D12 | What must the phone app have before a phone can use "Sign in"? | Phones use the same claim join (a dependency, not a different design): the link library in the app (MOB-031, MOB-032) with the same `link_join`, `link_status` and `link_leave` commands (MOB-002), which turn on `deviceLink`. Not built: no phone has joined a hub (M1-4), the link in the mobile shell is on hold (M3-1, 2026-11-16), and phones have no key store (M5-1 deferred), so the hub token and the refresh token (HMD-034) are in memory only. On iOS the link stops in the background (MOB-036), so a phone must reconnect with its kept link state and token, with no new claim: the key store is required there. The relay path from a phone is not tested. | Build M5-1 with M3-1. Not ruled. |
| HM-D7 | Who reviews the security of the pool and of the grant path before the launch? | The pool proposal asks for a review before paying customers. HM-R2 adds the grant path. | Decided (R-159, operator, 2026-11-18): option D, "no review; rely on the design and the tests". No person from outside reviews the pool or the path from the account to a device before the launch. Consequence: no text for a customer may say or imply that a person reviewed the isolation (HMD-015). |
| HM-D14 | What is "remote access" in the rule of the second factor (HM-D4, R-159)? | The row `Hub` of a hosted hub is in the device list from the start (HMD-045), and the computer that signs in is added with no step (HMD-044); neither has a session at that moment. A device has remote access when the hub can open a session on it: SSH, VNC or RDP. For a computer of the link that is the moment when its person turns a port on (HMD-049). For a device on a network that is the moment when a protocol or a credential is added to it. | Decided (R-163, operator, 2026-11-18: "Approve both"): an account needs a second factor before (1) a port of a computer of the link is turned on, and (2) SSH, VNC, RDP or a credential is added to a device of the hub. The rows of HMD-044 and HMD-045 and the check `Connected` need none. |
| HM-D15 | What occurs to a free hub that is not used? | HMD-021 pauses a free hub after 60 days with no sign-in and deletes it after a warning. HMD-024 stops it after 15 minutes with no connected device. R-159 gives a rule only for a paid account that is past due (deleted 30 days after the first failed payment). The private service does not sleep a hub by use yet: its plan has an open decision for what "use" is. | Decided (R-164, operator, 2026-11-18: "A: sleep, delete at 60"). HMD-021 and HMD-024 stand as approved. "Use" means that a device is connected on the link of the hub (the presence of HMD-047). The site decides and instructs the pool, as for a failed payment. The private plan of the pool service owns the build (its T7 and AC-D32). Not answered: HMD-027 names a heartbeat of the hub as a source of that decision, and this answer names only the presence on the link; the text of HMD-027 is not changed. |
| HM-D16 | Can the daemon of a computer of a person (`anima-daemon`, not the daemon in the container of the hub, HMD-046) enrol at a hosted hub and push to it, and by which path? | HMD-028 names "a daemon on a device" of a hosted hub. K8 says that the daemon connects only to the hub (MET-020). A computer reaches a hosted hub through the link, at a loopback address. No document shows such an enrolment, and no check ran one. The checks HT-002, HT-018, HT-026 and P-13 need it on a hosted hub ([sort-2026-11-18.md](../research/human-checks/sort-2026-11-18.md), groups 3 and 4; R-169). The sign-in of the command line to a hosted hub is a different open decision: OD-25 of the design specification. | Decided (R-206, operator, 2026-11-19; relayed twice): the desktop application includes the daemon and installs it on the computer it runs on (choice A). Section 7.1 has the facts; Section 6.8 has the proposed requirements, and tasks HM-T16 to HM-T23 the work. What he did not rule on is HM-D18. History: open on 2026-11-18; task W0 (R-172) changed the path to a Unix socket of the link (K8 Section 1). |
| HM-D17 | At which address does the browser meet a hosted hub for Connect GitHub? | The hub builds the link and the manifest of its GitHub App from `ANIMA_PUBLIC_ORIGIN`, whose default is `https://hub.anima.ing`. A hosted hub has no public address, so the browser opens the old hub ([DEF-003](../work-items/defects/DEF-003.md)). | Decided (R-239, operator, 2026-11-19; relayed): at the gateway, `https://hub.anima.ing`, which is the one callback address; the result reaches the hub of the person; the connection is made once for the account. HMD-068 and HMD-069 have the proposed text, Section 7.2 the design, tasks HM-T29 and HM-T30 the work. Not decided by it: the hub of the one-click installation, which gets no public address (DEF-003 stays open for it). |
| HM-D18 | What R-206 left open for the daemon of a computer: (a) while the application is closed; (b) a question before the installation; (c) a computer with no application; (d) the SSH pull. | R-206 decides that the application includes the daemon. The link of the application stopped with the application. | Decided (R-240, operator, 2026-11-19; relayed): (a) the link runs as a background unit of the user too, so the daemon reports while the person is logged in and the application is closed (HMD-058, task HM-T24), and this comes before the daemon ships; (b) no question: the installation at the sign-in, one sentence at the first run, a switch in Settings; (c) a one-line installation for a server, later (task HM-T33); (d) the SSH pull stays as a fallback, with no change. |
| HM-D19 | What does "usage" of the hub mean on the row `Hub`? | His words: "and the hub that should have metrics (and usage maybe more importantly as well)". Section 6.11 lists four meanings and where each figure is. No meaning of an amount to pay is assumed here. | Decided (R-267, operator, 2026-11-20; relayed). He selected three of the four meanings: "Use against plan limits", "What the hub keeps", and "Hours and amount on the hub's page". Not selected: a copy of the use of the AI agent programs on the page of the hub; the page links to Agent usage. The third is against the recommendation of this row: the card said "The hub must be told billing figures". Thus HMD-073 is written again: the row and the page show memory and processor against the limits of the hub and the size of the data against the limit of the plan; the page also shows what the hub keeps (devices, checks, days of history) and the hours awake and asleep with the amount of the month. How those figures reach the page with the least exposure, and whether the page can take them from the account with no figure in the hub, is asked of the sessions of the pool and of the site; the new text comes back to him. HMD-072 ("no total and no percentage" for the disk) changes with it if the limit of the plan is shown. |
| HM-D20 | Which address does the web client of a hosted hub give for the download of the application, and are the words of its two new texts right? | HMD-066: the first page of a hub with no computer must offer the application. The web client has no address of a download page today. Built with no link (task HM-T27): the empty list says "Install the Anima.ing application on a computer and sign in there. The computer then shows here." The sign-in page of a hosted hub in a browser says "Signed out", "Signing in" or "Sign in again", with one button. | A link to the download page of the account site, when the operator names its address; the words as built until he changes them. |
| HM-D21 | Does the free hosted hub also use the Anima.ing relay (HMD-075)? | The free hub in the application stays on the shared relays (Section 6.13.2). A free hosted hub runs the same image as a paid one. Two kinds of hosted hub need two launch paths and two texts on the relay row. | Superseded by R-670 (2026-12-03): a free hosted hub also uses the relay of Anima.ing, with a monthly allowance, then slower. Before: Decided (R-454), against the recommendation. His words: "Paid hubs only; free hosted stays on shared relays and it's disclosed." |
| HM-D22 | Does the relay of a hosted hub have one node or two (HMD-077)? | The address holds the list of nodes. A node added later changes the address of each hub and needs a second move. Two nodes need the link change of HM-T45 before the first move. | Decided (R-454), as recommended. His words: "Two nodes from the start." Together with HM-D23, both nodes run on the one pool host. |
| HM-D23 | Where are the nodes of the relay? | A relayed path goes device, relay, hub. A relay beside the hubs adds the least delay. A node on the pool host itself goes down with the hubs, and its load takes resources from them. The region of the pool for customers is open (HM-D5). | Decided (R-454), against the recommendation. His words: "On the pool host itself." Together with HM-D22, both nodes run on the one pool host, so they do not give a second location or a second failure domain. The decision is not changed. |
| HM-D24 | How long does the relay keep its log, and what is in it (HMD-084)? | The relay can log only metadata. A short period limits what a log can show; a log that is too short cannot answer an abuse report. | Decided (R-454), as recommended. His words: "30 days, connection events only." |
| HM-D25 | Does each hub move by itself, or does an operator move each hub (HMD-079, HMD-080)? | A move by an operator needs a command in each hub, which the pool service runs today only for fixed steps. A move by the hub needs only the launch option. The pool service can still give the option to one hub at a time. | Decided (R-454), as recommended. His words: "Each hub moves itself when the service gives it the relay: a test hub, then mine, then the rest, with a 7-day announce." The move applies to paid hubs (HM-D21). R-670 gives free hosted hubs the relay too; the new text of HMD-080 waits for HM-D34. |
| HM-D26 | Must a self-hosted operator be able to run their own relay, with written steps (HMD-086)? | The link already permits it (LNK-007); `docs/procedures/setup/link.md` gives the relay change, not the setup of a relay. | Decided (R-454), as recommended. His words: "Yes, document it." |
| HM-D27 | Does a device that missed a move get the current address from the account (HMD-082)? | With no answer, such a device needs a new invite, and the account gives none to a device that is on the link already. The answer adds one field to the access contract. | Decided (R-454), as recommended. His words: "Yes." |
| HM-D28 | Which ruling lets this work start? | Section 6.13 was proposed. The first request came through another agent (relayed). | Decided (R-454). His words: "Approve HMD-075 to HMD-087 with my answers and tasks HM-T43 to HM-T54, push it to dev, and push the anima-cloud plan too." The words were relayed by Anima Company & Legal Bot, not first-hand in the session that records them. The live read of the first pool host (cloud task T40) was not part of these questions and still needs its own word of the operator. |
| HM-D29 | Does HMD-009 mean a queue for the owner? A redeemed invite or install code becomes a request (host name, OS, link version, key fingerprint, time) that waits with no access. The owner approves or rejects it, the device can cancel it, "approved" is a time that the owner can remove, and a refusal has a reason from a fixed list. | HMD-009 (R-163) says that a joined device approves each new device, and it is not built. On the link, the approval is only the invite: a stolen sign-in or a leaked install code joins at once. MOB-061 of the mobile plan approves from the phone. From the mesh VPN sweep of 2026-11-28. | Yes. Write the new text of HMD-009 in this form, with the approval by a joined device as one way to answer the request. |
| HM-D30 | Does the relay of a paid hosted hub admit only the keys that the hubs of the pool know, with `derper -verify-client-url` and `-verify-client-url-fail-open=false` (the question for clarification in Section 6.13.2)? | With the default, a verifier that does not answer lets each client use the paid relay. Headscale answers the same check from its node list (juanfont/headscale@00822e6 `hscontrol/handlers.go:160-216`, a body limit of 4 KiB; BSD-3-Clause, port). The VPN relay already runs `verify_clients: true`, and the link test bed uses the verify hook of `derpserver` (tailscale/tailscale@1477913 `derp/derpserver/derpserver.go:1850-1912`). Task HM-T44 reads the flags. From the mesh VPN sweep of 2026-11-28. HM-T44 (2026-12-03, SF-401): `-verify-client-url-fail-open` is true by default; the check runs once, at the connection; and the link of today does not pass a verifying relay: the hub checks its relay at each start with a new random key, a device joins with the key of its invite, and the pool service holds no device key. A try on loopback with a relay that admitted only the hub key: the hub did not start. | Decided (R-671, 2026-12-03): B. The relay checks keys from the start, admits none when the verifier does not answer, and is not opened to any hub before the check works. Section 6.13.6 holds the proposed texts. Before: Open. Recommendation of HM-T44, which does not decide it: not for the first move. Start open with a byte limit and a connection limit for each source address (SF-398) and monitoring. Turn the check on only after the hubs give their keys to the controller (a new flow of data, with its own requirement), and then fail closed. The sweep recommended: yes, and fail closed. |
| HM-D31 | Before the first move (HMD-079), does task HM-T44 test two relay nodes of one region on one host against the advice of upstream? | HM-D23 put both nodes on the pool host. The `derper` README asks for one node in each region and no shared address (tailscale/tailscale@1477913 `cmd/derper/README.md:45-58`). A second failure domain outside AWS, GCP and Azure is possible, for example a relay in a Cloudflare Durable Object (EasyTier/EasyTier@ea2d6be `easytier-js/cloudflare/README.md`; LGPL-3.0, idea). From the mesh VPN sweep of 2026-11-28. HM-T44 (2026-12-03) ran it on one computer, on loopback, not on the pool host: two test relays that are not meshed did not deliver across, meshed ones did, and the client of the relay does not skip a node that accepts TCP but does not relay (SF-400). | Yes. Test it in HM-T44, and keep HM-D23 unless the test fails. The test on the pool host itself is not done. |
| HM-D32 | Where is the Usage look choice offered, given R-128 / HMD-037? (A) One optional, skippable step after sign-in, with a ruling that amends HMD-037 for that step only. (B) A picker on the first visit to the dashboard or the Usage page, also in Settings Appearance, with no amendment. | Open. Recommendation: B. Ideas relayed "during onboarding" on 2026-11-29; that is not a ruling. R-128 is first-hand and in force. The professional view is the default, so sign-in can still finish into the product. The choice is still offered early. [NEEDS CLARIFICATION] |
| HM-D33 | After a hub went back from a new relay (HMD-081), when does it try that relay again, if its link is still given it? | With no limit, each start would begin the same move again. HM-T46 waits one announce period (7 days) for that relay; a different relay that is given starts its own move at once. | Open. Recommendation: keep one announce period. [NEEDS CLARIFICATION] |
| HM-D34 | Do you approve the new texts that R-670 needs: HMD-075, HMD-076, HMD-080, HMD-084 and HMD-087 as changed, HMD-092 (new), the new sentence of LNK-007, the note in [hosted-relay.graphql](../../contracts/hosted-relay.graphql), and HUB-006 to HUB-009 of the design specification? | The ruling decides the direction, not the words (CON-001). Free hosted hubs add traffic to two nodes on the pool host (SF-397). The count of bytes for each hub that the allowance needs (OFR-015) is not built: `derper` at the pinned version writes no log of connections (SF-399) and has no limit of connections for each client (SF-398). HMD-092 needs a write that the approved contract text does not have. The mockup of the relay row then changes. | Decided (R-672, 2026-12-03): B. The texts are approved, HMD-092 together with its contract text (HM-D40); free hosted hubs move only once the byte counter is built, and paid hubs move first; the counter is to be built (HM-T66, HM-T67). |
| HM-D35 | Is one of the three choices of HUB-009 selected before the person chooses, when a self-hosted server cannot be a relay? | R-670 gives the person the choice: the public relays with a warning, the relay of Anima.ing, or a fix of the server or a free hosted plan. It permits the public relays only when the person chooses them. A selected public relay would be used by a person who only continues, and a selected relay of Anima.ing would send the keys of the hub to Anima.ing with no act of the person. | Decided (R-672, 2026-12-03): A. None is preselected; the setup goes on only after the person picks one. |
| HM-D36 | What is the default relay of the free hub in the application, on the person's own computer? | A personal computer is usually behind NAT, so it cannot run a relay for its devices. Today it uses the shared public relays, and the relay row says so (HMD-087). The relay of Anima.ing would have to know whose traffic it carries and count it (SF-398, SF-401). | Decided (R-674, 2026-12-03; it replaces the answer B of R-672): ask first. The application uses no public relay before the person picks it; once the relay of Anima.ing works for free hubs, the hub of a signed-in person uses it with no question. The requirement words are open (HM-D41). |
| HM-D37 | What are the name and the values of the Docker flag of HUB-007? | The link takes `-relay HOST[:PORT]`, with a comma between nodes (HMD-077), not a URL. The placeholder that was proposed is `ANIMA_LINK_RELAY=self\|public\|<url>`, with `self` as the default. | Decided (R-672, 2026-12-03): B. `ANIMA_LINK_RELAY` = `self` (the default), `public`, `anima`, or a list `host[:port],host[:port]`; `anima` is refused with the reason until the hub is registered (HM-D38). |
| HM-D38 | How does a self-hosted hub get an allowance on the relay of Anima.ing, and how is its traffic counted, when it can have no Anima.ing account? | R-670 offers that relay to a self-hosted server that cannot be a relay, and sets no account for it. A key is free to make, so an allowance for each hub key starts again with a new key. A count needs the map of keys to hubs, which no program holds today. The figure of the allowance is not in this repository (R-434). | Decided (R-672, 2026-12-03): A. The person signs in with a free Anima.ing account to register the hub; one allowance for each account; the count uses the registered keys. The texts of the registration are not written. |
| HM-D39 | Do you approve the texts that R-671 needs: HMD-093 to HMD-098 (Section 6.13.6), the contract [hosted-relay-keys.md](../../contracts/hosted-relay-keys.md), and the tasks HM-T59 to HM-T65 in their waves (Section 8.5)? | No code starts before (CON-001, R-155). The texts send public keys of devices to the pool service, which is a new flow of data. Values that they set: a key goes 30 days after the last report of its hub; a report at least one time each 24 hours; 5 seconds for an answer; at least 1024 keys for each hub. When the controller does not answer, no invite is given and no key is renewed. Until HM-T64 passes, no hub gets the relay: the move of the paid hubs (HM-D25) and the launch option of the pool wait for it. | Decided (R-671, 2026-12-03): A, approve as written. |
| HM-D40 | Do you approve the contract text of HMD-092, [hosted-relay-choice.md](../../contracts/hosted-relay-choice.md), as written? | HM-D34 approves HMD-092 together with this text, which did not exist then, and a contract changes only by a ruling (CON-001). The text adds the write `chooseLinkRelay` (a login or browser token only, no MCP tool), the link verb `relay.choose`, and the rule that a hub which switched to the public relays sends no more key reports. No code starts before. | Decided (R-672, 2026-12-03): A, approve as written. The operator wrote "approved". |
| HM-D41 | Do you approve HMD-099 and the changed sentences of HMD-075 and HMD-087, which R-674 needs? | The ruling decides the direction, not the words (CON-001). Until the relay of Anima.ing works, both choices of the first question end on public relays, because a free hosted hub uses them too (HMD-075). HMD-099 adds two things that the ruling does not decide: an application that uses a public relay today keeps it until its person answers, and later a signed-in person moves to the relay of Anima.ing also after picking the public relays. | Open. A (recommended): approve as written, with nothing preselected. B: as A, but once the relay of Anima.ing works, it is preselected for a person who is not signed in. C: hold, or change the words. |

### 7.1 HM-D16: the daemon of a computer at a hosted hub (decided, R-206)

Decided on 2026-11-19 (R-206): the desktop application includes `anima-daemon` and installs it on the computer it runs on. This section holds the facts and what is still open (HM-D18). It adds no requirement: the proposed requirements are in Section 6.8 and the tasks in Section 8.

Why: at his first use of a hosted hub the operator found that the page Agent usage is empty and that no control installs a daemon ([DEF-002](../work-items/defects/DEF-002.md)), and that the uptime and the usage of his computer do not show without SSH.

Facts, from the code of `dev` at `3353f648`. The fork that put the question to him answered from the plans; each point here was read in the code:

- Most of the installation exists. The shell of the application copies the daemon that it carries to `~/.local/bin`, gives it an enrolment code on standard input, and has it install its own unit: a `LaunchAgent` on macOS, a systemd user unit on Linux (`apps/desktop/src-tauri/src/daemon.rs`, `crates/daemon/src/units.rs`). Nothing runs as root and no administrator password is asked. The button is "Install on this computer" in the panel "Daemon" of a device (MET-019, D-10 d).
- No application carried the daemon on 2026-11-19 (task HM-T16 changes that). `tauri.release.conf.json` named it as a sidecar, but no script and no workflow passed that file to the build. `trial-bundle.sh`, `check-mach-o.sh` and "What a release carries" of [releases.md](../procedures/releases.md) list six programs, and `anima-daemon` is not one of them. Thus "Install on this computer" is offered nowhere.
- The shell and the install command accept only an `https` origin on port 443 (MET-020). The daemon also accepts `unix:<path>` of a socket that `anima-link device -daemon-socket <path>` makes (task W0, R-172; K8 Section 1). The link that the application starts gets no such argument.
- "Install on this computer" is offered only when the host of the device is the VPN address of this computer (R-060). On a hosted hub the host is the link address ([DEF-005](../work-items/defects/DEF-005.md)).
- The daemon has no command that removes its unit, its copy or its token.
- The link of the application stops when the application stops (`-stop-with-stdin`). The socket of the daemon goes with it.
- On a hosted hub this computer is a device already (HMD-044), so the enrolment code has a device to belong to.

What R-206 did not decide was HM-D18. The operator decided it on 2026-11-19 (R-240):

| Point | His answer | What follows |
| --- | --- | --- |
| a. While the application is closed | "B: yes, link runs too" | The link of the computer is a unit of the user that starts at the login, as the daemon is. The application uses that link and does not start a second one. HMD-058; task HM-T24, before HM-T19. The recommendation was to build with the gap first; he decided against it |
| b. A question before the installation | "A: no question" | HMD-053 as written: the installation at the sign-in, one sentence at the first run (HMD-057), a switch in Settings (HMD-056) |
| c. A computer with no application | "A: yes, later" | Task HM-T33, after the installation by the application works |
| d. The SSH pull | "A: keep as fallback" | No change |

What a link as a unit changes, to be answered in task HM-T24 and its review (HM-T23):

- The link program must be outside the bundle: an application that is moved or updated must not break the unit. Its copy is `<application>/link/program/anima-link`, in the folder of the link that the application makes with mode 0700, and not `~/.local/bin` as the daemon's: the link refuses a program whose folder its group can write, and on Ubuntu and its derivatives `~/.local/bin` is often mode 775 (DEF-007; the operator, 2026-11-20: "the isntall should embed it do it properly"). A unit of an earlier application that runs `~/.local/bin/anima-link` is moved to the new copy at the next start, and the earlier copy is deleted.
- The key of the link is then used by a program that runs with no application open. Its state folder stays readable only by the user.
- One link for each computer and each hub: the application must find the running unit (its local port and its socket) and must not start a child of its own. When the unit is not running, the application starts it, not a second link.
- The update and the removal of the link go with those of the daemon (HMD-055, HMD-056).
- On Linux a unit of the user stops at the logout unless lingering is on. "While the person is logged in" is what R-240 asks for, so lingering is not turned on.

Security questions that the tasks must answer before the installation with no question is built (task HM-T23):

- The token of the daemon is on a computer where jobs of other people may run later. SF-004 and task W0 moved the path to a socket that only the user of the daemon can open, but a program of the same user can open it, and K8 says so. Where the token is kept on macOS and on Linux, and what a job of the same user can do with it, must be written down before a runner uses such a computer.
- The copy of the daemon in `~/.local/bin` can be replaced by a program of the same user. The shell checks the folders of the path before it hands over the code (`daemon/trust.rs`); it does not check the file after the installation.
- An installation with no question starts a program that stays after the application is closed. The first run must say so (point b).
- What the daemon reads: HMD-057.

Not part of this decision: the sign-in of the command line to a hosted hub (OD-25 of the design specification).

### 7.2 HM-D17: Connect GitHub on a hosted hub (decided, R-239)

Decided on 2026-11-19 (R-239, answer 6). His words: "The github app should only need to be signed into once. This should be able to work". The orchestrating session read them as two requirements and told him so: the connection to GitHub is made once for the account, not for each hub or device; and it must work on a hosted hub. HMD-068 has the proposed text. This section is the design; it adds no requirement.

What "once" means here:

- An account has one hosted hub. That hub makes one GitHub App by the manifest flow and gets one installation of it (K-E1 Section 7a). The key of the App stays in the hub. Each device and each browser of the account talks to that hub, so each uses the same connection. The person meets GitHub once: "Create GitHub App" and "Install".
- If an account has more than one hub later, "once" would need one App that several hubs use, so its key would have to leave a hub. That is against K-E1 and is not designed here. Today it does not occur.
- A hub that is deleted and made again is a new hub: it has no key, and the person connects again. To keep the connection over a deletion, the key would have to be kept outside the hub; not designed.

The steps on a hosted hub, with the values of each:

| Step | Who | The value | Who can read it |
| --- | --- | --- | --- |
| 1. The person starts Connect GitHub in the application or in the web client | Client to hub | A one-time ticket: one use, 5 minutes, valid only at the hub that made it | The client, the hub |
| 2. The browser opens `https://hub.anima.ing/connect/github` with the ticket | Browser to gateway | The ticket in the address. The session cookie of the gateway, if the browser has one | The gateway reads the ticket: TLS ends there. It must not log the query of an address |
| 3. No session of the gateway: the sign-in of the account, then back to the same address | Browser, account site, gateway | The session cookie of the gateway | The gateway |
| 4. The gateway passes the request to the hub of the account of the session | Gateway to hub | The ticket | The hub claims it and sets the cookie of the flow (`__Host-anima-connect`) for this browser |
| 5. The hub sends the browser to GitHub with the manifest | Browser to GitHub | The state S1. In the manifest: `redirect_url` and `setup_url` below `https://hub.anima.ing/connect/github` | GitHub |
| 6. GitHub sends the browser back to `/connect/github/created` | Browser to gateway to hub | The code of GitHub (one use) and S1 | The gateway reads the code. Who has the code can get the key of the App from GitHub once. This is the one new trust of this design, and the review (HMD-067) must look at it |
| 7. The hub trades the code at GitHub | Hub to GitHub | The key of the App, the webhook secret | The hub only |
| 8. The person presses "Install"; GitHub sends the browser back to `/connect/github/installed` | Browser to gateway to hub | The installation number and the state S2; neither is trusted, the hub asks GitHub with the App | The gateway, the hub |
| 9. Later use | Hub to GitHub | Installation tokens that the hub makes with the key, each valid 1 hour | The hub only |

A ticket of hub X that reaches the gateway in a browser of account Y goes to the hub of Y, which does not know it and refuses. So a ticket is of use only with the session of its own account.

The hub side changes little: `ANIMA_PUBLIC_ORIGIN` is the address of the hub, `https://<hub id>.hub.anima.ing` since the ruling "An address per hub" (HMD-069 as changed; R-304), and the check of `Origin` on `POST /connect/github/open` then holds as it is. The cookie of the flow is per browser, and each browser reaches one hub, so the shared origin does not mix two flows.

Two cases stay outside:

- The days before the gateway exists: HMD-070, a refusal with plain words, as a small step of its own (task HM-T30). It is not the end state.
- The hub of the one-click installation on the computer of a person: it has no public address and gets none from the gateway. DEF-003 stays open for it; the choice "local port of the link" of the earlier form of this section is the candidate, with its three doubts not verified.

## 8. Work, in order

A task breakdown comes after the operator approves the requirements and decides HM-D4 (PLN-002).
Before that, only a task that a ruling names is built (PLN-007).

| Step | Work | Depends on |
| --- | --- | --- |
| 1 | The link in the server stack (HMD-011, HMD-012). Also the base of the self-host mode. | Nothing |
| 2 | The load test of one hub: memory, devices for each slice | Step 1 |
| 3 | The account directory: accounts, hubs, grants, and the WorkOS sign-in (HMD-001 to HMD-010, HMD-032 to HMD-036). Start in the WorkOS staging environment. | HM-D4, HM-D9 |
| 4 | The hub accepts grants; the hosted hub has no separate operator password (HMD-005). A spec delta: the login requirements and NET-001. | Step 3 |
| 5 | One pool host: isolation, limits, backup, the make-a-hub job, sleep and wake (HMD-013, HMD-014, HMD-024 to HMD-029, HM-D8) | Step 2, HM-D5 |
| 6 | The first run: "Sign in" (HMD-022, HMD-023) | Steps 3 and 4 |
| 7 | The usage card, the line, Stripe (HMD-017 to HMD-021) | HM-D1, HM-D2 |
| 8 | The security review (HM-D7), the terms and the text of HMD-015 | Steps 3 to 5 |
| 9 | Split custody (OI-3 of the one-click plan) | After the launch (HM-R5) |

Each place where a device that joined through the link needed an invite or the hub password, and
what R-129 (HM-T2, HM-T3) did with it:

| Place | What it did | What changed |
| --- | --- | --- |
| `apps/desktop/src-tauri/src/link/printed.rs` (`invite`), called by `link_join` in `apps/desktop/src-tauri/src/link.rs` | Accepts only text that starts with `anima-invite.1.`. Anything else is `bad-invite`. | No change: the cloud gives a link invite, which the app uses under the hood. |
| `link/invites/` and `link/cmd/anima-link/join.go` | The hub admits a new device key only with a one-time invite code that the hub made (LNK-003, 15 minutes). | No change: the hub makes the invite for the cloud (next row). |
| `createLinkInvite` in `contracts/schema.graphql` (`crates/hub/src/fleet/link/graphql.rs`) | Makes the invite. Needs an operator token. | `hostedDeviceInvite` makes the invite and a claim for the cloud key (HMD-039). `createLinkInvite` does not change. |
| `login` and `signInBrowser` in `contracts/schema.graphql`; `crates/hub/src/fleet/access/login.rs` and `guard.rs` | The only way to get an access token: the operator name, password and TOTP code. Each other call needs the token. | A hosted hub refuses both (HMD-038). `claimDeviceToken` gives the token to the device of the claim, through the link; the cloud never sees it (HMD-040). |
| `crates/hub/src/operator.rs` (`operator set`, `operator totp`) and `apps/client/src/lib/local-hub/account/` | The hub has an operator account only after a person sets a password and a TOTP secret. | A hosted hub makes the operator `owner` at the first claim, with a password that no one knows (HMD-038). The commands of the hub computer stay, but a hosted hub refuses each password sign-in. |
| `apps/client/src/lib/access/guard.ts` (`startGuard`, `signInNeeded`) and `apps/client/src/routes/sign-in/` | When the stored token is missing or the hub answers UNAUTHENTICATED, the client goes to the hub password page. | For an address that the hosted join marked, `goToSignIn` goes to the first-run choices (HMD-041). A device already on the link gets a claim and no second invite. |
| `apps/client/src/lib/desktop/this-machine.ts` (`readThisMachine`) and `apps/client/src/lib/devices/add/this-machine.ts` | The device list offers "Add this computer" only for a computer with an address of the Anima.ing VPN (100.64.0.0/10). A computer that joined only through the link has none. | Not changed: it is not a sign-in. The hub reaches a device to manage it over SSH or the VPN, and a computer of the link has neither path from the hub. Open decision HM-D11. |
| `apps/client/src/routes/welcome/join/+page.svelte` | "Join a hub" ends at the hub password page. | No change: it is the self-host path, not a step of "Sign in". |

Tasks that a ruling names:

| Task | Work | Ruling | State |
| --- | --- | --- | --- |
| HM-T2 | The hub side of HMD-038 to HMD-040: the hosted mode (`ANIMA_HOSTED_CLOUD_KEY_FILE`, which needs `ANIMA_LINK_CONTROL`), `hostedDeviceInvite` and `claimDeviceToken` (K1), the claim book in memory (`crates/hub/src/fleet/link/claims.rs`), the token of the operator `owner` (`crates/hub/src/fleet/access/login/hosted.rs`), and the refusal of the password sign-in. Tests: `crates/hub/tests/it/link/hosted.rs`. | R-129 | Done: built in 921ee045, 2f7a4eff; merged to main; HT-022 Passed (operator, 2026-11-17). |
| HM-T3 | The client side of HMD-040 and HMD-041: the `HubAccess` holds the invite (or none) and the claim; `apps/client/src/lib/hosted/join.ts` joins the link, trades the claim for the token through the link, keeps it, saves and marks the address; a hosted hub signs in again through the first-run choices (`signInPathFor`). | R-129 | Done: built in 921ee045; merged to main; HT-022 Passed (operator, 2026-11-17). |
| HM-T7 | `anima-local-hub run --hosted-cloud-key-file <path>` passes `ANIMA_HOSTED_CLOUD_KEY_FILE` to the hub, so a hub of the pool can run in the hosted mode of HM-T2: `anima-local-hub` starts the hub with a cleared environment, and without the option no hub could be hosted. `crates/anima-local-hub/src/members.rs` (`hosted`), the procedure in [local-hub.md](../procedures/setup/local-hub.md). | R-129 | Done: built in 9babe035; merged to main. The pool's hub image `anima-hub-9babe035` uses it. HT-022 Passed (operator, 2026-11-17). |
| HM-T6 | The app's real cloud (HMD-043): the shell module `apps/desktop/src-tauri/src/cloud/` (the WorkOS device flow, the refresh token in the key store, `/v1/hub`, `/v1/hub/access` with a retry while the hub is not ready, the device name), `apps/client/src/lib/desktop/cloud/shell.ts` in place of the stub, and the silent renewal of a hosted hub (`signInPathFor`). Not built: "Add this computer" for a computer of the link only (HM-D11). | R-130 | Done: built in 0518056e, fdf1c668; merged to main; HT-022 Passed (operator, 2026-11-17). HM-D11 stays open. |
| HM-T4 | The cloud side, in the private repository: keep the cloud key of each hosted hub, call `hostedDeviceInvite` after the WorkOS sign-in, return the invite and the claim to the application. Then the real `cloudAccount` in the client replaces the stub. | R-129 | Done: built in the private repositories by other sessions (anima-cloud fd32c0e and T23, the site's `/v1/hub` on cloud.anima.ing). Checked from this repository on 2026-11-18 (UTC) with `anima-link` of `main` and a test hub of the pool: the join with the invite and the trade of the claim (the entry HT-022 holds the list). HT-022 Passed (operator, 2026-11-17): the site made the hub and gave the access for a real token. |
| HM-T8 | The computer that signs in is a device with no step (HMD-044): the shell gives the device name of this computer (`cloud_device`), the client finds its link address among the link devices of the hub and adds the device in the site `Link` when no device has that host; the device list of a hosted hub does not ask "Add this computer?". No hub function changes, so no `anima` command and no MCP tool are added (CMD-030). Not in this task: the hub as a device, and a path from the hub to the device (sessions, checks), which are the next tasks of HM-D11. | R-136 | In progress: built in 3ef2a1a4; waits for HT-027. |
| HM-T9 | The hosted hub is a device of its own list (HMD-045): at its start in the hosted mode the hub makes sure that the device `Hub` (host `localhost`, kind `hub`) and its PUSH check exist, and reports that check as Up at the start and then on a timer. The hub side only: no contract change, no new hub function (so no `anima` command and no MCP tool, CMD-030), no client change. It reaches hubs only with a new hub image of the pool; a hub that exists keeps its programs. Not in this task: the metrics of the hub (the daemon in the image and its enrolment with no person), which is the next task. | R-137 | In progress: built in ef2b01aa; waits for HT-028. |
| HM-T10 | The metrics of the hub and its distribution on the row `Hub` (HMD-046): the hub makes an enrolment for its own daemon at the start, the image of the pool carries the daemon, the row shows the distribution and offers no protocol. Needs a new hub image. | R-142 | Built on the branch `hosted/hm-t34-container-metrics` with HM-T34 and HM-T35, and in `dev` with the merge `3f78ce37e` (2026-11-20); R-305 approves the text of K8 (CON-001). The metrics come from HM-T34 and HM-T35. The hub records the distribution of the `os-release` of its container on its own device at each hosted start. The client gives a device of the kind `hub` no connect button, no set-up of SSH, RDP or VNC and no screen sharing in the bar and the phone dock, and its card Connect says that no session reaches the container of the hub. On the branch `hosted/hub-device-no-ways-in`, on top of that branch: the tab Settings shows no row of SSH, VNC or RDP for that device, only the line that no session reaches the container of the hub; the hub refuses SSH, RDP or VNC that is on, a credential of SSH, RDP or VNC, and a change of the kind for that device, and the kind `hub` for each other device (HMD-045). Check HT-086 step 2 covers the row. |
| HM-T11 | The check of the presence on the link (HMD-047). The link contract gets port 446 (`ReversePort`): the link program of a computer keeps one stream open to it and writes `here` each 15 seconds; the hub link records the time of the last line and gives it as `seen` in `devices.list`. The hub reads that list each 15 seconds and keeps the PUSH check `Connected` on each device whose host is the link address of a computer that the link saw: Up while the last line is 45 seconds old or newer, and one Down report when the computer left. The hub adds the check to the device that the application added (HMD-044), when the computer is first connected, so that an application with an old link program keeps a device with no check. The hub does not count the time in which it slept or did not run: at a start and after a sleep the checks wait one whole interval again, and the scheduler takes a wait of more than 30 seconds for a tick as a new start. The check is an ordinary check: no contract change and no new hub function, so no `anima` command, no MCP tool (CMD-030) and no client change. It reaches hubs only with a new hub image of the pool, and computers only with a new application. | R-143 | In progress: built in 5a051aec; waits for HT-029. |
| HM-T12 | The path from the hub to a local port of a computer (HMD-048), for TCP: the port of the hub link, the streams that the computer keeps open, the list of open ports on the computer, the socket that the hub dials through, one connect function in the hub, and the TCP checks and SSH on it. The link contract gets port 447 (`OpenPort`): the hub link asks for a port on the stream of the reverse port, and the computer gives the connection on a new stream to port 447, only for a port of its list (the file `open-ports` of its link program; `anima-link ports` shows and changes it, 22 and 5900, 3389 on Windows only). The hub link serves the socket `dial.sock` beside its control socket, and the hub connects through it with `targets::connect` when the address is a link address. The TCP checks, the TLS checks and each SSH connection of the hub use that function. A check that needs ICMP or UDP on a computer of the link is Unknown and says that the link carries TCP only. No contract change of the hub and no new hub function, so no `anima` command, no MCP tool (CMD-030) and no client change. It reaches hubs only with a new hub image of the pool, and computers only with a new application. Until HM-T13, the command `anima-link ports` is the only way to turn a port on. | R-143 | In progress: built in f69d228d, 0b79ad39; waits for HT-031. |
| HM-T13 | The switches of the open ports (HMD-049): the shell command, the screen in the application (one or two clicks), and the text that names the system setting. | R-143 | Built, and in `dev` with the merge `6364bb038` (2026-11-20) of the branch `hosted/hm-t13-port-switches` (tests with a stand-in link program and of the rows; no person checked it): the check is HT-077. The shell command `link_ports` runs `anima-link ports` of the link program that the application carries on the device folder, to show the list or to turn one port on or off; it asks for no other port than 22, 5900, and 3389 on Windows. Settings shows one switch for each port under "Link to the hub", only when this computer has joined a hub; each row names the setting of the system that the port needs (Remote Login and Screen Sharing on a Mac, an SSH or VNC server on Linux, Remote Desktop on Windows). One click turns a port on or off; the link reads the list at each request of the hub, so no restart. The mockup `settings-v2` has the two rows. No hub function, so no `anima` command and no MCP tool (CMD-030): the list is of the computer, and the hub must not change it. Not built: the switches on the page of the device of this computer; a check that the system setting is on (the row only names it). The words of the rows are not approved by the operator. |
| HM-T14 | VNC and RDP through the path (HMD-048): the gateway reaches a computer on the link through the hub. | R-143 | Built, and in `dev` with the merge `c5ba68d24` (2026-11-20) of the branch `hosted/hm-t14-desktop-through-link` (tests with the fake dial socket of HM-T12 and the tunnel tests of the hub; no person checked it): the check is HT-070. guacd connects by TCP only and no packet goes to a link address, so for a device whose host is a link address the hub opens a port on its own loopback address for the session, gives guacd that port in place of the address of the device, and carries each connection of it through the link with the one connect function of HM-T12. The computer still decides which of its ports are open (HMD-049): a port that is not on gives guacd a closed connection. The port closes when the session ends. This works where guacd runs on the same computer as the hub, as `anima-local-hub` runs it in the link mode; a hub with no link opens no such port. No contract change of the hub and no new hub function, so no `anima` command, no MCP tool (CMD-030) and no client change. It reaches hubs only with a new hub image of the pool. Not built: the RDP port 3389 of a Windows computer needs the link program for Windows (HM-T15); while the port of the hub is open, another program on the server of the hub could connect to it too (on a hub of the pool the hub is the only user of its server, and VNC and RDP ask for their own sign-in). |
| HM-T15 | The link program for Windows (HMD-050): `link/build.sh` builds it, the Windows application carries it. Built and not tested on Windows. | R-143 | In `dev` since the merge `2ed61ff5` (branch `hosted/hm-t15-windows-link`), not tested on Windows (check HT-082): `link/build.sh` builds `anima-link` for Windows on amd64 and arm64 with the tags of Tailcat, under the size limit (built on a Mac on 2026-11-21). The Windows application carries the amd64 program, built by `deploy/bin/windows-bundle.ps1` with the same tags (the work WIN1 and WIN2). No Windows application for arm64 is built, so none carries the arm64 program yet. |
| HM-T16 | The bundle carries `anima-daemon` (HMD-052): `trial-bundle.sh` (the list of programs and `externalBin`), the bundle step of the builder (`src/builder/carried/rust_programs.rs`), `check-mach-o.sh` and the check of the AppImage in the release workflow (their lists of programs), and "What a release carries" of [releases.md](../procedures/releases.md). The release map (`deploy/release/applications.txt`) needs no change: it lists only what is out, and the daemon crates are in for the desktop application. The file `tauri.release.conf.json`, which named the daemon and was used by nothing, is deleted. | R-206 | In `dev` since the merge `9429df1e` (branch `hosted/hm-t16-daemon-in-bundle`), not checked: no bundle was made with it. The check is HT-049. Not Done before a release or a trial bundle shows `anima-daemon` in the application and "Install on this computer" is offered on a hub with an `https` address. |
| HM-T17 | The link makes the socket of the daemon (HMD-054): `anima-link device` runs with `-daemon-socket <path>` in a folder that only the user can reach, and the shell reports the path. Since R-240 the link is the unit of HM-T24, so this task is a part of HM-T24. | R-206, R-240 | In `dev` since the merge `d8dab50b` (branch `hosted/hm-t17-daemon-socket`), not checked: the check is HT-061. The shell makes the folder of the daemon with mode 0700 and gives the unit of the link `-daemon-socket <folder>/link.sock`; a folder that is not private gives no socket and the link still starts; a unit of before the socket is started again at the next start of the application. |
| HM-T18 | The installation accepts a link origin (HMD-053, HMD-054): the shell (`daemon/request.rs`) and the panel accept `unix:<path>` of HM-T17, and "Install on this computer" is offered when the device is this computer by its link address (DEF-005). Then K8 Section 3 and MET-019 name the path. | R-206 | In `dev` with HM-T17 (merge `d8dab50b`), not checked (HT-061): the shell enrols the daemon at `unix:<socket>` when the web view names the local address of the link (`http://127.0.0.1:<port>`) and the link of that port made the socket; the web view never names a path. Not built: the button "Install on this computer" for a device with a link address, because task HM-T19 installs with no button; K8 Section 3 and MET-019 are not changed yet. |
| HM-T19 | The enrolment and the installation at the sign-in and at each start (HMD-053), with the state of each step on the device of this computer. | R-206, R-240 b | In `dev` since the merge `5a76d5e4` (branch `hosted/hm-t19-daemon-at-sign-in`), not checked: the check is HT-061. When the application opens a hosted hub, it finds the device of this computer by its link address; if its metrics source is not the daemon, it makes an enrolment code and has the shell install the daemon that the application carries, enrolled at the socket of the link, with no question. It runs once for each start; while the person is not signed in, this computer is not a device yet, or the link has no socket yet, it waits 30 seconds and looks again, five times in all. The link of a computer that was joined before is handed to its unit 45 seconds after the shell learns that the hub is a hosted one: at a sign-in, and at each start of an application that is signed in already (the first form of this task did it only at a sign-in, so on the first real run, 2026-11-19, nothing started). Each step writes a line to the log of the application. Different from HMD-053 as proposed, and not built: the device does not say which step failed and has no button to try again (a failure is quiet, and the next start tries again). Built before the security review HM-T23, against the order of this table, because the operator asked for the metrics first (2026-11-19, first-hand to the orchestrating session: "I also would really like the metrics back"); HM-T23 is still to do. |
| HM-T20 | The update of the daemon with the application (HMD-055). | R-206 | Built on the branch `hosted/hm-t20-daemon-update`, not merged; no person checked it (check HT-112). The daemon has the command `anima-daemon --version`, which prints `anima-daemon <version>` (the release version, R-122) with no home folder, no token and no network. At each start of a release application on macOS and Linux, the shell (`daemon/update.rs`, `daemon/version.rs`) runs `--version` with the daemon that it carries and with the copy `~/.local/bin/anima-daemon`, and compares the two versions as three numbers; it never compares the times of the files. When the carried daemon is newer, the shell first stops the unit with the new command `anima-daemon stop` of the carried daemon (`launchctl bootout gui/<uid>/ing.anima.daemon`, or `systemctl --user stop anima-daemon.service`; the unit file and the token stay), so that no daemon of before runs, or starts a new holder of the agent threads, once the new file is in place. Then it moves the copy to `anima-daemon.previous` (a rename, so that the file of before stays as it is, and its code signature on macOS, as the update of the link does), writes the new copy beside it as a new file (never a write into the old one), flushes it and renames it into place, then runs `anima-daemon install` with the new copy: it writes the unit again and starts it, with the token and the configuration that are there. After that start it deletes `anima-daemon.previous`. When the copy or the start fails, the copy of before goes back by a rename and `install` runs once with it; the next start of the application tries again; a stop that fails changes nothing. Agreed with the T3 session (SF-242): the update never signals the holder of the agent threads (THR-113) or any process other than the stop and the start of the unit, does not wait for threads, and the systemd units (user and system) get `KillMode=process`, which corrects the restart that killed the holder and its programs on Linux; on macOS the holder runs in a process group of its own. An equal or older carried daemon changes nothing; with no copy, nothing is installed (that is HMD-053). The update holds the one install of the shell while it runs. The removal of HM-T21 also deletes an `anima-daemon.previous` that a stop of the application left. No Tauri command is added: the shell does it at its start. Not built: Windows (the copy there has its own placement). Choices made overnight, not yet confirmed: (1) the versions come from `--version` of the two programs (options: `--version` of both; a version file that the shell writes at the install; the version of the application). Reason: the program itself tells its version, also a copy that the install command of the page put there, and a file can say something that is not true. (2) A copy that prints no version counts as older and is replaced (options: older; newer, so it stays; no update and a message). Reason: each daemon of before this task prints no version, and all of them are older than the first application that updates; a daemon that cannot run is broken, so to replace it is safe. Each later daemon answers `--version`, so no newer daemon is replaced. A carried daemon that prints no version changes nothing. (3) When the new copy does not start, the copy of before goes back and starts again (options: go back; keep the new copy and try the start again at the next start, as the link does). Reason: the computer then runs a daemon that worked. (4) A failed update writes a line to the log of the application only and shows nothing on the device (options: the log; a state on the device, as HMD-053 asks for the installation). Reason: no page of the client shows the state of an update yet, and the next start tries again. Correction after the event of 2026-11-21 at 13:58 UTC (an ad hoc trial build of 0.9.23 replaced the copy, and `install` of the new copy waited for ever in the Keychain; no line in the log, nothing put back), on the branch `fix/daemon-keychain-wait`, not merged; no person checked it (checks HT-112 steps 11 and 12, HT-117): each read of the Keychain by the daemon stops after 5 s, `install` counts a read that waits as installed and `run` waits for the person without ending (R-322); a `stop` that runs past its deadline is killed and the unit of the copy starts again; each failed step writes a line with its name to the log of the application, and a line goes there before the first step; a carried daemon with no Developer ID team (an ad hoc trial build) does not replace the copy (R-321). The deadline of `stop` and `install` stays 240 s: it is for slow service managers, and the Keychain no longer adds to it. Update of each build (R-437), on the branch `daemon/update-updates-everything`, not merged; no person checked it (check HT-166): an ad hoc build replaces an older copy too; the seal of the bundle and of the new copy under its fresh name is checked, the copy and the copy of before must be plain files of this user, the new daemon must answer the new runner call `version` within 30 s or the copy of before runs again, and the copy of before stays as `anima-daemon.<version>`; the command `daemon_update_notice` gives the page the update once with both versions, a failed update once with its step, and an installed daemon that stays older; `anima` and the page say in words that the daemon is older than the application when a runner closes a call that it does not know (the error `older_daemon` of the shell). The hub learns of the wait from the application (R-364), on the branch `hosted/daemon-keychain-need`, not merged; no person checked it (check HT-132): K1 `Device.daemonNeed` and `setDaemonNeed`, K2 `metrics.daemons.need` (0722), cleared by the next accepted batch; the application reads the mark at its start and each minute and calls the hub only on a change; `anima daemon need` and `anima_daemon_set_need`; the chart area of the device page gives the reason line of Agent usage in place of "Waiting for metrics"; the badge, the facts and the side-bar count of Frame 5 of `device-overview-v2` wait for that mockup in `dev`. |
| HM-T21 | The removal (HMD-056): a command of the daemon that removes its unit, its copy and its token, and the call of it at the sign-out and from Settings, with the revocation at the hub. | R-206 | In `dev` since the merge `85061626` (branch `hosted/hm-t21-daemon-removal`), not checked by a person (check HT-083). The daemon has the command `anima-daemon uninstall`: it stops the user unit (`launchctl bootout`, or `systemctl --user disable --now` and `daemon-reload`), deletes its file, then forgets the token (the Keychain item on macOS, the file `token` on Linux) and the key cache; each part that is not there is no error, and the token is forgotten only after the unit is out. The shell has the command `daemon_remove` (no argument): it runs `uninstall` with the copy in `~/.local/bin` (or the daemon of the application when the copy is gone), then deletes the copy, and says whether a copy was there. The client runs it at the sign-out of a hosted hub in the desktop application (Sign out, and Change hub), before the logout, and then revokes the daemon with `revokeDaemonToken`, which the hub has already (no new hub API, so CMD-030 does not apply). When the hub cannot be reached, the removal on the computer still runs and the page stays with the sentence "The daemon is removed from this computer, but the hub could not be reached and still lists it. Revoke the daemon on the page of this computer in Devices when the hub answers." Choices made overnight, not yet confirmed: the daemon removes its unit and its token, and the shell removes the copy, because the Keychain item opens with no question only for the program that made it and the shell made the copy; `uninstall` is for the user unit only (no `--system`); the sentence keeps the page, as a token that stayed does; the hub is said to still list the daemon only when a copy was on the computer, so that a second sign-out goes on. Not built: the call from Settings, because the switch of the daemon in Settings does not exist on `dev` (task HM-T22 makes it; it calls `leaveDaemonHere` when the switch goes off); `uninstall` on Windows (it says that it is not built). A gap found: after a revocation the device keeps the source DAEMON (R-092 D-7), and the installation at the next sign-in (HM-T19) takes a device with the source DAEMON for one whose daemon reports, so it does not install the daemon again. The recommendation: HM-T20 or HM-T22 install again when the source is DAEMON and no copy is on this computer. |
| HM-T22 | The words and the switch (HMD-057): the sentence of the first run, the switch in Settings, and on the page Agent usage the control that installs the daemon on this computer in the place of the sentence of DEF-002. The mockup of the page changes in the same commit (PLN-019). | R-206 | In progress. The built part is in `dev` since the merge `3724621e` (branch `hosted/hm-t22-usage-states`), not checked by a person (the check is HT-061, step 6): the state of the install of the daemon of this computer (idle, installing, installed, failed with a reason in words) as one value in the client, and the page Agent usage of a hosted hub, which says that state in the place of "Coming soon". Not built: the sentence of the first run and the switch in Settings (HMD-056, HMD-057), a button that tries again (a new start of the application tries again), and the same state on the device page. A finding of the first real run: the two units of a Mac write their log lines nowhere; a file for them needs a second value in the unit text of the daemon, whose rule for that text is strict, so it is a task of its own. |
| HM-T23 | The security review of the daemon on a computer of a person (Section 7.1, "Security questions"; SF-004; W0): the place of the token, the copy in `~/.local/bin`, a job of the same user. Its findings go to [security-findings.md](../security-findings.md). | R-206 | Done in review (in `dev` since the merge `a0119d22`): findings SF-179 (Medium), SF-178, SF-175, SF-177 and SF-176 (Low) in [security-findings.md](../security-findings.md), section "The security review of the daemon on a computer of a person", on the branch `hosted/hm-t23-daemon-review`, not merged yet. A review of the code by an agent, with no second reviewer and no run. It writes down what a program of the same user can do and what the design accepts: a job of another person must not run as the user of the daemon (task W2, SF-004). No code is changed; each fix is an entry. It came after HM-T19, against the order of this table (see HM-T19). |
| HM-T24 | The link as a unit of the user (HMD-058, R-240 a), in four parts. (a) The link installs its own unit, as the daemon does: `anima-link unit install -state DIR -listen 127.0.0.1:PORT [-daemon-socket PATH]`, `unit remove` and `unit show` (`link/unit`). The unit names the program that runs the command; a program inside an application or a mounted image is refused, and a program that a different user can replace is refused. (b) The shell copies the link program out of the bundle, installs the unit, and uses the running link in place of a child of its own; the leave of a hub removes the unit. (c) The update of the link program with the application (HMD-055). (d) The check by a person. It comes before HM-T19. | R-240 | In progress. Part (a) is on `dev` and waits for HT-050. Parts (b) and (c) are built on the branch `hosted/hm-t24b-shell-link-unit` and wait for HT-059: when a hosted hub gives the device its access, the shell notes that a unit must keep the link; a join that follows copies the link program to `<application>/link/program` (until DEF-007: `~/.local/bin`), installs the unit, waits until its link answers, and then watches it in place of a child; a computer that is on the link already is marked and handed over at the next start of the application, so that the sign-in of now is not cut; when the unit cannot be made, the application runs the link itself as before. At each start the unit gets the link program of the application when the bytes differ (it follows the application in both directions: there is no version to compare, so the rule "never an older one" of HMD-055 is not met for the link). The leave of a hub removes the unit and the copy. Not built: the socket of the daemon (HM-T17), because the folder of the daemon does not exist before its enrolment; part (d) is HT-059. The link program does not build for Windows today (`link/statedir` uses calls that Windows does not have), which is not from this task: HMD-050 says that it must. |
| HM-T25 | The contract of the browser session of a hosted hub (HMD-061, HMD-062): the call of the cloud with the cloud key (K1 and the hosted contract), the cookie, the life of the session, the list and the end of sessions. | R-239 | Built on the branch `hosted/hm-t26-browser-session`: K1 (`contracts/schema.graphql`) has `hostedBrowserTicket(cloudKey)` and `hostedBrowserSignIn(ticket)`, with their codes; the database contract has the column of the idle rule. Different from the shape that was agreed with the session of the pool in one point: the cookie has `SameSite=Strict`, as the cookie of each hub has, not `Lax` (the account site and the gateway are one site, so the browser sends it after the hand-over). No list of sessions in the hub: the account page lists the sessions of the gateway (HMD-062), which is work of the pool and of the site. |
| HM-T26 | The hub side of HM-T25, with its command and its MCP tool where the plan of the command line asks for them (CMD-030). | R-239 | Built on the same branch, not checked with a gateway: the check is HT-066. The ticket is one use and 60 seconds, kept as a hash in memory. The trade is refused unless the request comes from the public origin of the hub. The session is a browser token of at most 12 hours that the hub refuses after 30 minutes with no request; an open socket counts as a request (it writes the use of its token at each check of its lease). A hosted hub also answers a request that names the host of its public origin and comes from that origin; a hub that is not hosted does not. The two calls have no command and no MCP tool, as `hostedDeviceInvite` has none: the reason is in the coverage test of the command line. Not built here: `anima-local-hub run --public-origin` and `--web-root` are on the branch `hosted/github-on-hosted-hub`; a hosted hub without them used the default public origin, which was the address of the gateway; since the review HM-T32 (SF-238) a hosted hub that the pool gave no public origin takes no browser. |
| HM-T27 | The web client on a hosted hub (HMD-059, HMD-063, HMD-066): no hub address page and no password page, "Sign out" that ends the session of the gateway too, the page that offers the application when the hub has no computer. The image of a hosted hub carries the web client. | R-239 | Built on the branch `hosted/hm-t27-web-client-door`, tested with a stand-in for the gateway, not checked with the gateway of the pool: the check is HT-080. The web client asks one time for each page load whether a gateway is in front of its hub (the path `/_door/client`, which only the gateway answers, with 404 and the code `no_such_route`); no contract of the hub changed. Behind the gateway: (1) a refusal of the gateway (`sign_in_needed`, `hub_not_ready`, `hub_failed`, `too_many_requests`) is read as its code and shown in plain words, where it was "Can't read the hub's answer" before; (2) a browser that must sign in goes to a page with no form (`/hub-sign-in`), which goes to the entry of the gateway (`/_door/enter`) by itself one time in a minute and offers "Try again" after that, so a hub that takes no session makes no loop; (3) "Sign out" ends the session of the hub, then sends one `POST` to `/_door/sign-out` and shows "Signed out" with no new page load, because the policy of the hub allows no form (`form-action 'none'`) and a new page would start a sign-in at once; (4) the hub is marked as a hosted one in the browser, so no screen names a VPN for it; (5) the empty list of devices says to install the application and to sign in there (HMD-066). It needs a new image of the hub, because the image carries the web client. Not built: a link to the download of the application in that sentence (no address for it is decided: HM-D20); Settings still shows the rows of the hub password and of the second factor, which a hosted hub does not use; the place a browser wanted before a session ended is not kept (it opens the list of devices); the state "paused or deleted hub" and the notice to pay of HMD-063 are pages of the gateway, not of the web client. The words of the new page and of the sentence are not approved by the operator. |
| HM-T28 | The use by a browser (HMD-064). Agreed with the session of the pool on 2026-11-19: the gateway sees each request and reports the use itself, so the hub reports nothing about browser sessions. Not built: the account site has no route for that report yet, so nothing tells the site that a browser session is open. The sleep rule of HMD-024 is not built either (private pool plan, T7), so no hub is stopped today. What stays for the hub: the presence of a device on the link (private pool plan, AC-D32). | R-239 (7) | No work in this repository. It waits for the route of the site and the report of the gateway; HMD-064 is not met before both exist. |
| HM-T29 | Connect GitHub on a hosted hub (HMD-068): nothing in the flow of the hub changes; a test runs the flow with the public origin of the gateway, and the words of the application say that the browser must be signed in at `hub.anima.ing`. The live check is an entry of [need-human-testing.md](../need-human-testing.md). | R-239 (6) | Built on the branch `hosted/hm-t29-github-hosted`, not merged; no person checked it (HT-104). The hub: `Source.connectPageUrl` (K1, K-E1 Section 7a) is `<public origin>/connect/github` for GitHub, null on a hub in the link mode with no public origin; nothing in the flow of the hub changed. The test `crates/hub/tests/it/sources/registration/hosted.rs` runs the whole flow on a hub of the pool (link mode, cloud key, `ANIMA_PUBLIC_ORIGIN`) through a stand-in of the gateway that passes the name of the browser, once with `https://hub.anima.ing` and once with a name of one hub (`https://h<20 letters or digits>.hub.anima.ing`): the links, the manifest (`redirect_url`, `setup_url`) and the pages follow the given origin, and the hub refuses each other name. `anima source kinds` (column BROWSER CONNECT) and the MCP tool `anima_sources_overview` show the value. The application asks for the field in a document of its own, counts a refusal (a hub of before) as "cannot", has no rule of its own any more (DEF-003), and says "Your browser must be signed in at hub.anima.ing with your Anima.ing account." for a page at `hub.anima.ing` or below it. Choices made overnight, not confirmed: the form of the field, R-311 (options and reason there); the words of the application. The address of each hub (AC-D45 of anima-cloud, R-304; HMD-068 and HMD-069 as changed): the pool gives each hosted hub `https://<hub id>.hub.anima.ing`, and the hub builds its links and the manifest of its App from it; the test with a name of one hub covers this case. An attempt to connect that is open when a hub moves to its own address is lost: the cookie of the flow belongs to the old host. The person starts again. |
| HM-T30 | The refusal of HMD-070: K-E1 gets the refusal, the hub makes no ticket, the application shows the sentence. | Not named by a ruling | Built on the branch `hosted/hm-t30-connect-refusal` (tests with the hub's routes and a database; no person checked it). A hub in the link mode that was given no `ANIMA_PUBLIC_ORIGIN` answers `CONFLICT` to `startGithubConnect` and `openGithubConnect` and makes no attempt and no ticket; the command line and an MCP tool get the same refusal. It needs a new image of the hub. The application has its own rule for the same case since DEF-003 (it offers no browser step on a hub at a port of this computer); that rule must stay until each hub refuses by itself, and it must then give way to a fact that the hub tells, so that the flow shows again when the pool gives a hub its public origin: task HM-T29. |
| HM-T31 | The default hub address of the clients (NET-005, DNS-001, INS-013): after the name moves, `hub.anima.ing` is the hosted service. What the application, the command line and the daemon do with that default must be decided and written before the name moves. For the devices of the operator that condition is answered (R-269, 2026-11-20): a device that is still on the old hub loses its hub at the move, he accepts that, and the name may move before this task is built. The task stays open for the clients of other people. | R-239 (5), R-269 | Built on the branch `hosted/hm-t31-old-clients` (tests of the three readers; no person checked it, and no old client met the real gateway). The rule: the default address stays `https://hub.anima.ing` in the command line and in the daemon, and a client that gets the refusal of the gateway there says in plain words that the address is the hosted service and gives the way on. (1) The command line: the answer `sign_in_needed` of the gateway is `UNAUTHENTICATED` with the words that this address is the hosted hub in a browser, that a hub of one's own is named with `--hub` or `ANIMA_HUB`, and that a hosted hub is opened in a browser or with the application; before, it said that the answer could not be read. (2) The daemon: `enrol` and `run` say the same for the status 401 with that body, and name `--hub` and the application. (3) The desktop application cannot read the refusal (the gateway sends no header that lets a page of a different origin read it), so it goes by the address: when the hub of its settings is `https://hub.anima.ing` and no answer comes, it says that the address is now the hosted hubs, and its sign-in leads to the first-run choices (the account, or a hub address) and not to the password page. It does not hold the move of the name (R-269). Not built: the sign-in of the command line to a hosted hub (OD-25 of the design specification); a change of the default address itself; the released application 0.2.1, which cannot be changed. The words are not approved by the operator. |
| HM-T32 | The review of the security of the gateway and of the browser session (HMD-067; R-239, answer 3). It gates the opening to other people, not the build and not the use by the operator. | R-239 (3) | Done in review on the branch `hosted/hm-t32-gateway-review` for the side of this repository (the browser session of the hub, the web client behind the gateway, Connect GitHub, the trust of the hub in the gateway, the move to one address for each hub); a second agent read the same code. The findings are in [security-findings.md](../security-findings.md), section "The security review of the browser session of a hosted hub": SF-238 (Medium; built on the branch, with tests), SF-239 (Medium), SF-236 (Medium), SF-237 (Low), SF-241 (Low) and SF-240 (Low), open. The tests `crates/hub/tests/it/link/hosted_origin.rs` show the safe behaviour: a hub at its own address answers only its own name, reads its cookie only from its own origin, and ends the browser session after 30 minutes with no request and after 12 hours. The findings of the gateway went to the session of the private repository. What gates the opening to other people (HMD-067): the correction of the gateway findings that the private plan marks must correct (in the first place that the gateway serves the address of a hub only to a session of the account of that hub), SF-238 merged and in the image, and the decision of the operator on SF-239 and SF-236. |
| HM-T33 | A one-line installation of the link and of the daemon for a computer with no application (R-240 c). The design is Section 8.1. | R-240 | In progress. The earlier installer is merged (`d689ef6fe`, review corrections `d2c46760d`, both ancestors of `dev`). No person checked it (HT-129). The bounded amendment R-447 is built locally on `t3/linux-lingering-consent`: offer Linux lingering with explicit consent. This does not build HM-T41 remote-access setup. The hub: `createComputerInstall(name)` (signed-in operator only) gives a link invite and a one-time claim, and `claimComputerEnrolment(claim, os)` (no token, through the link only, from the computer that joined with that invite) adds the computer to the devices in the site `Link` with the kind `server` and gives a daemon enrolment code (`crates/hub/src/fleet/link/graphql/computer.rs`, `devices/hub_device.rs`; tests `crates/hub/tests/it/link/computer.rs`). The command line: `anima link install <name>` shows the install code once. The MCP tool is not made: the answer is a secret (Section 7 of the plan of the command line). The script: `deploy/bin/anima-install` (tests `deploy/test/anima-install.test.ts` with a fake release folder and stand-ins of the two programs). Remaining work and evidence: (1) the dialog over Devices that gives the line in the web client of the hub (ruled by the user on 2026-11-22: a dialog, not its own page) (needs a mockup first, PLN-019); (2) the jobs `daemon` and `daemon-publish` of `release.yml` contain publication of `anima-link` and the script on `dev`; availability of a published, matching artifact is not checked in this amendment; (3) the release file of the client that holds the SHA-256 values of the line (T6d of WP-54). Choices made overnight, confirmed by the operator on 2026-11-21 ("Confirm and merge"): R-360, R-361, R-362, R-363 and R-359. |
| HM-T34 | The mode of the daemon for the container of a hosted hub (HMD-071, HMD-072, HMD-074): the figures of the container from its own control group, the bytes of the data of the hub, and nothing of the server. K8 changes (a batch with no drive list, a disk with no total), so it needs the approval of the text first (CON-001). Before the build, one read on a hub of the pool, by the operator or the orchestrating session, of what the container shows of its limits. | Not named by a ruling | Built, and in `dev` with the merge `3f78ce37e` (2026-11-20) of the branch `hosted/hm-t34-container-metrics`: R-305 approves the text of K8 Section 4 for this batch (CON-001). The read of a hub of the pool on 2026-11-20 (the orchestrating session, read only) decided the build: memory from `memory.max`, `memory.current` and `memory.stat` of the control group; the processor from `usage_usec` of `cpu.stat` against the processors that the container may run on, because `cpu.max` has no quota there (the 25 % of the pool is a weight); the disk from the files of `/var/lib/anima`, because `df` there shows the whole file system of the server. `anima-daemon run --hosted-hub DIR` reads no `/proc` file, runs no command and reads no GPU. Tests with the figures of that hub, and a test with the files of a server beside those of a container (HMD-074). HMD-072 may change with the new HMD-073. |
| HM-T35 | The hub of the pool runs its own daemon (HMD-046): the hub enrols it at its start with no step of a person, and `anima-local-hub run` starts it as one more member, only when the program is there, so that an image of before still runs. The image of the pool then carries the program (one line in the build of the image, in the private repository) and needs a new image. | R-142 (HMD-046) | Built, and in `dev` with the merge `19bc7fe07` (2026-11-21) of the branch `hosted/hm-t35-hub-daemon`; check HT-095. That branch adds the enrolment that holds across starts: `anima-local-hub` enrols the daemon only when its folder has no token or no configuration (an enrolment cut between the two files counts as none), so a start with both makes no code, no token and no device; the daemon of `run --hosted-hub` deletes a token that the hub refuses (`TOKEN_REFUSED` or `WRONG_DEVICE`) and ends, so the next start of the group enrols it again. Made overnight, not yet confirmed: the refusal is acted on at the next start of the group, not at once. Options: (A, taken) the daemon deletes the refused token and ends, and the next start enrols, with no change of the hub, of K8 or of the socket; (B) the hub writes a new code while it runs when it refuses its own daemon, so the daemon enrols again in seconds, which needs a route or a signal beyond K8 and the approval of its text (CON-001); (C) the hub checks at each start that its device has a live daemon token, which tells nothing of the token that the daemon holds. Reason: A recovers at the next wake of the hub (a hosted hub sleeps and wakes, HMD-062), adds no surface to the private socket, and a refusal is rare (an expired, revoked or restored token). A daemon token that a person revokes on the hub's own device thus comes back at the next start: the hub's row needs its figures (HMD-046). Not changed: the hub API (no root field of `contracts/schema.graphql`), so no command, MCP tool or client change (CMD-030). The image of the pool needs one line in its build in the private repository (`anima-daemon` built and copied into `/opt/anima/bin`) and a new image; that line is not made here. Before: built on the branch `hosted/hm-t34-container-metrics` after HM-T34: R-307 approves the text of K8 Section 1 for the socket of the hub for its own daemon (CON-001). The hub, in the hosted mode only, makes a socket for its own daemon by the rules of the link's socket (mode 0600, a folder of its own user, the peer's user checked) that reaches only the routes of K8 as from this computer (`ANIMA_OWN_DAEMON_SOCKET`), and at its start writes one enrolment code of its own device to a private file (`ANIMA_OWN_DAEMON_CODE_FILE`). `anima-local-hub run`, when the cloud key file is given and `anima-daemon` is in the folder of its programs, tells the hub both, gives the code to `anima-daemon enrol -` on standard input, removes the file and starts `anima-daemon run --hosted-hub <hub root>`; the end of that member does not end the group. Tests: the socket serves only `/daemon/v1/` with the peer 127.0.0.1, refuses a shared folder; the settings are refused outside the hosted mode; the specs of the member. The image of the pool must build and carry `anima-daemon` (private repository). Check HT-086. |
| HM-T39 | The half of the client of HMD-073 in form B (R-304): on the page of the hub, the figures of the account from the account (the route of the site in the application, the path of the gateway in a browser), in the one form of the contract: the plan, the hours awake and asleep, the amount of the month with its words, "data of your hub" and "disk used of the plan" as two figures, the time of the figures, "Not available just now", and the state with no sign-in of the account. The route of the site and the path of the gateway are in the private repositories. | R-304 | Built on the branch `hosted/hmd-073-usage`, not merged yet: the card "Plan and usage" on the Overview of the device of the kind `hub`, the reading from the path of the door `/_door/usage` in a browser and from the shell command `cloud_hub_usage` (`POST /v1/hub/usage`) in the application, and the form in [account-usage.md](../../contracts/account-usage.md), the answer of the pool as the sessions of the pool, of the site and of the hub agreed it on 2026-11-20 (the site adds `owes`). Not built: the route of the site and the path of the gateway (private repositories). Check HT-085. |
| HM-T40 | The sign-in of the command line alone to a hosted hub (R-381, OD-25; K-E5 Section 3b SGN-NEW-hosted): the flow of a one-time code at the Anima.ing cloud behind the account sign-in (HMD-032), the page `anima.ing/device`, and, after the approval, a one-time claim from the hub of the account with the cloud key (`hostedCommandLineClaim`, as `hostedDeviceInvite`), given to the waiting command with the address of the hub. The token never passes through the cloud. The security review is E0-6 T9 of [extensions-plan.md](../plans/extensions-plan.md). | R-381 | In progress: browser approval, cloud claim route and private-link CLI redemption implemented in isolated worktrees; local tests pass, coordinated release and live WorkOS check pending. |
| HM-T41 | Default-on remote access at machine setup (R-449, HMD-049): desktop detection, setup choices, persistent off controls, and regression checks. | R-449 | Access refinement merged into `dev` at `4beb1ca9c`; publication status correction merged at `9254a7020`. Settings cleanup is built on `settings/grouped-controls`, pending merge. R-448 adds compact capability rows and immediate per-protocol setup. Setup offers supported protocols on by default, skips desktop defaults without a desktop, keeps saved opt-outs, prepares SSH and supported sharing servers, verifies protocol replies and updates this computer on its hub. macOS Screen Sharing uses the required system setting; automatic Linux display installation supports Debian/Ubuntu with xrdp; automatic x11vnc installation is suspended because its application-level unixpw authentication cannot be established by the listener probe; Windows uses built-in RDP and an existing VNC server. The real-machine check is HT-182. The operator approved a Settings cleanup on 2026-11-23: remote access has its own persistent section under This computer, with a single prepare/verify/publish control path, preserved first-run choices, and accurate grouped navigation. The same review improves form save states, field-error association, responsive controls and plain-language status without changing access policy. |
| HM-T42 | First installation on a VPS: install the CLI, browser account sign-in, and enrollment through the existing device-bound enrollment claims (Section 8.2). | Operator request, 2026-11-23 | In progress: verified bundle bootstrap, CLI-only mode and daemon enrollment implemented locally. Release artifacts and site endpoint are not published. Existing HM-T33 installer remains separate. |
| HM-T43 | The texts of the contracts for the relay of a hosted hub (Section 6.13; CON-001): LNK-007 with a list of nodes and a move in place of an error, the read `linkRelay` in `contracts/hosted-relay.graphql`, and the address field of the access answer. Documents only. | R-454 | Done (2026-12-03, branch `hosted/hm-t43-relay-contracts`; R-667): LNK-007 in [one-click-plan.md](../plans/one-click/one-click-plan.md), [hosted-relay.graphql](../../contracts/hosted-relay.graphql) (the read `linkRelay`; it stays beside `schema.graphql` until HM-T48 serves it and moves it there) and [hosted-access.md](../../contracts/hosted-access.md) (the member `address`). |
| HM-T44 | The review of the relay path (Section 6.13.2): what a relay sees, whether the relay admits only known keys, the limits for each client of `derper` at the pinned version, and a hub that floods. Findings go to [security-findings.md](../security-findings.md). | R-454 | Done (2026-12-03, branch `hosted/hm-t44-relay-review`): [security-findings.md](../security-findings.md), the review of the relay path, one answer for each of the four questions (one "no finding" for the content; SF-401, SF-398, SF-397, SF-400, SF-399). Read from the code; no live relay. HM-D30 and HM-D31 stay open. |
| HM-T45 | The link: a relay of two or more nodes (HMD-077, HMD-078) in `-relay` and `relay.announce`, with the comparison of whole lists. | R-454 | Built, not Done (2026-12-03, branch `hosted/hm-t45-relay-nodes`): a comma list of nodes, compared as whole ordered lists; in the test bed, whose nodes are not meshed, a hub on two nodes keeps its address after a restart and a device reaches it with the first node stopped. The mesh steps are in [link.md](../procedures/setup/link.md), Section 9.5. No run with two servers: the human check HT-233 is Open. |
| HM-T46 | The link: a start with a different relay moves the hub (HMD-079), the record of who read the notice and the end of the move (HMD-080), the way back (HMD-081), and the three events. | R-454 | Built, not Done (2026-12-03, branch `hosted/hm-t46-relay-move`): a start with a different relay starts the link on the saved relay and announces (`link/relaymove`); it switches when each device of the last 30 days read the notice, or after 7 days, and starts again in the same process; after 3 failed starts in 10 minutes it goes back, and does not try that relay again for 7 days (HM-D33); the events are in the saved identity, in the log and in `relay.show` (the event list of the hub is HM-T58). Tested with test relays and one device on one computer; no hub on a real network moved: the human check HT-234 is Open. A hub that is given the Anima.ing relay keeps its shared relay (HMD-075) until the switch. |
| HM-T47 | `anima-local-hub run --link-relay` (HMD-076) and, on a hosted hub with a relay, no use of the default map (HMD-075). | R-454 | Not started. Approved (Section 8.3, R-454). |
| HM-T48 | The hub API: the read `linkRelay` (HMD-083), from `relay.show` of the link with the nodes, the kind, the next relay and the start of a move. | R-454 | Not started. Approved (Section 8.3, R-454). |
| HM-T49 | The command `anima link relay` (HMD-083, CMD-030). | R-454 | Not started. Approved (Section 8.3, R-454). |
| HM-T50 | The MCP read `link_relay` (HMD-083, CMD-030). | R-454 | Not started. Approved (Section 8.3, R-454). |
| HM-T51 | The relay row in the client (HMD-083, HMD-087) and the compare of the mockup [hosted-relay/index.html](../mockup/hosted-relay/index.html) (PLN-019). | R-454 | Not started. Approved (Section 8.3, R-454). |
| HM-T52 | A device that missed a move (HMD-082): the hub gives its current address to the pool service, and the device link takes the address from the account answer. The half of the account site and of the pool service is in the private repositories. | R-454 | Not started. Approved (Section 8.3, R-454). |
| HM-T53 | The steps for a self-hosted relay in `docs/procedures/setup/link.md` (HMD-086). | R-454 | In progress (2026-12-03, branch `hosted/hm-t53-relay-steps-docs`): [link.md](../procedures/setup/link.md), Section 9 gives the name, `derper` with its certificate and STUN port, and `-relay` of the link, each with its expected output. Not in it: the step with `--link-relay` of `anima-local-hub`, which comes with HM-T47. The `derper` log lines are from a start on loopback with a test certificate; no relay with a public name was run. |
| HM-T54 | The live check of a move on a hub of the pool with two real devices, one of them off during the move. It adds an entry `HT-nnn` to need-human-testing.md when HM-T46 and HM-T47 are built (PLN-014). | R-454 | Not started. Approved (Section 8.3, R-454). |
| HM-T58 | The hub writes each step of a relay move into its event list (HMD-079). The link cannot write an event of the hub: the hub reads `relay.show` of the link. Source HUB, so no contract changes. | Not named by a ruling | Not started. HMD-079 is approved (R-454). |
| HM-T59 | The start check of the link uses a key that follows from the private key of the hub (HMD-095). | R-671 | Not started. Approved (HM-D39, R-671). |
| HM-T60 | The link reports its keys to the relay controller (HMD-094, HMD-096) with `-relay-keys` and `-relay-keys-token-file`, as [hosted-relay-keys.md](../../contracts/hosted-relay-keys.md) gives. | R-671 | Not started. Approved (HM-D39, R-671). |
| HM-T61 | `anima-local-hub run --relay-keys` and `--relay-keys-token-file`, passed to the link. | R-671 | Not started. Approved (HM-D39, R-671). |
| HM-T62 | In the private pool service (anima-cloud), not in this repository: the relay controller. It takes the reports, keeps the map of keys to hubs, answers the check of `derper`, deletes keys as HMD-097 gives, and is monitored. | R-671 | Not started. Approved (HM-D39, R-671). |
| HM-T63 | In the private pool service (anima-cloud), not in this repository: `-verify-client-url` with no fail-open on both relay nodes, the firewall limits for each source address, and the token and both options at the launch of each hosted hub (HMD-093). | R-671 | Not started. Approved (HM-D39, R-671). |
| HM-T64 | The live check of the key check on the pool host. It adds an entry to need-human-testing.md (PLN-014). No hub gets the relay before it passes. | R-671 | Not started. Approved (HM-D39, R-671). |
| HM-T65 | The line of the Privacy page and the row of the outbound connection (HMD-098). | R-671 | Not started. Approved (HM-D39, R-671). |
| HM-T66 | In the private pool service (anima-cloud), not in this repository: the byte counter of the relay (OFR-015; the gate of HM-D34 and HM-D36). **What it counts:** for each calendar month (UTC), the bytes of the packets that the relay takes from the connections of the keys that a hub reported to the relay controller (HM-T62), summed for each hub over both nodes, each relayed packet one time, at its sender; for a self-hosted hub the sums of the hubs of one account are one sum (HM-D38). A direct path, STUN and the copy between the nodes are not counted. **Where it runs:** beside `derper` on the pool host, from the counts of `derper` for each client (`/debug/clients/`, `rxBytes`). Stock `derper` gives them for open connections only (SF-399), so a small change of `derper` must give the count at the end of a connection. Not the counts of the host firewall: they are for each source address, which hubs can share and which names no key. | R-672 | Not started. |
| HM-T67 | In the private pool service (anima-cloud), not in this repository: the relay slows the relayed traffic of a hub above its allowance and does not cut it off (HMD-075, OFR-015). The rate limit of `derper` at the pinned version (`-rate-config`) is one value for every client, so a limit for the keys of one hub needs a change of `derper`. | R-672 | Not started. |
| HM-T36 | The row `Hub` and its page show the three figures as HMD-073 says, and offer no protocol (HMD-046). The interface session owns the page Overview; the mockup of the row changes in the same commit (PLN-019). | Not named by a ruling | Built on the branch `hosted/hm-t36-hub-row`, not merged yet; check HT-091. The row `Hub` and its tile show the CPU as a share of the processors that the hub may use and the memory as used of the limit of its container ("0.8 of 2.0 GiB") in the places of the memory and the disk, and no disk (HMD-072); they offer no protocol and no set-up of screen sharing (HMD-046). The Overview of the hub shows the same two bars, no card Storage, and the card "What the hub keeps": the count of the devices, the count of the checks, and the days of history of the metrics and of the check results (the retention periods of HUB-005). K1 has no figure for three of them, so the client uses what exists: the limit of the memory is the bytes in use (the series `MEMORY_BYTES`, from the batches of the hub's own device on the list) over `memoryPercent`; the count of the processors that the hub may use is in no figure of K1, so the tooltip names the share only; the count of the checks is the sum of the checks of each device, read in pages of 200. Choices made overnight, not yet confirmed by the operator: the memory shows its percent until the first batch gives the bytes in use (at most 10 seconds); the days of history name the metrics and the check results only; the cards Storage and SSH host key are not drawn for the hub; the limit of the memory is rounded to the whole MiB; the CPU bar of the Overview has the note "of its processors". The mockups devices-v2 and device-overview-v2 (Frame 3) were changed and approved overnight by the orchestrator, human check pending. |
| HM-T37 | The repair of the unit of the link while the application runs (HMD-058): something outside the application can remove the unit or end its link (a cleaning tool). The loss that was seen on 2026-11-20 had a cause in the repository: the test `a_failed_swap_runs_the_link_before_again_on_its_own_port` of the shell called the join of the shell with a folder of the test, the shell took each installed unit for the unit of its folder, and ran the real `anima-link unit remove` of the computer. Corrected in the same branch: a unit is the unit of the application only when its file names the folder of the link of this application, so a test, or a second copy of the application with a different folder, removes no unit of a different folder; each removal by the application writes a line with its reason to the log. When the link that the application watches does not answer for about 30 seconds and its folder is marked for a unit, the shell installs and starts the unit again, makes the copy of the link program again when it is gone, and writes one line to the log. At most three times for each run of the application. | Not named by a ruling: a correction of HM-T24 part b, asked by the orchestrating session on 2026-11-20 after the observation | Built on the branch `hosted/hm-t24e-link-repair` (tests with a stand-in link program: the count of the looks, the unit that is installed again, a folder with no mark, a program that refuses, a unit of a different folder). Not checked on a real computer: the check is a part of HT-059. Not built: the same for the unit of the daemon, and a word on the device page while the link is down for this reason. |
| HM-T38 | Who is signed in on a hosted hub (HMD-061), after the operator's check of the hosted hub on 2026-11-20: on a hosted hub, Settings says "Signed in as owner with your Anima.ing account" and links to `https://cloud.anima.ing/account` ("Manage account and sign-in methods"); the hub shows no email, because the ticket of the gateway names no person (HMD-061) and the hub needs none. The Sign out of the phone layout ends the session of the gateway too, as the row of a wide window does. It needs HM-T27. | Not named by a ruling | Built on the branch `hosted/account-row`, which holds HM-T27; tested with a stand-in for the gateway, not checked with the gateway of the pool: the check is steps 8 and 9 of the check of HM-T27. |
| HM-T1 | Step 6 without the cloud: the first-run screens of "Sign in" in the client (HMD-022, HMD-023, HMD-037). One state for each step of Section 4.1, then the device list, and an error with a retry for cancelled, expired, no network and refused. The cloud is behind the interface `HostedAccount` in `apps/client/src/lib/hosted/`. After the sign-in, its call `access` gives one opaque `HubAccess` (what `link_join` takes, and the hub access token of this device). The app joins with it silently (`join.ts`: the link join, the token in the key store, the address). Two implementations: a stand-in for the tests and for `VITE_ANIMA_HOSTED=stand-in` (`?fail=step:problem` makes it fail once), and the real cloud, which is a stub that refuses each call. Not built: the cloud API (step 3), the hub side (step 4), the device key, the AuthKit device flow, the key store for the refresh token (HMD-034), and the opening of the system browser. Mockup: [first-run/index.html](../mockup/first-run/index.html). | R-127, R-128 | Done: built in a428809e, 6659c3c7 (screens), 875ddfc8, d2a9564b (mockup); merged to main with HM-T2 to HM-T7; HT-022 Passed (operator, 2026-11-17). |

### 8.1 The design of HM-T33: the one-line installation of a computer with no application (R-240 c)

This section is the design of task HM-T33. The choices of this design are R-360, R-361, R-362, R-363 and R-359 of [rulings.md](../rulings.md): made overnight, confirmed by the operator on 2026-11-21 ("Confirm and merge").

**R-447 (operator, 2026-11-23, first-hand in the main orchestration chat; read from that chat by this recording session; HM-T33; amendment of R-362).** The offered choice was “A) enrollment offers to configure operation after logout/reboot” or “B) it only prints the separate command.” The exact answer was: “A but also turns out i disabled my darawich serve”. A approves the bounded enrollment offer with explicit confirmation described here. It does not authorize access to, restart of, or deployment to the disabled Dawarich server. Generic enrollment is independent of Dawarich. It does not approve system units, silent elevation, or a change to macOS LaunchAgents. HM-T41 keeps ownership of SSH/RDP/VNC setup. No real logout or reboot result is recorded by this ruling. (The log holds this ruling, copied on 2026-11-28: [rulings.md](../rulings.md).)

**How the person gets the line.** The person who has no application on the computer is signed in to the hub somewhere else: in a browser at `hub.anima.ing`, or in the application of a different computer. Devices has "Add a computer with no application". The person types the name of the computer and chooses its system (Linux x86_64, or macOS). The page asks the hub for an install code (`createComputerInstall`, signed-in operator only, never an API key) and shows one line to copy and, apart from it, the install code, with the time until the code expires (15 minutes, as an invite, LNK-003). The code is not in the line: the script asks for it at the terminal with no echo, so that the code is never in the history of the shell. A script of automation gives the code on standard input instead. Until that page exists, a signed-in operator makes the code with `anima link install <name>` (check HT-129).

The line, with the values that the page fills in:

```sh
(f=$(mktemp) && trap 'rm -f "$f"' EXIT && curl -fsSL --proto '=https' --proto-redir '=https' 'https://releases.anima.ing/install/<version>/anima-install.sh' -o "$f" && printf '%s  %s\n' '<SHA-256 of the script>' "$f" | sha256sum -c - && sh "$f" --version '<version>' --target '<target>' --link-sha256 '<hex>' --daemon-sha256 '<hex>')
```

On macOS the check is `shasum -a 256 -c -`, as the install command of the daemon has today (MET-019).

**What the line downloads and how it is checked.** Three files of one release, each by its version in the path, never `latest`: the script `install/<version>/anima-install.sh`, and `anima-link` and `anima-daemon` from `<target>/<version>/` (ROL-005), where `<target>` is `linux-x86_64` or `darwin-universal`. The line checks the SHA-256 of the script before it runs it. The script checks the SHA-256 of each program before it keeps it, and stops with nothing installed when one differs. The page takes the three values from its release: the SHA-256 values of the two programs are in the signed release record of the target (ROL-003, ROL-004), and the page shows no line when the signature of the record does not hold. A program on macOS also has the Developer ID signature of the release, which the daemon checks at the socket (HMD-054). The shell of the server checks no signature: a fresh server has no tool for the signature of the updater (R-361).

**How the link joins the hub with no sign-in on the computer.** The install code is `anima-install.1.<claim>.<invite>`. The script reads it at the terminal, or on standard input when that is not a terminal, never as an argument (LNK-008). The invite is a link invite (LNK-003) that the hub made for the name. The script gives it to `anima-link join` on standard input. The claim is a one-time secret of 256 bits that the hub keeps as a hash in memory, as the claim of `hostedDeviceInvite` (R-129). It works once, until the invite expires, and only for a request that comes through the link from the device that joined with that invite. It gives a daemon enrolment code and nothing more: no token of an operator ever reaches the computer (R-360). A computer that is on the link already gets a claim and no invite. A new install code for a name cancels each open link invite of that name first, and the hub makes no install code for a name that two devices of the link have: names on the link are not unique, and the claim is bound to the name.

**How the daemon is enrolled.** After the join, the script installs the unit of the link with the socket of the daemon (`anima-link unit install -state <folder> -listen 127.0.0.1:<port> -daemon-socket <daemon folder>/link.sock`) and waits until the link answers at `/health` on the socket of the daemon. Then it sends `claimComputerEnrolment(claim, os)` to the hub through that socket, never through the port: the socket is in a folder of mode 0700 of the user, and a different program can listen on a port of 127.0.0.1 (K8 Section 1 gives the same rule for the token of the daemon). The claim works only for the sender of the link whose name is the name of the claim. A try from off the link does not spend it; a try from a different device of the link spends it. When the hub fails after the right computer sent the claim, the claim works again until it expires. The hub adds the computer to its devices when no device has its link address as its host: the name of the computer on the link, the kind `server`, the system, in the site `Link`, with no check (as HMD-044 for the application). The hub gives a daemon enrolment code for that device (MET-012). The script gives the code to `anima-daemon enrol --hub unix:<socket> -` on standard input and runs `anima-daemon install`. The daemon reaches the hub only through the socket (HMD-054). It turns on only what HMD-057 permits.

**User units only, with no administrator password.** The script refuses to run as root. The link is a `LaunchAgent` on macOS and a systemd user unit on Linux, as `anima-link unit install` makes it (HMD-058). The daemon is a unit of the user, as `anima-daemon install` makes it (HMD-053). The link program is in a folder of mode 0700 of the user, not in `~/.local/bin` (DEF-007). The copy of the daemon is `~/.local/bin/anima-daemon`, as the application puts it, so that an application installed later updates it (HMD-055). On Linux the script reads the lingering state of the current user. If it is off, it explains that lingering starts the user service manager at boot and keeps it after logout, and affects all units of that user, not only Anima. It offers to enable it only after explicit confirmation (R-447, which amends the lingering choice of R-362). Only the exact answer `yes` at a terminal, or the explicit option `--enable-linger`, permits the change. A piped install code, extra input, EOF or an interrupted prompt gives no consent. The option is for automation and is not part of the default generated install line. The script uses `loginctl --no-ask-password` for the current numeric user ID; it does not use sudo, ask for a password, or retry with more rights. It checks the state after an enable command before it reports configured lingering. A refused or unreadable state leaves enrollment in place and gives a separate command to run or ask an administrator to authorize. An explicit opt-in that cannot be fulfilled exits unsuccessfully. This is configuration evidence only: HT-129 must check real logout and reboot. macOS keeps its LaunchAgents and does not offer lingering. Removal does not disable lingering, because other units of the user can need it.

**A second run, and the removal.** A second run with a new install code puts the programs of the line in place (a new file, renamed into place), installs the two units again, and enrols the daemon again with the new code, which replaces its token. It joins only when the computer did not join before: when the computer joined and the code holds an invite, the name is a different one, and the script stops and says so. The port of the link stays the same. The script keeps a copy of itself beside the link. `sh <link folder>/anima-install.sh --remove` removes the unit and the copy of the daemon with its token (`anima-daemon uninstall`), the unit of the link, the link program, its key and its folder. It removes only a unit of the link whose `-state` argument is exactly its own folder, so it never removes the unit of the application; when the unit of the application is installed, it stops and removes nothing. It removes the daemon only when the script enrolled it (the file `daemon-installed` in the link folder). An installation stops when a daemon of the user is enrolled already and the script did not enrol it, for example the daemon of the application or of its own install (MET-019). The computer cannot revoke itself at the hub: it holds no token of an operator. So the script says that the hub still lists the computer, and the person removes it in Devices (R-363; different from HMD-056, which is for the application). When the application keeps the link of this computer, the script stops at the start: the application installs the daemon by itself (HMD-053).

**What still needs evidence.** Publication code for `anima-link` alone and the script is in `release.yml`, the jobs `daemon` and `daemon-publish`. Its presence does not prove that a matching release artifact is available; this amendment publishes nothing. The page of the web client: it needs its mockup first (PLN-019). A pool hub needs no change of the private repositories: the two calls are calls of the hub.

### 8.2 First installation and account sign-in on a VPS

The operator requested this extension on 2026-11-23: a copy-and-paste installation
command for a new VPS must lead into account sign-in and device enrollment.
HM-T42 owns this extension. HM-T33 still owns the existing installer and its Linux
lingering amendment; this extension must build on that work.

- The published installation entry point installs the `anima` command before
  asking the person to run an Anima command. Detect the supported operating system
  and architecture, verify release artifacts, and report unsupported systems
  before changing an installation. The public command must contain no credential.
- On first interactive use, offer to enroll this machine. Use the account flow of
  HM-T40 and CLI T16: show a short-lived code and browser address that the person
  can open on another computer. Reuse the browser's Anima/WorkOS sign-in. Do not
  ask for a hub password or a WorkOS password in the terminal.
- Identify the selected account, hub and device name before enrollment. Obtain the
  installation claim through the authenticated flow and pass it to the existing
  installer through standard input. Do not put it in arguments, shell history,
  logs or the published installation command.
- Install the private link and device daemon through the existing enrollment path.
  Their device credentials are distinct from the operator's CLI session. Ending
  that session must not remove an enrolled device or stop its hosted applications.
- Preserve an existing enrollment on a rerun. Resume a failed step without making
  a duplicate device. Report separately whether the CLI is installed, account
  sign-in succeeded, and the daemon is enrolled and running.
- Keep CLI-only installation available. Unattended installation must not wait for
  a browser or terminal prompt: accept the supported enrollment credential on
  standard input, or fail with an actionable instruction. Do not place the
  operator's full account credentials on a VPS merely to run its daemon.
- Follow HM-T33's explicit consent for Linux lingering. A root SSH session must
  receive a clear supported-user setup instruction until a reviewed root bootstrap
  exists; do not silently run the account session and daemon as root.
- Publish the final copy-and-paste command only after the release workflow serves
  the entry point and verified artifacts. A proposed URL is not a working command.

Acceptance checks: a fresh supported VPS with no `anima` binary; approval in an
already-signed-in browser on a different computer; cancellation and expiry;
interrupted installation followed by rerun; existing enrollment; unsupported
architecture; root SSH; and unattended installation without a credential. Verify
that signing out of the approving browser follows OD-E32, and that revoking the
CLI session does not stop the enrolled daemon. Live account and VPS checks remain
human checks; fixture tests do not prove those outcomes.

Dependencies: E0-6 T8, HM-T40, CLI T14–T17 where applicable, and the existing HM-T33
installer. OD-E32 was decided by the operator on 2026-11-23: remote CLI sessions
have no fixed or inactivity expiry, remain independent of the approving browser,
and can be explicitly revoked. One-time approval codes and enrollment claims
still expire; device enrollment remains independent of the CLI session.

### 8.3 The relay of a hosted hub: the tasks (approved, R-454; 2026-11-25)

Each task is one pull request. R-454 names these tasks, so they may start in wave order (PLN-007).
The deployment of the relay servers, the launch option of each hub, the run list of the move
and the check of the relay that the hubs on the first pool host use now are tasks T40 to T44
of the private pool service. They are not in this repository.

| Task | Wave | Requirements | Pass when | Check commands |
| --- | --- | --- | --- | --- |
| HM-T43 | 0 | HMD-075 to HMD-087 (texts) | LNK-007 in one-click-plan.md, `contracts/hosted-relay.graphql` and the hosted access contract hold the new texts, and a ruling names them (CON-001). Fail: a contract changes with no ruling. | `bun run quality:register`, `bun run quality:documents` |
| HM-T44 | 0 | Section 6.13.2 | security-findings.md has one finding or one "no finding" line for each of the four questions, each with its evidence. Fail: a question with no answer. | `bun run quality:documents` |
| HM-T45 | 1 | HMD-077, HMD-078 | A test hub with a relay of two nodes in the test bed keeps its address after a restart; with the first node stopped, a device reaches the hub through the second; `relay.announce` takes a list; two lists with the same first node and a different second node are not the same relay. Fail: any of these. | `cd link && go test ./...`, `bun run gates` |
| HM-T46 | 1 | HMD-079 to HMD-081 | In the test bed: a start with a different relay starts on the saved relay and announces; the switch comes when each device read the notice, or at the end of the period (the clock is a parameter); a new relay that refuses the hub three times takes the hub back; each step writes its event; a device that read the notice reaches the hub after the switch. Fail: the link stops with `errRelayIsSet` when it is given a different relay. | `cd link && go test ./...`, `bun run gates` |
| HM-T47 | 2 | HMD-075, HMD-076 | `anima-local-hub run --link-relay a.example:443,b.example:443` starts `anima-link hub ... -relay a.example:443,b.example:443`; with no option the arguments do not change (the test of today passes); a hosted hub with the option fetches no relay map. Fail: a run with no option changes. | `cargo test -p anima-local-hub`, `bun run gates` |
| HM-T48 | 2 | HMD-083 | The read `linkRelay` gives the name, the nodes, the kind (`OWN` or `SHARED`), the next relay and the start of a move, for an operator token and for a read API key; no write exists. Fail: a field that the link does not give is guessed. | `cargo test -p anima-hub`, `bun run gates` |
| HM-T49 | 3 | HMD-083 | `anima link relay` prints the same fields, and `--json` gives them as JSON. | `cargo test -p anima-cli`, `bun run gates` |
| HM-T50 | 3 | HMD-083 | The MCP read `link_relay` gives the same fields; the tool list marks it read-only. | `cargo test -p anima-cli`, `bun run gates` |
| HM-T51 | 4 | HMD-083, HMD-087 | The relay row shows the three kinds with their words, a move in progress and its start; on a hosted hub it has no control; the mockup row in mockup/README.md is compared at 1040 px in the light and dark appearance. Fail: a control that changes the relay of a hosted hub. | `bun run --cwd apps/client test`, `bun run gates` |
| HM-T52 | 4 | HMD-082 | A test device with an old address takes the address of the account answer when it is the same hub, and refuses an address of another hub; no log line holds the address. | `cd link && go test ./...`, `cargo test -p anima-hub`, `bun run gates` |
| HM-T53 | 4 | HMD-086 | The procedure gives each step with a command and its expected output, and its links resolve. | `bun run quality:documents` |
| HM-T54 | 5 | HMD-079 to HMD-082 | An entry `HT-nnn` exists with its steps. Only the operator sets it to Passed or Failed. | `bun run quality:documents` |
| HM-T58 | 2 | HMD-079 | After a move in the test bed, the event list of the hub holds one event for each step that `relay.show` gives, once each, also after a restart of the hub; no event holds a hub address. Fail: a step with no event, or with two. | `cargo test -p anima-hub`, `bun run gates` |

Waves: wave 0 may start (R-454). Wave 1 needs HM-T43. Wave 2 needs HM-T45 (for HM-T47) and
HM-T46 (for HM-T48). Waves 3 and 4 follow CMD-030 (hub API, then command, then MCP, then client).
HM-T52 also needs the private half of the account. Wave 5 needs a new hub image with HM-T47.

**Out of scope.** The free hub in the application; Headscale and the VPN; a relay map of our
own; the relay servers and their deployment (private pool service); billing.

**Always.** Keep LNK-008: no address, pre-shared key or invite in a log, an event or an error.
Keep the behaviour of a hub that is given no relay. Write each event of a move. Test each
failure case of Section 6.13.2 that the test bed can make.

**Ask first.** A change to the address format; any write to the relay through the hub API; a
change to the notice port or to the 5-minute read of the notice; a new dependency.

**Never.** Use `-replace-relay` in an automatic path; put a hub address in DNS for a hosted hub;
give a person or an agent a way to change the relay of a hosted hub; push to `main`.

### 8.4 Game-style meter of hosted limits (tasks HM-T55 to HM-T57)

Nothing in this table is approved. No task starts until a ruling names it (PLN-007). HM-D32 is open. The Usage look itself is tasks TH164 to TH168 of [agent-threads.md](../proposals/agent-threads.md) Section 6.13.

| Task | Does | Needs | Pass | State |
| --- | --- | --- | --- | --- |
| HM-T55 | Record this section and the pointers in Section 9. No code. | A ruling that names this task, or the planner commit that lands the text | Section 6.14 and HM-D32 are in this document. `bun run quality:register` and `bun run quality:documents` pass. | Not started |
| HM-T56 | Feed the Usage meter from the real figures of HMD-017, so a compute bar has a reading (HMD-090). Do not invent a usage line (HM-D2 stays open). | HMD-017's own implementation task; a ruling that names this task | The compute bar is absent when there is no reading, and present only with a number and a unit from HMD-017. | Not started |
| HM-T57 | When a later plan lands per-account relay metering, connect that reading to the relay bar of HMD-089 and TH168. This task does not design the metering. | That later metering plan, landed; TH168; a ruling that names this task | The relay bar is absent until a per-account count exists; once present, it follows the existing reset and invents no mid-month regen. | Not started |

Always: do not copy a private vault fact into the public repository; omit a bar that has no reading; do not amend HMD-037 without a ruling.

Ask first: a look step after sign-in while HM-D32 is open or decided as B; a new price or refill rule; designing per-account relay metering inside these tasks.

Never: force-push; push to `main`; show a fake relay or compute bar.

Out of scope: potions; plan prices; the design of relay metering; the Usage styles (agent-threads.md).

### 8.5 The key check of the relay: the tasks (R-671; approved, HM-D39; 2026-12-03)

Each task is one pull request. R-671 asks for the build and approves the tasks (HM-D39). HM-T62 and
HM-T63 are in the private pool service. The tasks of that service that give a hub the relay (T40 to T44), and the live
move (HM-T54), wait for HM-T64.

| Task | Wave | Requirements | Pass when | Check commands |
| --- | --- | --- | --- | --- |
| HM-T59 | 1 | HMD-095 | Two starts of one hub ask a relay, which admits only known keys, with the same two keys, and the second key cannot be made from the public key of the hub. Fail: a start asks with a new key. | `cd link && go test ./...` |
| HM-T62 | 1 | HMD-094, HMD-097 | A report gets `204`; the check of `derper` then answers yes for each key of the report and no for each other key; a key is gone after each of the four events of HMD-097. | The checks of the private repository |
| HM-T60 | 2 | HMD-094, HMD-096 | In the test bed, with a relay that admits only reported keys: the hub starts, and a device joins, renews its key and connects; a removed device is refused at its next connection; with the controller stopped, no invite is given and a renewal keeps the old key; no log line holds the token. Fail: a key that connects before the controller took it. | `cd link && go test ./...` |
| HM-T61 | 3 | HMD-094 | With both options, `anima-link hub` gets `-relay-keys` and `-relay-keys-token-file`; with neither, its arguments do not change; one alone is refused. | `cargo test -p anima-local-hub`, `bun run gates` |
| HM-T65 | 3 | HMD-098 | The Privacy page holds the line, and the page of the outbound connections holds the connection. | `bun run quality:documents` |
| HM-T63 | 4 | HMD-093 | Both nodes refuse an unknown key; with the controller stopped they admit none; one source address that passes its limit is limited. | The checks of the private repository |
| HM-T64 | 5 | HMD-093 to HMD-096 | An entry in need-human-testing.md gives the steps with a real hub, a real device and an unknown key. Only the operator sets it to Passed or Failed. | `bun run quality:documents` |

Wave 2 needs HM-T59. Wave 3 needs HM-T60, and HM-T61 also needs HM-T47. Wave 4 needs HM-T61, HM-T62 and a hub image
that holds them. Wave 5 needs HM-T63.

### 8.6 The count and the limit of the relay allowance (HM-D34; R-672; 2026-12-03)

Both tasks are in the private pool service. No free hub, hosted or in the application, gets the relay of Anima.ing
before both pass (HMD-075), and none before HM-T64 passes.

| Task | Needs | Pass when | Check commands |
| --- | --- | --- | --- |
| HM-T66 | HM-T62, HM-T63 | After traffic of a known size between a hub and a device, on one node and across both, the month's sum of that hub is the size of the packets sent, and the sum of a second hub does not change; the bytes of a connection that ended between two reads are in the sum. Fail: bytes that are lost, or counted two times. | The checks of the private repository |
| HM-T67 | HM-T66 | A hub above its allowance gets a lower rate and stays connected; a hub below it does not change. Fail: a cut, or a second hub that is slowed. | The checks of the private repository |

## 9. Changes that this proposal needs in other documents

| Document | Change |
| --- | --- |
| [one-click-plan.md](../plans/one-click/one-click-plan.md) Section 1.3 | Hosted row: the shared pool, not one VPS for each customer (HM-R4). Done in the commit of this proposal, with a pointer to this file. |
| [one-click-plan.md](../plans/one-click/one-click-plan.md) OR-5 | The directory gives access to a hosted hub (HM-R2). Done in the same commit. |
| [shared-pool-hosting.md](shared-pool-hosting.md) | Remove Headscale from the instance stack; one relay for each pool host (Section 3, fact 4). Not done. Section 6.13 (approved, R-454) gives the relay of a paid hosted hub: an Anima.ing relay of two nodes on the pool host itself (HM-D22, HM-D23). |
| [one-click-plan.md](../plans/one-click/one-click-plan.md) LNK-007 | A pointer to Section 6.13 for the relay of a hosted hub; the new LNK texts are task HM-T43 (R-667). Pointer done in the commit of Section 6.13 (2026-11-24). |
| Design specification | A delta for the account login of a hosted hub, NET-001 and the first run. Not written. |
| S6 task breakdown | "Sign in" as the primary choice. The client does it (HM-T1); the S6 task breakdown does not yet name it. |
| [agent-threads.md](../proposals/agent-threads.md) Section 4.20 | A pointer: the Usage look, the styles and accessibility are owned there (THR-238 to THR-246). This document owns the quantities and HM-D32. |

The update of a hosted hub (2026-11-18): the operator said that the method of today, delete and make again, "needs a better method". The pool service in the private repository owns the method. What the hub program must permit is decision OD-ROL-16 of [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md), which is decided (R-189, 2026-11-18: "B: volume, copy, replace"): a volume for each hub, a copy of the whole root of the stopped hub, then the new image on the same volume. That section lists what the pool plan must take. Until it exists the operator deletes his own hub by hand.

## Council follow-up: first use and the service promise (2026-11-18)

R-152 names the preparation below. It changes no approved requirement or contract. Read current `main` and the claims before taking a task. A source review is not a Passed human check. The task owner records the tested build and the result; unknown results stay unknown.

| Task | Work and acceptance | Depends on | State |
| --- | --- | --- | --- |
| HM-C1 | Compare the published installer and its source commit with the hosted functions it carries. Read the release record and HT-022; keep the operator's existing sign-in proof. Produce one packet: artifact, version, checksum, included functions, missing proof. Do not infer that a development build is the published build. | Release owner; [releases.md](../procedures/releases.md); HT-022 | Not started. Preparation only (R-152) |
| HM-C2 | Prepare one pilot worksheet: ordinary download, install, sign in, own computer visible, first useful session, quit and reopen the same hub. Record assistance, exclusions and the first failed step. Successful SSH, the ended session record and a fresh read after reopen are separate observations. HM-C1 supplies the artifact; this is one pilot, not one per agent. | HM-C1; the session path in HM-T12 to HM-T15; HM-D7; HMD-015; operator permission for the participant and target | Not started. Preparation only; live execution is blocked |
| HM-C3 | Compare the explanation at sign-in with what the hub can read: private transport, server-readable credentials and client-sealed records are separate. Give the owner proposed wording with code evidence. Do not claim that a staff-access policy prevents technical access. | HMD-015; HM-D7; custody decisions of the owner | Not started. Preparation only; publishing new wording waits for owner review |
| HM-C4 | Prepare three fixed timelines for hub sleep and daemon backfill. For each, separate readings stored later from checks performed at the time. A reconciliation timestamp is discovery time unless both actual sleep endpoints are known. List the missing source of an account-scoped sleep interval. | HMD-028; private sleep/wake owner; no new public interface is approved | Not started. Preparation only; display changes are blocked |

HM-D2 and HM-D8 also need the case where an account keeps a device connected for the whole measurement period. A powered-on computer alone does not prove that its account link stayed connected. The private pool plan owns the cost and capacity calculation.

### HM-T41 macOS setup evidence

The row action uses the existing private SSH server installer. It does not turn on global Remote Login. For Screen Sharing, [Apple’s Remote Desktop guide](https://support.apple.com/en-md/guide/remote-desktop/apd8b1c65bd/mac) says the kickstart tool cannot enable Screen Sharing on macOS 12.1 or later. [Apple’s managed-device procedure](https://support.apple.com/en-us/102024) requires an MDM command, which enables Remote Management for all users. Anima is not an MDM enrollment tool. The refinement therefore keeps the local Sharing settings action and checks the protocol when the person returns; it does not automate clicks, grant TCC access, or enable Remote Management for all users. A protocol response proves a listener, not an authenticated screen-control session; the latter stays in HT-182.

Local checks for the refinement (2026-11-23): the client suite passed 5,981 tests before the final focus/opt-out hardening; the final focused setup suite passed 8 tests. Native setup fixtures passed 3 tests on macOS. Format, Clippy, client lint, types, build and the five quality checks passed through the fast runner against the dependency `9c824d0e5`. Deploy workspace-map checks passed 105 tests with 2 skipped. The PostgreSQL wrapper, full native suite, pinning window test and GitHub gates did not run for this refinement. No actual OS setting or installed application changed. No new hub API or remote command was added: this refines the local consent UI for the existing port/setup operations. The branch is held locally for a separate security review before push.

HM-T41 security correction (2026-11-23): a VNC banner alone does not establish authentication. Local setup now exchanges the RFB version and reads a bounded security-type offer. It admits only the gateway's known 3.8 and Apple 3.889 dialects with a nonempty offer that includes VNC password (2) or Apple account (30). Every offered method must require recognized authentication. On Apple 3.889 only, the offer may also contain RSA/SRP (33), Kerberos/GSSAPI (35), and direct SRP (36). These companion methods alone do not establish gateway compatibility. None, mixed unauthenticated offers, unknown methods, older/unknown dialects, malformed or incomplete replies, and timeouts keep the private port closed. This establishes the advertised mandatory authentication method; it does not prove credential success, secure transport, or a full screen session.

The former managed x11vnc installer used `-unixpw`, which authenticates through an application-level login screen even when the RFB method is None. A protocol probe cannot establish that this login configuration belongs to the listener. The installer is therefore removed from automatic setup rather than installing a server that the check cannot admit. Existing x11vnc screen-login modes remain unsupported by automatic admission until a trusted association between listener and authentication configuration is built. This is a capability limitation, not a claim that every RFB None server lacks an application login. Existing system services and configuration are not altered by the correction. Sources: [RFC 6143 security negotiation](https://www.rfc-editor.org/rfc/rfc6143.html), [x11vnc account login documentation](https://github.com/LibVNC/x11vnc/blob/master/x11vnc.1).

Security correction evidence: the anonymous-listener regression failed against the previous banner-only logic, then passed with the negotiation check. Four in-memory stream tests cover authenticated-only offers, None/mixed/unknown offers, both admitted dialects, malformed/unsupported versions, truncated replies, the 255-method wire bound and the two-second timeout. No credentials are sent. The macOS Clippy checks of remote-login and anima-app passed. Combined format, client lint/types/tests and quality gates passed through a filtered non-database fast run; native fixture tests used no OS services or settings. The branch still waits for independent review of the combined final commit; no push or installation is part of this correction.

HM-T41 Apple compatibility correction (2026-11-23): the operator reported that Screen Sharing was on but setup rejected it in installed commit `0a806e307`. The build owner supplied the credential-free Apple 3.889 offer `30, 33, 36, 35`. The exact offer is now a synthetic stream fixture. The extra methods are classified from the implementation author's [constants](https://github.com/Chapoly1305/libvncserver/blob/b16271e95d53aae7a93c3d5bc9b86f6072ab3a56/include/rfb/rfbproto.h#L303-L306) and [credential-dependent authentication handlers](https://github.com/Chapoly1305/libvncserver/blob/b16271e95d53aae7a93c3d5bc9b86f6072ab3a56/src/libvncclient/ardauth.c) submitted in [LibVNC PR 698](https://github.com/LibVNC/libvncserver/pull/698). This is reverse-engineered implementation evidence, not an Apple specification or merged LibVNC support claim. The check requires a gateway-supported 2 or 30 path as well as the known authenticated companions; it does not select or implement the extra methods. Unknown companions and None remain rejected, as do companion-only offers and these extensions under a non-Apple dialect. Neither credential success nor transport encryption is inferred.

The native response now distinguishes a connected listener from verified protocol readiness. The setup row reports an unverified listener with Check again and authentication guidance, instead of telling the person that Screen Sharing is off. Rechecking still performs the authentication gate before opening a private port. No OS settings, credentials, or real sessions were used in this correction. The human check remains Open after the reported failure. Independent review of the final local commit precedes any rebuild or push.

Compatibility validation: both the exact Apple-offer regression and the listener-status UI regression failed before the repair. All five synthetic protocol tests, three native setup fixtures, and eleven focused client tests passed after it. The filtered non-database fast run passed nine checks, including all 5,985 client tests in 585 files, client lint/types, formatting and the quality gates. macOS Clippy for remote-login and anima-app passed; the existing rust-objcopy/libLLVM build-script warning remains. Final copy avoids claiming that a read-only listener check closes preexisting port access; setup still closes the port when authentication verification fails. No full macOS/PostgreSQL wrapper, app bundle, installation or live session was run.

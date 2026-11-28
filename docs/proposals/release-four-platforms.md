---
kind: Proposal, with a task table
state: Direction decided
evidence: R-158 (operator, 2026-11-18) decides OD-REL-1 to OD-REL-7 and OD-ROL-15, approves RLS-001, RLS-002, RLS-006 and RLS-012, and names the tasks U2, U12, M5-3 to M5-6 and R10 of the owner plans. The other requirements of RLS-001 to RLS-014 are not approved. Version 4 (2026-11-28) reconciles the rollout evidence. Version 3 (2026-11-18) adds Section 9, which approves nothing. It serves Section 4, rows 4.1, 4.14 and 4.18. The tasks RF1 to RF4 are Not started and no ruling names them.
---

# Proposal: one release for four platforms (macOS, Linux, iOS, Android)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

| Item | Value |
| --- | --- |
| Document | Proposal: the one release path for the four targets, and the order of the work |
| Version | 4 |
| Date | 2026-11-28 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | The header of this document holds the state (PLN-020). History: version 1 was a Draft. Version 2 (2026-11-18): the operator decided OD-REL-1 to OD-REL-7 and OD-ROL-15 (R-158). RLS-001, RLS-002, RLS-006 and RLS-012 are approved. Each other RLS requirement stays proposed (PLN-007). The owner plans list work with its own approval. It stays a proposal: the operator approved the direction and four requirements, not the document (PLN-018). |
| Serves | Work plan Section 4, row 4.1 (the release of Anima, tasks R1 to R7), row 4.14 (the mobile clients) and row 4.18 (the update of the daemon and the hub, which holds the release record and decision OD-ROL-15) |
| Related | [releases.md](../procedures/releases.md), [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md), [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md), [mobile-plan.md](../plans/mobile-plan.md), [s12-packaging-tasks.md](../plans/one-click/s12-packaging-tasks.md), the design specification Sections 3.9 to 3.12 |
| Identifiers | RLS-001 to RLS-014, OD-REL-1 to OD-REL-7, tasks RF1 to RF4 |

This document obeys the writing rules in Section 0 of the design specification.

## 1. The request, and what this document owns

The operator said on 2026-11-18: "we also need to be thinking about IOS, mac, linux and android release now". He asked for a plan of the release of the four platforms.

Two more sentences of the operator of 2026-11-18 apply. Each is a direction. No ruling has them.

- On the file store: "keeping it on R2 is okay".
- On the place of the release work: "We should probably switch the deploy onto the hetzner service anyway shouldn't we". No person decided which server. Section 5 uses this sentence as one input.

Other plans own parts of the release. This document does not copy them (PLN-016). It owns only:

1. The rule that one release is one version and one commit on the four targets (Section 4).
2. The comparison of the four targets: the state, the gap, the keys (Sections 2, 3 and 5).
3. The order of the work across the plans (Section 6).

| Subject | Owner |
| --- | --- |
| What is released now | [releases.md](../procedures/releases.md), "Release record" |
| The update of the desktop application, the builds, the installation, the website links | The design specification Sections 3.9 (UPD), 3.10 (BLD), 3.11 (INS) and 3.12 (SITE) |
| The corrections of the release and the first release (R1 to R8d); the release as work of a project (groups W, B, A) | [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) |
| The release record as a signed list, the daemon files, the place of the signing key (OD-ROL-15, task U2) | [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) |
| The mobile clients: the identifier, the key store, the signatures, the first builds (OD-M5, OD-M8, M5-1, M5-2) | [mobile-plan.md](../plans/mobile-plan.md) |
| The content of the desktop bundle | [s12-packaging-tasks.md](../plans/one-click/s12-packaging-tasks.md) |
| Each check that only a person can do | [need-human-testing.md](../need-human-testing.md) |

Why a proposal and not a change to one plan: each plan above owns one target or one part. No plan owns the rule for the four targets together or the order between the plans. Each task that has an owner got its row in that owner in the commit of this version (Section 6).

## 2. The state now

Source and release evidence checked on 2026-11-28. The source snapshots are `origin/dev` at
`07343bb87` and `origin/main` at `abfffd8cf`. [The release record](../procedures/releases.md#release-record)
owns the published desktop versions. A build in GitHub Actions can pass without starting on a device.

| Target | Delivery observed | Build and release path | Checks still open |
| --- | --- | --- | --- |
| macOS (one universal bundle) | Both public feeds gave 0.2.1. The release record has the signature and notarization evidence. | The desktop workflow built macOS at `abfffd8cf`. The Mac gates failed, and signing the updater and publishing were skipped. [Run 45095045255](https://github.com/TheArctesian/anima.ing/actions/runs/45095045255). | Installed update in REL-1 and HT-036. |
| Linux (`linux-x86_64`) | The public feed gave HTTP 404. | The same workflow built the AppImage. An earlier signed trial passed, with publication skipped. [Run 44779969903](https://github.com/TheArctesian/anima.ing/actions/runs/44779969903). | Start the current AppImage and test an installed update in HT-036 and REL-1. HT-016 covers the separate Builds builder. |
| iOS | Internal TestFlight had 0.8.40 (900.3.22) from `30cd86683`. The workflow signed it, uploaded it and assigned it to Anima Internal. Public tester availability for a current build is unknown. [Run 46132137504](https://github.com/TheArctesian/anima.ing/actions/runs/46132137504). | The [TestFlight workflow](../../.github/workflows/testflight.yml) uses the internal group for `dev` and the external group for `main` (M5-8). TestFlight delivers updates (MOB-007). | TestFlight installation on a real phone (HT-046, HT-053), account sign-in (HT-055) and the link (HT-025). Apple review applies to the external track. |
| Android | The GitHub release list and Android tags had no published APK. | The [Android workflow](../../.github/workflows/android-release.yml) builds, signs and prepares an APK for GitHub Releases under M5-5 and M5-7. At `abfffd8cf`, the gates passed and the unsigned build failed. Sign and publish were skipped. The SDK manager repair `1fead6528` is on `dev` and awaits a release run. [Run 45095045206](https://github.com/TheArctesian/anima.ing/actions/runs/45095045206). | Signed installation and update on a real phone, an official F-Droid rebuild and catalog update (HT-143), and the hub-checked R2 path (R10). |

## 3. The gap for each target

### 3.1 macOS

The desktop workflow can build and sign a trial. R7 and B8d still need public feeds from a
successful workflow release and a real installed update. See
[the desktop release procedure](../procedures/releases.md#the-release-workflow) and
[the release tasks](../plans/projects-and-builds-plan.md).

### 3.2 Linux

R-192 and HT-036 call for the current AppImage to start on a Linux computer. R7 and B8d
track publication and the installed update. The Builds publisher has desktop retention on
`dev` (R9, BLD-086). The live R2 check is HT-202.

### 3.3 iOS

The phone account sign-in and native session storage are on `dev` (M3-4 and M5-1).
[The mobile plan](../plans/mobile-plan.md) records the build and device evidence.
HT-025, HT-055 and the remaining parts of HT-144 are open. R-158 governs first delivery
to other persons.

iOS has a signed internal TestFlight build. The current external group result and Apple review
state still need evidence. See M5-4, M5-8 and HT-046.

### 3.4 Android

The sign-in, link and session requirements of Section 3.3 also apply to Android. Android has
a Linux APK recipe, a draft F-Droid recipe and a separate GitHub Releases workflow.
The workflow checks the signed APK certificate and its package and version. The signing and
publication jobs still need a successful run. See M5-5, M5-7 and
[the Android build procedure](../procedures/setup/android-apk.md). R10 owns hub verification,
R2 publication and the target feed. M5-6 owns the client notice that needs that feed.

## 4. What must be the same on the four targets

R-158 approves RLS-001, RLS-002, RLS-006 and RLS-012. Each other requirement below is proposed and not approved.

- **RLS-001.** A release must have one version and one commit for each target: macOS, Linux, iOS and Android. ROL-001 says this for the programs of the desktop release; this requirement adds the two mobile applications.
- **RLS-002.** A target that did not build keeps its older version (as UPD-009). A release must not wait for a store review. The release record shows the version of each target.
- **RLS-003.** The build number of the iOS application and the version code of the Android application must come from the release version by one pure rule, so that a higher version always gives a higher number. No person types the number. See M5-3 for the numbers that the current workflows use.
- **RLS-004.** The daemon in each release must have the name `anima-daemon` and must report the version of the release (R-126, R-122, ROL-051). A release that carries `anima-agent` must not be made after 0.2.1.
- **RLS-005.** The release record in [releases.md](../procedures/releases.md) must have one row for each of the four targets, with the version, the state, the channel and the evidence. A target with no release says "None".
- **RLS-006.** Each file that Anima delivers by itself must be in the R2 bucket `anima-releases` under `<target>/<version>/` (BLD-060, ROL-005; the operator's words of Section 1). This includes the Android APK. A file that a store delivers is not in the bucket.
- **RLS-007.** The bucket must keep the 3 newest published versions of each target, and never delete the version that a feed names. R-471 separately approves desktop Builds retention in BLD-086 (task R9). The proposal would also apply retention to Android.
- **RLS-008.** Each release must name, for each target, the lowest version of the operating system on which it starts. `tauri.ios.conf.json` says iOS 17.0. The values for macOS, Linux and Android are not in the documents.
- **RLS-009.** A mobile application of a release must work with the hub of that release and with the hub of the release before it (as ROL-037 for the daemon). A store can give a person a new application before the pool updates the hub, and the other way.
- **RLS-010.** Each signing key has one place, one person who makes it and one copy that is not on a network. Section 5.3 gives the table. No key is in the repository, in a log, in the environment of a build step or in a file that an agent reads (BLD-044, UPD-012, LOG-007).
- **RLS-011.** The builder that makes a mobile application must sign it with a key from the key store of that builder, as the macOS builder does with the Developer ID (BLD-083). The hub does not hold a store key or the Android release key.
- **RLS-012.** The hub must check the size and the SHA-256 of the Android APK and must check that its signature is of the release key of Anima, before it writes the stable name (as BLD-064 to BLD-066). The hub holds only the public certificate of that key.
- **RLS-013.** A release for other persons must not go out before each open check of its target in [need-human-testing.md](../need-human-testing.md) says Passed (PLN-014).
- **RLS-014.** The first release that other persons get on a phone must come after task M5-1. A development build that keeps the token in memory must never leave the operator's devices (MOB-006).

## 5. Who signs, and where the release work runs

### 5.1 The problem

R-117 put the updater key and the R2 token on the VPS hub for the Builds release path.
OD-ROL-15 selected a dedicated release hub for that path in R-158. R-173 assigns updater
signing to a GitHub job for the workflow path. See
[the update plan](../plans/daemon-and-hub-update-plan.md) for the release record and
[the builds plan](../plans/projects-and-builds-plan.md) for the workflow.

### 5.2 The options

| Option | What it is | Risks |
| --- | --- | --- |
| A | The VPS hub stays, as the one hub that signs. This is the recommendation that the row OD-ROL-15 had before this proposal. | The operator keeps a server that he wants to stop (R-130). That hub stays a full hub with a database and a sign-in, only to sign. The builders must stay connected to it while the operator uses a different hub each day. If the desktop application can be a builder for a hub that is not the hub of its sign-in is not verified. |
| B | A small server that only makes releases. It runs one hub with publishing on, no devices and no sessions. It holds the updater key and the R2 token. It is not a server of the pool. | One more server to update and to copy. The key moves one time, by the operator (UPD-012). A change to a server needs the operator's confirmation (VPS-005). The same builder question as option A. The trade-off of R-117 stays: if this server is compromised, it can sign. |
| C | A server of the pool, or a hosted hub, signs. | The key that signs for each installed application and each machine of each person is on a host that runs the containers of other persons. One escape from a container gives the key. The security review of the pool is open (HM-D7 of [hosted-mode.md](hosted-mode.md)). |
| D | The account service of the hosted mode (a private repository) signs. | The key is in the environment of a service that a different company runs. The release path leaves the open repository. R-107 made the release a function of Anima. |
| E | The computer of the operator signs: the hub on that computer (S4) holds the key in the key store of the operating system. | It reverses the reason of R-117: a builder releases without the key. A release needs that one computer. The key travels with a portable computer. If the local hub can publish is not verified. The benefit: no server holds the key, and the computer accepts no connection from the internet. |

The operator's sentence about the provider (Section 1) agrees with option B and with option C. The difference is important: option B is a server of its own at a provider; option C is the server that runs the hubs of customers.

### 5.3 The earlier Builds decision

This was the recommendation of version 1. The operator selected option B on 2026-11-18 (R-158): the row OD-ROL-15 of [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) holds the result, and task U12 there is the move.

- Select option B: a small server that only makes releases, apart from each server of the pool. It can be at the provider of the pool, as the operator's sentence proposes. It must not be a pool host.
- Until that server exists and one release was published from it, keep option A. Do not remove the VPS hub before then.
- Do not select option C. Option E is the second choice if the operator wants no server for this.
- Keep one updater key (OD-ROL-2 is decided). Do not make a new key for the move: a new public key needs a new installation of each application (UPD-012).

### 5.4 The keys of the four targets

The Tauri updater key signs desktop updates and the daemon release record. Apple and
Android use their own signing identities. The owner procedures give the workflow environments.

| Key | Use | Evidence or owner |
| --- | --- | --- |
| Tauri updater key (minisign) | Desktop updater signatures and the signed release record | [The release procedure](../procedures/releases.md) and [the update plan](../plans/daemon-and-hub-update-plan.md). |
| Developer ID Application certificate and notary credentials | Sign and notarize the macOS application | The desktop workflow built and notarized a trial. See Section 2. |
| R2 token for `anima-releases` | Publish files and feeds | The desktop bucket read succeeded at `abfffd8cf`. The publication job was skipped in the same run. |
| Apple distribution identity, profile and App Store Connect key | Sign the IPA, then upload it to TestFlight | The branch workflow used the `release` environment for the internal build in Section 2. See M5-8. |
| Android release key and certificate | Sign and verify the release APK | The [Android build procedure](../procedures/setup/android-apk.md) documents the operator-held key and workflow setup. The live signing job still needs proof. |
| Google Play upload key and signing | Store delivery if Google Play is selected | R-181 puts Google Play aside. See M5-7. |

## 6. The order of the work

Each row is one task that one session can take. A task that has an owner is in the task table of that owner, and this table only points to it. The state of such a task is in its owner (PLN-016). The tasks RF1 to RF4 have no other owner; their state is here. No task of this proposal can start before a ruling names it (PLN-007), except a task that is already approved in its plan. R-158 names U2, U12, M5-3 to M5-6 and R10. No ruling names RF1 to RF4.

| Order | Task | Owner | Content, in short | Needs | Check | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | R9 | [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) | Keep the three newest desktop Builds versions and protect the live feeds (BLD-086) | — | See the owner | See the owner |
| 2 | R7 | The same plan | The Linux release, and the update check on macOS and Linux | The operator | See the owner | See the owner |
| 3 | RF1 | This proposal | The release record gets its four rows (RLS-005). Add "iOS" and "Android" with "None" and the channel of OD-M8. Change the title of [releases.md](../procedures/releases.md) from desktop releases to releases. | A ruling that approves RLS-005 | `bun run quality:documents` passes. Each target has one row. | Not started |
| 4 | U2 | [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) | The release record as a signed list; the daemon files with their version (RLS-004) | R7 | See the owner | See the owner |
| 5 | U12 | The same plan | The place that signs moves to the release server (OD-ROL-15, R-158) | The operator: the server and the key | See the owner | See the owner |
| 6 | M5-1 | [mobile-plan.md](../plans/mobile-plan.md) | The key store on iOS and on Android | — | See the owner | See the owner |
| 7 | M3-4 | The same plan | The sign-in with the Anima.ing account on a phone | HT-022 | See the owner | See the owner |
| 8 | M5-3 | The same plan | The rule for the build number and the version code (RLS-003) | — | See the owner | See the owner |
| 9 | M5-4 | The same plan | The script that makes the signed iOS archive for TestFlight | M5-1, M5-3; the operator's certificate | See the owner | See the owner |
| 10 | M5-5 | The same plan | The script that makes the signed Android APK | M5-1, M5-3; the operator's key | See the owner | See the owner |
| 11 | M5-2 | The same plan | Signatures and the first builds for the operator | M5-4, M5-5 | See the owner | See the owner |
| 12 | R10 | [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) | The hub publishes the Android APK to R2 and writes the feed after the checks of RLS-012 | M5-5 for the check of a real APK | See the owner | See the owner |
| 13 | M5-6 | [mobile-plan.md](../plans/mobile-plan.md) | The update notice of the Android application | R10 | See the owner | See the owner |
| 14 | RF2 | This proposal | The check of RLS-009: a test runs the phone client of this release against the hub API of the release before it, from the recorded contract K1. | A ruling for RLS-009; one release that has the mobile shell | The test fails when a query of the phone client is not in the older schema. | Not started |
| 15 | RF3 | This proposal | The entries in [need-human-testing.md](../need-human-testing.md) for the first installation by a person who is not the operator, one for each target: the steps from the download to an open device. | A ruling for RLS-013; for each target, its first release | The operator sets each entry. | Not started |
| 16 | RF4 | This proposal | The first release with one version on the four targets (RLS-001). A human task. | Each row above; the operator | The release record shows one version on four rows. | Not started |

Three groups can run at the same time: the desktop group (rows 1 to 5), the mobile function group (rows 6 and 7), and the mobile release group (rows 8 to 13). Rows 14 to 16 come last.

The tasks of group A of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) later replace the desktop builder with a build that is work of a project (A2, A4). The scripts of M5-4 and M5-5 must thus be programs that a recipe can call, with no part in the desktop shell. Then group A can take them with no second version.

## 7. Open decisions

Decision OD-ROL-15 (who signs) is in [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md); Section 5 gives its options. The operator decided it and each row below on 2026-11-18 (R-158). The orchestrating session put each question to him with its options; the words in each row are the text of the button that he selected.

| Number | Question | Result |
| --- | --- | --- |
| OD-REL-1 | Do you approve the direction: one release has one version and one commit on macOS, Linux, iOS and Android, and a target that did not build keeps its older version (RLS-001, RLS-002)? | Decided (R-158, operator, 2026-11-18: "A: one version"): yes. RLS-001 and RLS-002 are approved. The recommendation was: yes. One number makes each report of a person clear, and a store review cannot delay the desktop release. |
| OD-REL-2 | Where does the first signed build of each phone application run: by a script on the Mac of the operator, or as a new target of the Builds flow? | Decided (R-158, operator, 2026-11-18: "A: script on my Mac"): by a script on the Mac of the operator, kept in the repository (M5-4, M5-5). The phones join the Builds flow when a build is work of a project (group A). The recommendation was: by a script on the Mac first (M5-4, M5-5). The Builds flow has a fixed recipe that group A replaces (OD-W16, task A4); a new target there is work that is deleted later. |
| OD-REL-3 | How do other persons get the iOS application first: as testers in TestFlight, or from the App Store? | Decided (R-158, operator, 2026-11-18: "A: TestFlight first"): testers in TestFlight first, the App Store later. Read the rules of Apple for testers outside the team at Apple before the first invitation. The recommendation was: testers in TestFlight first, the App Store later. OD-M8 already selects TestFlight for the operator. Read the rules of Apple for testers outside the team, and for the review, at Apple before this decision. |
| OD-REL-4 | Is the Android APK a target of the release that the hub checks and writes to the bucket (RLS-006, RLS-012, task R10), or does the operator put the file there by hand? | Decided (R-158, operator, 2026-11-18: "A: hub-checked APK"): a target of the release that the hub checks and writes to the bucket (task R10). RLS-006 and RLS-012 are approved. The recommendation was: a target of the release. The hub gives no person a write to a stable name (BLD-061), and the same checks then protect each target. |
| OD-REL-5 | How does an installed Android application learn of a new version, before a store? | Decided (R-158, operator, 2026-11-18: "A: hub-checked APK"): the application reads the feed of its target and shows a notice with a link. It installs nothing by itself (task M5-6). The recommendation was: the application reads the feed of its target and shows a notice with a link to the APK. It installs nothing by itself; Android checks that the same key signed the new file. This changes no rule of MOB-007: the updater plugin stays out. |
| OD-REL-6 | Under which name do the phone applications go to a store: the Apple team that exists (R-116; `tauri.conf.json` names a person), or an account of a company? | Decided (R-158, operator, 2026-11-18: "A: TestFlight first"): the Apple team that exists, for TestFlight. The account of the company is decided before a store listing; that later decision has no number yet. The recommendation was: use the team that exists for TestFlight now. Decide the name before the first store listing, and read the rules of each store for a change of the account at the source. This decision does not block a TestFlight build. |
| OD-REL-7 | Does the first release for other persons on a phone wait for the link in the application (stage M3, HT-025) and for the sign-in on a phone (task M3-4)? | Decided (R-158, operator, 2026-11-18: "A: wait"): yes, it waits for stage M3 with HT-025 and for task M3-4. The installations of the operator from TestFlight do not wait. The recommendation was: yes. Without them, a person must be on the VPN of a hub and must type its address (MOB-038), which is not the one click principle (OD-M3). |

The order by what they blocked, before R-158: OD-ROL-15; then OD-REL-1 (each requirement of Section 4); then OD-REL-2 (M5-4, M5-5); then OD-REL-4 (R10); then OD-REL-5 (M5-6); then OD-REL-3 and OD-REL-7 (the first build for other persons); then OD-REL-6 (a store listing only).

## 8. Not in this proposal

| Item | Reason |
| --- | --- |
| A Windows release, a Linux release for ARM | No machine of the operator has them (OD-ROL-8, ETH-009). |
| A package for a Linux distribution, a Homebrew cask, an apt repository | INS-008. The command line alone has R8a to R8d of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) (R-151). |
| The text, the pictures, the privacy answers and the price of a store listing | They are work of the business, in a private repository. A store listing waits for OD-REL-6. |
| The legal entity, the tax and the payment of a developer account | The same. No price is in this document. |
| The rollout and the rollback of the daemon; the update of a hosted hub by the pool | [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md); the pool service in a private repository. |
| The install links of the website for a phone | The design specification Section 3.12 owns the website (SITE). A link for a phone is a change there, after the first phone release. |
| A change to a server, an account, a key or a store | Only the operator does these (UPD-012, VPS-005). This proposal changes none. |
| Push notifications, a tablet layout, the phone as a daemon | [mobile-plan.md](../plans/mobile-plan.md) Section 6. |
| A release that starts by itself from a push | OD-12 of the design specification. R-198 later approved releases from a push to `main`. See Section 9. |

## 9. What "automatic" means for each target

The operator asked on 2026-11-18 for releases that are automatic and run through Anima. [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md), "The automatic release of Anima", owns the path, the comparison of the build models, the tasks and the open decisions (OD-W26 and OD-W29 to OD-W32; R-170 and R-171 decided OD-W27 and OD-W28: the runner path). This section only says what the word can mean for each target of this proposal. It approves nothing.

| Target | What can run with no act of the operator | What stays his act |
| --- | --- | --- |
| macOS | The workflow builds, signs and notarizes the bundle. It can sign the updater and publish the feeds when the gates pass. | The operator controls release setup. Each user selects “Restart to update”. |
| Linux | The workflow builds and signs the AppImage updater. It can publish the feed when the gates pass. | The AppImage launch and installed update check in HT-036. |
| Android | The separate workflow builds and can sign the APK, then publish it to GitHub Releases. R10 and M5-6 cover the R2 feed and the app's notice. | The operator supplies the release key. The user installs the APK. |
| iOS | The branch workflow builds, signs, uploads and assigns a TestFlight build. This path follows R-203 and M5-8. | The operator controls distribution and the public beta prerequisites. Apple review governs external tester availability. |
| `anima` alone (Homebrew, Cargo) | The standalone file and its SHA-256 in the release (R8b), after OD-24 | The first publish (R8d). The push of the tap and `cargo publish`. `brew upgrade` on each computer |

# What people run at home

| Item | Value |
| --- | --- |
| Date | 2026-12-11 |
| Scope | Research for [Extensions](../../plans/extensions-plan.md#419-apps-and-bundles), row 4.8. This record adds no requirements or approvals. |
| Method | Six public first-person descriptions, selected for concrete workflows. This sample measures no market share. No services were installed. |
| Baseline | Anima catalogue at `2925c3d32`. Recipe presence alone proves neither installation nor integration. |

The [research council](#research-council) ranks twelve additional ideas. It uses a wider set of first-person reports and a community survey.
The six setups and the original shortlist below remain a separate sample.

## Six published setups

| Operator | What runs together | Implication for Anima |
| --- | --- | --- |
| [David Rusho](https://davidrusho.com/stack/) | Seerr passes requests to Sonarr and Radarr. Prowlarr shares indexers. The lab also has Jellyfin, Plex, Audiobookshelf and Kavita. | A person can already have a player. Ask about existing roles before proposing a bundle. |
| [Aakash Tripathi](https://aakash-tripathi.github.io/blog/homelab/self-hosted/) | Immich, Jellyfin, Paperless-ngx with Tika and Gotenberg, KitchenOwl and a Frigate camera stack. Bulk files and app state use different disks. | Group apps by purpose. Check paths, storage type and location per role. Treat cameras as a separate permission. |
| [Benjamin Looi](https://www.benjaminlooi.dev/blog/how-i-back-up-nextcloud-and-immich-in-my-homelab) | Nextcloud and Immich have separate backup procedures. Borg and rclone provide local and offsite copies. The photo backup includes a database dump. | A generic folder copy can miss state. Each package could describe restore order and consistency checks for Hosting. |
| [Immablog](https://blog.imma.page/tech/2026/01/02/homelab.html) | A NAS setup combines Immich, Home Assistant, Audiobookshelf and Gitea. | Photos, Home and Library can share a device without sharing access or an update cycle. |
| [Subodh Dahal](https://subodhdahal.com/blog/reading-and-discovery-feed-curation/) | FreshRSS gathers feeds and newsletters. A Karakeep button saves selected posts. | A small action that links two services can be a complete extension. |
| [Duncan Smith](https://duncansmith.tech/homelab/) | The inventory includes Paperless-ngx, FreshRSS, Immich, Audiobookshelf and Karakeep. | Offer connections to existing tools before asking an operator to migrate data. |

## Candidates for review

Rank reflects the fit with existing Anima workflows and the effort to test a useful first action.
These are suggestions. Compatibility, licensing for distribution, resource use, upgrades and restores still need review.

| Order | Candidate | Smallest useful test | Why this shape |
| --- | --- | --- | --- |
| 1 | Photos with Immich | Pick an album. Open a day in History and its photos in Immich. Hide locations unless separately allowed. | Five of these six setups name Immich. Test an existing library first. Verify database and original file recovery before offering managed storage. |
| 2 | Reading with FreshRSS and Karakeep | Save one article to a collection. Link it to a Writing notebook. Repeat without a duplicate. | The [FreshRSS entry](../../../crates/catalogue/entries/freshrss/entry.json) gives Hosting a starting point. A small private app can demonstrate commands, pages and optional summaries through Models. |
| 3 | Document inbox with Paperless-ngx | Connect an existing inbox. Review a receipt and suggest a link to a Money entry. Add Tika and Gotenberg only for formats that need them. | Keep identity documents in the existing Class A workflow. A separate archive cannot receive those files for extraction (VIS-002). |
| 4 | Books and audio with Audiobookshelf and optional Kavita | Resume a title from Library and reconcile progress from two devices. | Three setups name Audiobookshelf. Reuse XP-13 for the catalogue. No dependency on the Arr stack. |
| 5 | Household planning with KitchenOwl or Mealie | Open a meal plan and prepare a shopping list. Check household membership before a shared edit. | KitchenOwl appears in Tripathi's setup and Mealie in Rusho's. Start with one provider. Keep Anima's single-operator boundary. |
| Later | Home cameras with Frigate | Start with device health on the home network. Test feed access separately from entity state. | Hardware, retention, privacy and network access need their own review before inclusion in Home. |

**Keep in Hosting.** Backup scheduling, offsite copies, recovery and application health apply across the list. H122 is deferred.
A photo extension could link to the last successful restore test when one exists. An installed backup tool alone gives no such evidence.

## What already exists in Anima

At the baseline, the [catalogue](../../../crates/catalogue/entries) contains separate entries for Nextcloud, Jellyfin, Sonarr, Radarr and qBittorrent.
Their metadata says `not-reviewed` and `not-tested`. The catalogue has no Home Assistant, Prowlarr, Seerr, Bazarr, Lidarr or SABnzbd entry.
[Sonarr](../../../crates/catalogue/entries/sonarr/compose.yaml) and [Radarr](../../../crates/catalogue/entries/radarr/compose.yaml) declare their own library volumes.
[Jellyfin](../../../crates/catalogue/entries/jellyfin/compose.yaml) uses other volume names.
[Compose isolates projects](https://docs.docker.com/compose/how-tos/project-name/). Matching container paths alone do not establish shared storage.
A meaningful acceptance test follows one file from transfer to import to playback.

## Design references

| Reference | Useful pattern | Limit to test |
| --- | --- | --- |
| [Nextcloud WebDAV](https://docs.nextcloud.com/server/latest/developer_manual/client_apis/WebDAV/basic.html) and [Home Assistant WebSocket API](https://contributors.home-assistant.io/core/internals/websocket-api/) | An existing service can supply files or state changes. | Check account permissions. The [Home Assistant installation guide](https://www.home-assistant.io/installation/linux/) also illustrates device access for USB radios. |
| [Dex interactions](https://getdex.com/docs/integrationsandfeatures/syncfeatures/sync-imessage) and [Beeper chat search](https://developers.beeper.com/desktop-api-reference/resources/chats/methods/search/) | Combine a person timeline with search across accounts and networks. | Identity, thread and sending account are distinct. Incomplete history can mislead a reminder. |
| [OpenClaw channels](https://docs.openclaw.ai/channels/) | Separate setup per network and device. | A working bot connection does not prove personal history or permission to reply. |
| [Raycast development](https://developers.raycast.com/basics/create-your-first-extension) | Templates and a local preview shorten the path to the first command. | Test the same grant checks in preview and installation. |
| [Nextcloud external apps](https://docs.nextcloud.com/server/stable/developer_manual/exapp_development/faq/GpuSupport.html) and [Open WebUI providers](https://docs.openwebui.com/getting-started/quick-start/connect-a-provider/) | A service can need a GPU or access a separately configured model. | Distinguish direct hardware access from permission to call a model. |
| [SkyPilot CLI](https://docs.skypilot.co/en/v0.10.2/reference/cli.html) | Preview a launch and report estimated usage costs. | Separate one-time setup from ongoing charges. An idle rented node can outlive its extension. |

## Research council

**11 December 2026.** The question was which new jobs people already do with self-hosted software that Anima could make easier.
Three reviewers examined household setups, work and creative tools, and package maintenance.
The [delivery table](../../plans/extensions-plan.md#56-module-delivery) now tracks all twelve workflows under R-NEW-extensionmodules.
The final ranking combines their reports with a review of social events, music, offline libraries, survey data and Anima's current code.
It recommends experiments only. We read published accounts and did not run the services.

**How to read the order.** Prefer a repeated need, a clear benefit from combining Anima features and a useful first test with little new infrastructure.
A high position reflects product fit. It does not predict the number of users.
The first three choices each have multiple independent examples. The first two can start privately with existing data.
Gatherings has a strong fit with People, but the evidence comes from weddings. Test whether the same work recurs for smaller events.

### Twelve new ideas

| Rank | Idea and form | What people already do | First useful test in Anima |
| --- | --- | --- | --- |
| 1 | **Trips** · Native view in History and Map | [A Prague trip diary](https://www.androidauthority.com/self-hosted-travel-app-3572353/) uses AdventureLog. [Harriet Harrison](https://hharrison.uk/blog/unraid-compose-adventurelog) runs it on Unraid. [Emphyrio](https://emphyrio.io/whats-in-my-homelab-a-complete-hardware-services-tour/) syncs location history to Dawarich at home. | Select a weekend, confirm stops and attach a note. Open selected photos in Immich. Keep planned stops and observed visits distinct. |
| 2 | **Belongings** · Homebox connection | [Jean-Charles Noirot Ferrand](https://jcnf.me/posts/my_homelab_setup.html) tracks appliances and PC parts. [Victor Da Luz](https://vdaluz.com/blog/deploying-homebox-home-inventory-in-the-homelab) describes a gap between printing labels and looking up an item by scan. | Find a spare drive by room and shelf. Link it to the machine that uses it and schedule a warranty reminder. Verify lookup on the installed version before offering scanning. |
| 3 | **Gatherings** · Private app using People and Messages | [Aaron Jordan](https://aaronjordan.me/) built a guest site with RSVPs. [Aquiles Carattino](https://notes.aquiles.me/my_wedding_website) managed multilingual invitations, plus-ones and guest responses. | Choose a few people for dinner, draft individual invitations and record replies. Show who still needs a follow-up. Keep the guest list private. |
| 4 | **Meeting follow-ups** · Native action with optional transcription | [David Curlewis](https://curlewis.co.nz/posts/i-built-a-thing-to-transcribe-my-meetings/) combines a recording, local Whisper and timestamps to extract actions. | Start with a permitted transcript. Review one suggested action at its timestamp and save it to Reminders. Offer a separate handoff to Code for a technical task. |
| 5 | **Repository mirrors** · Projects connection | [Jan-Piet Mens](https://jpmens.net/2019/04/15/i-mirror-my-github-repositories-to-gitea/) mirrors repositories into Gitea or Forgejo. [Igor Kulman](https://blog.kulman.sk/self-hosted-gitea-backup/) keeps copies in Gitea. | Compare default branch commits, show the last successful pull and open a disposable checkout in Code with the upstream offline. Flag missing large files. A mirror can propagate a deletion. |
| 6 | **Listening history** · Library and History connection | [Zblesk](https://blog.zblesk.net/adding-stats-to-my-music-stack/) combines Navidrome and Maloja through a listening event collector. [CHHS](https://chhs1.github.io/blog/2026/01/22/self-hosted-discovery-playlists.html) uses ListenBrainz for discovery playlists. | Open a day in History and replay a track in its original player. Deduplicate the same play across feeds. Keep sending listening data to external services optional. |
| 7 | **Publish from Writing** · Private app template | [Josh Noll](https://joshrnoll.com/automating-my-notes-with-gitea-actions/) selects Obsidian notes for publication with Hugo and Gitea Actions. | Export one saved revision as Markdown and open a private Hosting preview. Prove a linked private note and its attachments stay out. Ask separately before publication. |
| 8 | **Offline reference library** · Kiwix package | [An operator at It's FOSS](https://itsfoss.com/self-host-web-archives-kiwix/) put wiki archives on a Raspberry Pi. [Digitaal Noodpakket](https://github.com/a-almaleeh/digitaal-noodpakket) combines offline references and maps. | Choose an archive that fits on a device. Open it from a second device on the same LAN with the internet disconnected. Show the edition and the space needed to update it. |
| 9 | **Garage** · LubeLogger connection | [Kittsteiner](https://kittsteiner.blog/self-hosting/) records vehicle work. [Scott Wheeler](https://scott-wheeler.com/blog/building-and-organizing-my-homelab/) runs LubeLogger in an LXC container. | Show a repair, receipt and next service reminder. Leave mileage-based estimates unknown until a current reading arrives. Check for duplicate reminders. |
| 10 | **Game Worlds** · Hosting bundle | [RealFin](https://realfin.dev/blog/valheim-dedicated-server-docker/) updates a Valheim world only when idle. [Will Ho](https://ikarus.sg/valheim-server-rock-pi-x/) backs up during play and reports status to friends. | Start with a reachable server. Verify a player can join, defer an update during play and restore a saved world to a separate instance. |
| 11 | **Kitchen display** · Private app template | [Billington Works](https://billingtonworks.com/work/family-hub) combines a calendar, chores and Home Assistant on a wall display. | Preview a selected calendar and chores with sample records. Test a revocable read-only display session that cannot open private messages or the full operator account. |
| 12 | **Page changes** · Projects action | [A small VPS setup](https://www.htgsd.com/information-technology/cloud/self-hosting-changedetection-io-on-a-tiny-vps-digitalocean-512mb/) runs changedetection.io with push alerts. | Link a watched release notice to a project. Show one relevant change, ignore a cosmetic edit and suppress repeat alerts. Keep uptime and image updates in their existing tools. |

### Three experiments to run first

1. **Trips tests a native app.** Use a day that crosses midnight, a location gap and a photo with no location.
   Anima already [ingests Dawarich points](../../../crates/hub/src/engine/locations/dawarich.rs). The proposed view still needs History and Map.
   [Dawarich already displays Immich photos](https://dawarich.app/integrations/). The additional value is a reviewed trip linked to notes, people and events.
   Start without a new server. A missing fix stays unknown under MAP-002. Revoke photo access and check that only the photo links disappear.
2. **Belongings tests an independent service.** Connect one existing Homebox instance with read access and select one inventory record.
   Keep purchase details in Homebox. Store the link to Devices separately from Anima's hardware inventory.
   Change a location at the source. Check that the link survives the move and disconnect leaves the original record intact.
3. **Gatherings tests a custom app.** Prototype a private event using the [proposed author tools](../../plans/extensions-plan.md#35-extensions-page).
   Use sample contacts from two networks. Verify each draft names its recipient and sending account. Start with manual RSVP updates.
   No sending, guest-facing route or automatic reading of private conversations is needed to test the idea.
   Compare the follow-up list with the conversation history after an event. A message alone is not an acceptance.

### Checks against wider use

The [2026 selfh.st survey](https://selfh.st/survey/2026-results/) received 6,221 completed responses.
Counts below come from the [published chart data](https://r2.selfh.st/surveys/annual/2026.json), under Software.
Respondents selected themselves. Categories can overlap. Platform use does not establish demand for an Anima integration.

| Survey question | Responses | Implication for the ranking |
| --- | --- | --- |
| File Storage and Syncing | Network protocols 2,745, Nextcloud 1,682, Syncthing 1,614 | Give an existing share a place in the Drive design. [One phone scanner setup](https://lemmy.digitalfall.net/post/4282273) feeds Paperless via Syncthing. Test this as a Document Inbox input. Avoid tying personal files to the shared project folder of AXT-056. |
| Git | Forgejo 1,686, Gitea 1,057 | Check both providers for mirrors. The [Gitea catalogue entry](../../../crates/catalogue/entries/gitea/entry.json) is a starting point for a lab test. |
| Media Streaming | Navidrome 1,593, Audiobookshelf 1,518 | Offer separate music and audiobook inputs in Library. Playback does not require the full Arr bundle. |
| Game Servers | 2,035 of 6,221 respondents host games. Of those, 1,572 selected Minecraft and 350 selected Valheim. | The two Valheim reports explain operations. Compare Minecraft for reach. Network support and saved-world recovery put this behind simpler connections. |

### What could change the order

- **Meetings** moves up if the [Models plan](../../plans/compute-plan.md#7-model-selection-for-a-job) has a permitted speech route on the target device. A capability label alone cannot transcribe a recording.
- **Publishing** can start with WRT-005 and WRT-007. Code can edit a theme in its own workspace. Hosting can serve a preview after a build. Never write into the original vault.
- **Game Worlds** depends on the network path. [Hosting](../../plans/hosted-applications-plan.md) OD-HOST-48 defers UDP through the link. A working web panel gives no evidence a player can join.
- **Kitchen display** moves up if the single-operator model can offer a restricted screen with independent revocation. A shared tablet with full operator access would expose unrelated records.

### What the package review changed

The platform review favours an existing connection before a managed install when recovery or upgrades remain uncertain.
These are suggested tests for [EXT-P3 and EXT-P4](../../plans/extensions-plan.md#55-package-delivery-checks).

| Risk | Evidence and test |
| --- | --- |
| A working component hides a broken bundle | [YunoHost](https://doc.yunohost.org/en/dev/packaging/test/) separates package tests. Record fresh install, upgrade, restore and one complete user action for each supported combination. |
| A new recipe overwrites a working setup | [Coolify](https://coolify.io/docs/services/operations/update-service) distinguishes an existing service from its template. Compare the original recipe, local edits and the target release. Show conflicts before updating. |
| The old image cannot read migrated data | [Nextcloud](https://docs.nextcloud.com/server/latest/admin_manual/maintenance/upgrade.html) documents ordered upgrades. [Immich](https://docs.immich.app/administration/backup-and-restore/) needs both original files and database state. Test recovery separately from image rollback. Hosting tracks these in H19, H61 and H122. |
| The deployment type lacks a feature | [Home Assistant](https://www.home-assistant.io/installation/) distinguishes OS and Container installations. Test each promised workflow against the selected deployment type and hardware before offering it. |

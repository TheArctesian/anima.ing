# What people run at home

| Item | Value |
| --- | --- |
| Date | 2026-12-11 |
| Scope | Research for [Extensions](../../plans/extensions-plan.md#419-apps-and-bundles), row 4.8. This record adds no requirements or approvals. |
| Method | Six public first-person descriptions, selected for concrete workflows. This sample measures no market share. No services were installed. |
| Baseline | Anima catalogue at `2925c3d32`. Recipe presence alone proves neither installation nor integration. |

## Six published setups

| Operator | What runs together | Implication for Anima |
| --- | --- | --- |
| [David Rusho](https://davidrusho.com/stack/) | Seerr passes requests to Sonarr and Radarr. Prowlarr shares indexers. The lab also has Jellyfin, Plex, Audiobookshelf and Kavita. | A person can already have a player. Ask about existing roles before proposing a bundle. |
| [Aakash Tripathi](https://aakash-tripathi.github.io/blog/homelab/self-hosted/) | Immich, Jellyfin, Paperless-ngx with Tika and Gotenberg, KitchenOwl and a Frigate camera stack. Bulk files and app state use different disks. | Group apps by purpose. Check paths, storage type and location per role. Treat cameras as a separate permission. |
| [Benjamin Looi](https://www.benjaminlooi.dev/blog/how-i-back-up-nextcloud-and-immich-in-my-homelab) | Nextcloud and Immich have separate backup procedures. Borg and rclone provide local and offsite copies. The photo backup includes a database dump. | A generic folder copy can miss state. Each package could describe restore order and consistency checks for Hosting. |
| [Immablog](https://blog.imma.page/tech/2026/01/02/homelab.html) | A NAS setup combines Immich, Home Assistant, Audiobookshelf and Gitea. | Photos, Home and Library can share a device without sharing access or an update cycle. |
| [Subodh Dahal](https://subodhdahal.com/blog/reading-and-discovery-feed-curation/) | FreshRSS gathers feeds and newsletters. A Karakeep button saves selected posts. | A small action that links two services can be a complete extension. |
| [Duncan Smith](https://duncansmith.tech/homelab/) | The inventory includes Actual Budget, Paperless-ngx, FreshRSS, Immich, Audiobookshelf and Karakeep. | Offer connections to existing tools before asking an operator to migrate data. |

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
| 6 | Money connection with Actual Budget | Read a budget period. Compare it with an imported statement without counting transactions twice. | An optional path for existing users. The first Money release can work with files alone. |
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

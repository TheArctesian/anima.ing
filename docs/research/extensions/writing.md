# Record: research pass for Writing (XP-03), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-03 Writing: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.3; work item [XP-03](../../work-items/extensions/XP-03.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.3 and Section 7 (OD-E8) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes.
This record is the research pass for Writing. It examines the Obsidian vault format, Obsidian Sync and its official
command line clients, five community sync paths, the Obsidian developer policies and six competitors. Section 3.9
lists the facts and the questions that a two-way sync between the Writing drafts and a vault would meet. The record
gives facts for OD-E8 and does not decide it.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.

## 2. What was read

The Obsidian help pages (No. 3 to No. 16) were read as Markdown source in the public repository
`obsidianmd/obsidian-help` through the GitHub API. The address in the table is the permalink of each page on the help
site. Two pages (No. 3 and No. 12) were also read on the help site, and they agree with the source. The developer
documentation (No. 20) was read in the same way from `obsidianmd/obsidian-developer-docs`, except the developer
policies, which were read on the site.

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan Sections 2.2, 2.4 (RLK), 4.3, 5 and 7 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | COL-001 to COL-008, WRT-001 to WRT-007, RLK-005, RLK-006, OD-E8, OD-E17, the collector tasks T3 and T4 |
| 2 | Work item XP-03 | [XP-03](../../work-items/extensions/XP-03.md) | 2026-12-05 | The "Done when" text and the owned path `collector/obsidian/` |
| 3 | Obsidian Help, "How Obsidian stores data" | https://obsidian.md/help/data-storage | 2026-12-05 | A vault is a folder of Markdown files; Obsidian refreshes for external changes; `.obsidian`; metadata cache |
| 4 | Obsidian Help, "Configuration folder" and "Settings" | https://obsidian.md/help/configuration-folder, https://obsidian.md/help/settings | 2026-12-05 | The name of the configuration folder; the new link format; the options for deleted files (`.trash`) |
| 5 | Obsidian Help, "Internal links" and "Obsidian Flavored Markdown" | https://obsidian.md/help/links, https://obsidian.md/help/obsidian-flavored-markdown | 2026-12-05 | Wikilinks and Markdown links, characters that break a link, link update on rename, Markdown flavours |
| 6 | Obsidian Help, "Properties" | https://obsidian.md/help/properties | 2026-12-05 | YAML front matter, the property types, limits |
| 7 | Obsidian Help, "Attachments" and "Accepted file formats" | https://obsidian.md/help/attachments, https://obsidian.md/help/file-formats | 2026-12-05 | The location of attachments; the file types |
| 8 | Obsidian Help, "Canvas"; JSON Canvas Spec 1.0; repository `obsidianmd/jsoncanvas` | https://obsidian.md/help/plugins/canvas, https://jsoncanvas.org/spec/1.0/, https://github.com/obsidianmd/jsoncanvas | 2026-12-05 | The `.canvas` file, the nodes and edges, the licence |
| 9 | Obsidian Help, "Obsidian URI" | https://obsidian.md/help/uri | 2026-12-05 | The `obsidian://` actions and parameters |
| 10 | Obsidian Help, "Symbolic links and junctions", "Manage notes", "File recovery" | https://obsidian.md/help/symlinks, https://obsidian.md/help/manage-notes, https://obsidian.md/help/plugins/file-recovery | 2026-12-05 | External moves seen as delete and create; snapshots on each device |
| 11 | Obsidian Help, "Obsidian CLI" | https://obsidian.md/help/cli | 2026-12-05 | The command line that controls the running app; file, property, history and sync commands |
| 12 | Obsidian Help, "Obsidian Headless" and "Headless Sync" | https://obsidian.md/help/headless, https://obsidian.md/help/sync/headless | 2026-12-05 | The official headless Sync client, its commands, modes and conflict strategy |
| 13 | Repository `obsidianmd/obsidian-headless` (`package.json`, `CHANGELOG.md`, `README.md`) | https://github.com/obsidianmd/obsidian-headless | 2026-12-05 | Version 0.0.14, the licence field, the changes |
| 14 | Obsidian Help, Sync pages: introduction, security, troubleshoot, FAQ, switch, settings, plans | https://obsidian.md/help/sync, https://obsidian.md/help/sync/security, https://obsidian.md/help/sync/troubleshoot, https://obsidian.md/help/sync/faq, https://obsidian.md/help/sync/switch, https://obsidian.md/help/sync/settings, https://obsidian.md/help/sync/plans | 2026-12-05 | Encryption, conflict behaviour, hidden files, third-party sync, limits |
| 15 | Obsidian Help, "Sync your notes across devices" | https://obsidian.md/help/sync-notes | 2026-12-05 | iCloud, Syncthing and Git as sync methods, and their cautions |
| 16 | Obsidian release notes v0.8.1 and v1.1.10 (in `obsidianmd/obsidian-help`) | https://github.com/obsidianmd/obsidian-help | 2026-12-05 | Two fixes for Windows line endings (CRLF) |
| 17 | Obsidian changelog: index, 1.12.4 desktop, Sync 2026-02-27 | https://obsidian.md/changelog/, https://obsidian.md/changelog/2026-02-27-desktop-v1.12.4/, https://obsidian.md/changelog/2026-02-27-sync | 2026-12-05 | The release of the CLI and of headless Sync; CLI changes to 1.16.0 |
| 18 | Obsidian pricing and Terms of Service | https://obsidian.md/pricing, https://obsidian.md/terms | 2026-12-05 | The app is free; Sync is a paid add-on; clauses of the terms |
| 19 | Obsidian Help, "Plugin security" | https://obsidian.md/help/plugin-security | 2026-12-05 | Restricted mode; plugins have the access of the app |
| 20 | Obsidian developer docs: "Developer policies", "Submission requirements for plugins", "Plugin guidelines", "Vault" | https://docs.obsidian.md/community-directory/developer-policies, https://github.com/obsidianmd/obsidian-developer-docs | 2026-12-05 | Rules for listed plugins; rules for file writes inside Obsidian |
| 21 | Licence files of `obsidianmd/obsidian-developer-docs`, `obsidianmd/obsidian-api`, `obsidianmd/obsidian-help` | https://github.com/obsidianmd/obsidian-developer-docs, https://github.com/obsidianmd/obsidian-api | 2026-12-05 | Licence lines |
| 22 | Self-hosted LiveSync: README, `docs/settings.md`, `docs/specs_conflict_resolution.md`, `manifest.json`, latest release | https://github.com/vrtmrz/obsidian-livesync | 2026-12-05 | Back ends, conflict rules, the warning on other sync tools |
| 23 | LiveSync Bridge and FileSystem-LiveSync READMEs | https://github.com/vrtmrz/livesync-bridge, https://github.com/vrtmrz/filesystem-livesync | 2026-12-05 | A replicator between a LiveSync remote and a plain folder |
| 24 | Remotely Save: README, LICENSE, `docs/sync_algorithm/v3/intro.md`, `pro/README.md`, latest release | https://github.com/remotely-save/remotely-save | 2026-12-05 | Back ends, conflict options, licence, activity |
| 25 | obsidian-git: README, `manifest.json`, latest release | https://github.com/Vinzent03/obsidian-git | 2026-12-05 | Git sync and conflict resolution in the editor |
| 26 | Local REST API: README, `manifest.json`, latest release | https://github.com/coddingtonbear/obsidian-local-rest-api | 2026-12-05 | Conditional writes, events, the configuration folder rule |
| 27 | Syncthing: FAQ, "Understanding Synchronization", licence | https://docs.syncthing.net/users/faq.html, https://docs.syncthing.net/users/syncing.html, https://github.com/syncthing/syncthing | 2026-12-05 | No account; conflict copies; temporary files; the watcher |
| 28 | Apple Mac User Guide, "If document versions conflict in iCloud Drive on Mac" | https://support.apple.com/guide/mac-help/mh40780 | 2026-12-05 | The conflict dialog of iCloud Drive |
| 29 | Logseq: README, LICENSE.md; `logseq/docs` `db-version.md` | https://github.com/logseq/logseq, https://github.com/logseq/docs/blob/master/db-version.md | 2026-12-05 | File graphs and DB graphs, Logseq Sync |
| 30 | SilverBullet: README, LICENSE.md, docs "Sync", "Space", "Desktop Sync", "Licensing" | https://github.com/silverbulletmd/silverbullet | 2026-12-05 | A space is a folder of Markdown files; server sync and merge |
| 31 | Joplin: README, LICENSE, `readme/apps/sync/index.md`, specs `sync.md`, `conflict_auto_merge.md`, `interop_with_frontmatter.md` | https://github.com/laurent22/joplin | 2026-12-05 | Sync targets, three-way merge with a stored base, Markdown export |
| 32 | Notesnook: README, LICENSE; `notesnook-sync-server` README, LICENSE | https://github.com/streetwriters/notesnook, https://github.com/streetwriters/notesnook-sync-server | 2026-12-05 | Encryption on the device; self-hosted sync server in alpha |
| 33 | Trilium (TriliumNext): README, LICENSE, docs "Database" and "Synchronization" | https://github.com/TriliumNext/Trilium | 2026-12-05 | SQLite database, sync server, REST API |
| 34 | Anytype: `anytype-ts` README and LICENSE.md, `anytype-heart` LICENSE.md, `any-sync` README and LICENSE, `any-sync-dockercompose` README and LICENSE | https://github.com/anyproto/anytype-ts, https://github.com/anyproto/any-sync, https://github.com/anyproto/any-sync-dockercompose | 2026-12-05 | Local-first object store, encrypted sync, self-hosting |

## 3. Facts

### 3.1 The vault format (No. 3 to No. 9)

Files and folders:

- A vault is a folder on the local file system, with its subfolders. Each note is a Markdown plain-text file (No. 3).
- Obsidian supports CommonMark, GitHub Flavored Markdown and LaTeX. It adds `[[Link]]`, `![[Link]]` (embed), `^id` (block) and `%%comment%%` (No. 5).
- The accepted file types are `.md`, `.base` (Bases), `.canvas` (JSON Canvas), images, audio, video and PDF (No. 7).
- Obsidian makes a `.obsidian` configuration folder at the root of the vault. It holds the hotkeys, themes and community plugins of that vault (No. 3).
- The operator can give the configuration folder a different name. The name starts with a period (No. 4).
- `.obsidian/workspace.json` and `.obsidian/workspaces.json` change each time the operator opens a file. The help page suggests to ignore them in Git (No. 3).
- Global settings are outside the vault, for example in `~/Library/Application Support/obsidian` on macOS (No. 3).
- Obsidian keeps a metadata cache in IndexedDB. The cache can get out of step with the files, and the operator can rebuild it (No. 3).
- A setting sends a deleted file to the system trash, to a `.trash` folder in the vault, or deletes it permanently (No. 4).

Links:

- A link has one of two forms: a Wikilink, for example `[[Three laws of motion]]`, or a standard Markdown link (No. 5).
- In a Markdown link, the destination is the URL-encoded path, for example `Three%20laws%20of%20motion.md` (No. 5).
- A folder path in a link starts at the vault root and uses `/` (No. 5).
- Wikilinks are the default. With Wikilinks off, `[[` still opens the suggestions, and Obsidian writes a Markdown link (No. 5).
- The setting "New link format" selects the shortest path, a relative path, or the absolute path in the vault (No. 4).
- A link to a heading adds `#Heading`. A link to a block adds `#^id`. A link to a non-Markdown file includes the extension (No. 5).
- The help page says that a link text with `# | ^ : %% [[ ]]` may not work (No. 5).
- When the operator renames a file in Obsidian, Obsidian updates the internal links to it. A setting can change this to a prompt (No. 5, No. 10).

Properties (front matter):

- Properties are YAML at the top of the file, between two `---` lines (No. 6).
- The types are text, list, number, checkbox, date, date and time, and tags. One type applies to one property name in the whole vault (No. 6).
- The default properties are `tags`, `aliases` and `cssclasses`. Each name occurs once in a note (No. 6).
- An internal link in a text property is in quotes (No. 6).
- The Properties view does not show nested properties. Properties do not render Markdown (No. 6).

Attachments and canvases:

- An attachment is a regular file in the vault (No. 7).
- A setting selects the folder of new attachments. It is the vault root, a named folder, the folder of the note, or a subfolder (No. 7).
- Obsidian saves a canvas as a `.canvas` file in the open JSON Canvas format (No. 8).
- JSON Canvas Spec 1.0 is dated 2024-03-11. A file has `nodes` (types text, file, link and group) and `edges` (No. 8).
- A text node holds Markdown text. A file node holds the path of a file (No. 8).
- Repository `obsidianmd/jsoncanvas`: SPDX `MIT`; licence file title "MIT License" (read 2026-12-05). The spec page states no licence (No. 8).

The Obsidian URI:

- The `obsidian://` scheme opens a vault, a note, the daily note or search. It also makes a note (`new`) or a unique note (No. 9).
- The action `new` can `append` or `prepend` (also under a `heading`), or `overwrite` an existing file. It supports x-callback-url (No. 9).
- Each value is URI-encoded, for example `/` as `%2F` and a space as `%20` (No. 9).

### 3.2 How Obsidian sees changes from other programs (No. 3, No. 10, No. 16, No. 20)

- The help page says that other editors and file managers can change the notes, because they are plain text (No. 3).
- Obsidian refreshes the vault automatically when the files change from the outside (No. 3).
- The developer docs say that the file system notifies Obsidian of an external change. Then the read cache of Obsidian is flushed (No. 20, "Vault").
- A move across drives in the system file manager shows in Obsidian as a delete and a new file. Obsidian then does not update the links to that path (No. 10).
- Obsidian does not watch file symlinks for changes that other programs make (No. 10).
- The symlink page says that symlinks can cause sync conflicts or data loss with any sync tool (No. 10).
- The core plugin File recovery keeps snapshots of notes outside the vault, on each device. By default it keeps one snapshot each 5 minutes at most, for 7 days (No. 10).
- Snapshots of File recovery do not sync between devices (No. 10).
- Release notes v0.8.1 and v1.1.10 fix faults with Windows line endings (CRLF), in search and in `processFrontMatter` (No. 16).
- The help pages read here say nothing about the text encoding of a note.

### 3.3 Ways for a program to write to a vault (No. 9, No. 11, No. 12, No. 20, No. 26)

| Path | What it is | Needs the Obsidian app to run | Protection against a stale write |
| --- | --- | --- | --- |
| Direct write to the files | Any program, for example `anima-daemon` | No | None from Obsidian. Obsidian refreshes after the change (No. 3). |
| Obsidian URI | Official. `new` with `append`, `prepend` or `overwrite` (No. 9) | Yes (Not verified for a closed app) | None stated |
| Obsidian CLI | Official. In the public release 1.12.4 (2026-02-27); a dedicated binary in 1.12.7 (No. 11, No. 17) | Yes. The first command starts Obsidian (No. 11) | None stated. `move` and `rename` update links if the vault setting is on (No. 11) |
| Local REST API plugin | Community plugin, desktop only, HTTPS on `127.0.0.1` with an API key (No. 26) | Yes | `ETag` and `If-Match`; a stale write gets `412`; writes are queued for each file (No. 26) |
| A plugin inside Obsidian | Vault API: `Vault.process`, `FileManager.processFrontMatter` (No. 20) | Yes | `Vault.process` is atomic against other plugins (No. 20) |
| Obsidian Headless | Official, open beta. Writes the folder through Obsidian Sync (No. 12) | No | The merge or conflict file of Obsidian Sync (No. 12) |

More facts on these paths:

- The CLI has `create`, `append`, `prepend`, `move`, `rename`, `delete`, `property:set`, `unresolved`, `history`, `diff` and `sync:*` commands (No. 11).
- The CLI `delete` sends the file to the trash by default. The flag `permanent` skips the trash (No. 11).
- Desktop 1.15.0 (2026-10-22) added URI and CLI commands that append or prepend under a heading (No. 17).
- Desktop 1.16.0 (2026-12-02) changed the report of the CLI `sync:status` command (No. 17).
- The Local REST API follows the vault events `create`, `modify`, `delete` and `rename` as Server-Sent Events. A rename event has `oldPath` (No. 26).
- The Local REST API refuses each path in the configuration folder by default. Its README says that a write there is in effect code execution (No. 26).
- Two vaults that are open at the same time use the same default ports of the Local REST API. Only one of them can start its server (No. 26).

### 3.4 Obsidian Sync (No. 14, No. 18)

- Obsidian Sync is the official sync service. It is a paid add-on and needs an account. The Obsidian app itself is free (No. 18).
- End-to-end encryption is the default. Standard encryption uses a key that Obsidian manages (No. 14).
- The encryption is AES-256 in GCM mode. The key derivation function is scrypt with a salt (No. 14).
- Some metadata is not end-to-end encrypted: the device of each upload or delete, its time, and the map of encrypted paths to content (No. 14).
- In a conflict, Sync merges a Markdown file with the diff-match-patch algorithm (No. 14).
- For other files, canvases included, the last modified version replaces the earlier versions (No. 14).
- For conflicts in settings, Sync merges the JSON files and puts the local keys over the remote keys (No. 14).
- From Obsidian 1.9.7, a setting on each device selects "Automatically merge" (default) or "Create conflict file" (No. 14).
- The help page says that an automatic merge can make duplicate text or bad formatting (No. 14).
- A conflict file has the name `original-note-name (Conflicted copy device-name YYYYMMDDHHMM).md`. It holds the local changes; the original keeps the remote version (No. 14).
- A device makes a note, and in a few minutes Sync downloads a remote note with the same name. Then Sync keeps the remote note, with no merge (No. 14).
- Files and folders that start with `.` do not sync, for example `.git`. The configuration folder is the exception (No. 14).
- The maximum file size is 5 MB or 200 MB, by plan. Version history is 1 month or 12 months, by plan (No. 14).
- The help pages do not recommend a third-party sync service on the same vault as Sync. They say it can cause duplicate or corrupted files (No. 14).
- Files that a cloud drive keeps "on demand" are not on the disk. Sync takes them as deleted and removes them from the remote vault (No. 14).
- The Sync help pages read here document no public API. The official command line path is Obsidian Headless (Section 3.5).

### 3.5 Obsidian Headless and the CLI (No. 11 to No. 13, No. 17, No. 18)

- Obsidian Headless is an official command line client for Obsidian services. It is in open beta and runs without the desktop app (No. 12).
- The Sync changelog of 2026-02-27 says that Sync supports headless operation with the obsidian-headless client (No. 17).
- Obsidian Headless needs Node.js 22 or later, a login to an Obsidian account (`ob login`) and an active Sync subscription (No. 12).
- `ob sync` syncs one time. `ob sync --continuous` watches for changes (No. 12).
- `ob sync-config --mode` is `bidirectional` (default), `pull-only` or `mirror-remote`. The mode `mirror-remote` reverts local changes (No. 12).
- `--conflict-strategy` is `merge` or `conflict`. Other options select excluded folders, attachment types and configuration categories (No. 12).
- The help page says not to use desktop Sync and Headless Sync on the same device (No. 12).
- The help page names these uses, among others: a vault for agentic tools, and a vault on a server that feeds other tools (No. 12).
- Repository `obsidianmd/obsidian-headless`: the GitHub API finds no licence file. `package.json` has `"license": "UNLICENSED"` and the author "Dynalist Inc." (No. 13).
- Version 0.0.14 adds a `--json` option. Version 0.0.13 fixes a fault where a change of the sync filters deleted remote files (No. 13).
- The Obsidian CLI controls the running desktop app. It needs installer 1.12.7 or later and a setting in General (No. 11).
- The Terms of Service (last updated 2025-02-20) have clauses on reverse engineering, on automated extraction of content and on per-user licences (No. 18). This record does not interpret them.

### 3.6 Community sync paths (No. 15, No. 22 to No. 28)

| Path | Licence (read 2026-12-05) | Server or account | Conflicts | As a second writer for a program like Anima |
| --- | --- | --- | --- | --- |
| Self-hosted LiveSync (`vrtmrz/obsidian-livesync`), 1.0.54 of 2026-12-04 | SPDX `MIT`; "MIT License" | CouchDB (own server or hosted, HTTPS), S3-compatible object storage (for example MinIO or Cloudflare R2), or WebRTC peer-to-peer with a signalling relay | A PouchDB revision tree. A three-way merge only with a shared base that is available; else the operator selects. Differing binary files: the newer modification time, in the current code (No. 22) | The plugin writes inside Obsidian. LiveSync Bridge (Deno) replicates in more than one direction between a LiveSync remote and a plain folder (No. 23). The Bridge repository has no licence file that the API finds. |
| Remotely Save (`remotely-save/remotely-save`), 0.5.25 of 2024-10-20; last push 2024-11-10 | SPDX `NOASSERTION`. The LICENSE names "Apache License, version 2.0" for `src`, `tests`, `docs`, `assets` and "PolyForm Strict License 1.0.0" for `pro` | The operator's own storage account: S3-compatible, WebDAV (for example Nextcloud), Dropbox and others. Some back ends are PRO (paid) | Free version: it detects a conflict; the operator keeps the newer or the larger file. PRO: merge of small Markdown files, or a copy (No. 24) | The plugin writes inside Obsidian. A second program would write to the remote store in the format of the plugin (Not verified). |
| obsidian-git (`Vinzent03/obsidian-git`), 2.44.0 of 2026-11-23 | SPDX `MIT`; "MIT License" | A Git remote (any host or a self-hosted server) | Git merge. The editor shows each conflict block: keep ours, theirs, both, or the base with `diff3` (No. 25) | A second program can commit and push to the same remote. The README calls mobile use "highly unstable" (No. 25). |
| Local REST API (`coddingtonbear/obsidian-local-rest-api`), 5.6.0 of 2026-11-27 | SPDX `MIT`; "MIT License" | No server and no account. An API key; HTTPS on `127.0.0.1:27124` | `If-Match` with the `ETag`; `412` on a stale write (No. 26) | Made for scripts and agents. Desktop only; Obsidian runs (No. 26). |
| Syncthing (`syncthing/syncthing`) | SPDX `MPL-2.0`; "Mozilla Public License Version 2.0" | No account and no central server. Devices exchange data directly; volunteer relays help when needed (No. 27) | The file with the older modification time becomes `<filename>.sync-conflict-<date>-<time>-<modifiedBy>.<ext>`. If a delete wins over a change, the changed file becomes a conflict copy (No. 27) | Any program can write the folder. Syncthing writes a temporary file and then moves it over the old file (No. 27). |
| iCloud Drive | Apple service; no repository. Needs an account | An Apple Account | For a document edited offline on two devices, a dialog asks which versions to keep. Versions not kept are deleted from iCloud Drive (No. 28). Not verified for files that Obsidian writes | Any program can write the folder. Obsidian help says to keep the folder downloaded. iCloud Drive on Windows can duplicate or corrupt files (No. 15). |

More facts on these paths:

- The LiveSync README says not to enable it together with another sync solution, iCloud and Obsidian Sync included. It is not compatible with Obsidian Sync (No. 22).
- LiveSync Bridge has options for the identity of a path: legacy or Unicode NFC, and a case rule. All peers of a group use the same option (No. 23).
- LiveSync says that some external edits can stay undetected at a normal start-up. These edits keep the same modification time and size (No. 22).
- Remotely Save warns that its `data.json` holds sensitive data (No. 24).
- Syncthing batches watcher events for 10 seconds and delays deletes by 1 minute. It also does a full scan each hour by default (No. 27).
- A rename in one Syncthing folder does not send the file again. A move between two Syncthing folders usually downloads the file again (No. 27).
- The Obsidian help lists Syncthing, Git and iCloud as sync methods. It says that Git sync is not automatic without a tool (No. 15).
- The Obsidian help says not to sync one vault with more than one service, for example Obsidian Sync and iCloud together (No. 15).

### 3.7 Developer policies and plugin guidelines (No. 19 to No. 21)

- The developer policies apply only to plugins in the official Community directory (No. 20).
- Not allowed: code obfuscated to hide its purpose, dynamic ads, client-side telemetry, and a plugin that installs or updates itself (No. 20).
- These need a clear statement in the README: payment, an account, network use (which services and why), files outside vaults, server-side telemetry (No. 20).
- Server-side telemetry also needs a link to a privacy policy. Closed source code is handled case by case. Each plugin has a LICENSE file (No. 20).
- Node.js and Electron APIs are desktop only. A plugin that uses them sets `isDesktopOnly` (No. 20).
- The guidelines say to use the Editor API for the active note. `Vault.modify` on the active note loses the cursor, the selection and the folds (No. 20).
- The guidelines say to use `Vault.process` for a change in the background. It is atomic against other plugins (No. 20).
- The guidelines say to use `FileManager.processFrontMatter` for front matter. It is atomic and keeps one YAML layout (No. 20).
- The guidelines prefer the Vault API to the Adapter API, because the Vault API does file operations in series (No. 20).
- The Vault API sees only files that show in the app. Hidden folders need the Adapter API (No. 20).
- Obsidian cannot limit a plugin to a set of permissions. A plugin can read files, connect to the internet and install programs (No. 19).
- Restricted mode is on by default. Obsidian scans each version of a listed plugin (No. 19).
- `obsidianmd/obsidian-developer-docs`: SPDX `NOASSERTION`; the LICENSE starts "Copyright (c) 2020–2026 Dynalist Inc. All rights reserved." (No. 21).
- `obsidianmd/obsidian-api`: SPDX `MIT`; LICENSE.md starts "Copyright 2022 Dynalist Inc." `obsidianmd/obsidian-help`: the API finds no licence file (No. 21).

### 3.8 Plan text that a second writer touches (No. 1, No. 2)

- WRT-005 lets the collector index a selected vault as read-only drafts. Anima does not write to the vault in this version.
- WRT-003 sends `expected_revision` with each save. The hub refuses a save from a client with an old revision, and the client shows both versions.
- WRT-004 keeps every revision, and the operator can restore one. WRT-002 saves 2 seconds after the last change.
- WRT-006 links a draft to a project, a place, a device or a timeline entry with `[[`. WRT-007 exports a draft as a Markdown file.
- A `draft` has a title, a Markdown body, tags, a project and a place. Writing is Class C; the operator can set a document to Class B.
- A record reference is `kind:id` (RLK-005). OD-E17 is open on the portable form of a reference and on a link to a deleted target.
- COL-001 puts the collector in `anima-daemon`. COL-002 sends records through the VPN only.
- COL-003 gives each collector source its own ingest token. The token only adds records for one source account and cannot read data.
- COL-004 keeps a read position for each file. COL-005 redacts secrets before the collector sends text.
- COL-006 gives each source one root folder and a folder rule. The collector does not follow a symbolic link out of the permitted folders.
- The collector tasks T3 and T4 are "Not started" (Section 5). XP-03 waits for the end of the device manager build (PH-E-000).

### 3.9 What a two-way sync would meet: facts and questions

This section lists facts and questions. It states no requirement.

Conflicts:

- Fact: WRT-003 refuses a stale save on the hub. A vault file has no revision number; Obsidian writes it with no precondition (No. 3).
- Fact: each sync tool has its own rule. Obsidian Sync merges or makes a conflict file; Syncthing keeps the newer file and renames the older (No. 14, No. 27).
- Fact: LiveSync and Joplin do a three-way merge only with a stored base (No. 22, No. 31). The Local REST API refuses a stale write with `412` (No. 26).
- Question: what is the `expected_revision` of a vault file? Is it a hash of the content that the collector last indexed?
- Question: when the vault and the hub both change, where does the operator see both versions? In Anima, in the vault, or in both?
- Question: does a conflict copy that Obsidian Sync or Syncthing writes become a new draft?

Renames and moves:

- Fact: a rename in Obsidian updates the links to the file. The CLI `move` and `rename` do the same, if the setting is on (No. 5, No. 11).
- Fact: a move outside Obsidian across drives shows as a delete and a new file, with no link update (No. 10).
- Fact: the pages read here show no identifier of a note other than its path. Not verified that none exists.
- Question: what identifies a draft across a rename: the path, a content hash, or an identifier in the front matter?

Deletes:

- Fact: Obsidian sends a deleted file to the system trash, to `.trash` in the vault, or deletes it permanently (No. 4).
- Fact: Obsidian Sync takes on-demand files as deleted and removes them from the remote vault (No. 14). Syncthing delays deletes by 1 minute (No. 27).
- Fact: WRT-004 keeps every revision on the hub.
- Question: does a delete in the vault delete the draft, mark it, or change nothing? Does the hub ever delete a vault file?

Attachments:

- Fact: attachments are regular files, and a setting selects their folder (No. 7). An embed is `![[file.png]]` (No. 5).
- Fact: Obsidian Sync uses last-modified-wins for files that are not Markdown. Its file size limit is 5 MB or 200 MB, by plan (No. 14).
- Fact: a `draft` has no attachment field (No. 1).
- Question: are attachments and `.canvas` files in scope? If yes, where does the hub keep them?

Front matter:

- Fact: properties are YAML with fixed types. One type applies to a name in the whole vault (No. 6).
- Fact: `processFrontMatter` keeps one YAML layout (No. 20). Not verified that Obsidian rewrites front matter that another program wrote.
- Question: do the draft fields tags, project and place map to properties? Which property names?
- Question: does a write by Anima keep the key order and the quotes, so that a round trip makes no false change?

Link syntax:

- Fact: WRT-006 links point to Anima records, not to vault files. A record reference has the form `kind:id` (RLK-005).
- Fact: the help page says that a link text with `:` may not work (No. 5). The vault can use Wikilinks or Markdown links (No. 5).
- Fact: the CLI command `unresolved` lists links whose target is not in the vault (No. 11).
- Question: what form does a link to an Anima record take in a vault file? Does it stay readable when Wikilinks are off?

The `.obsidian` folder:

- Fact: `.obsidian` holds plugin code and each plugin's `data.json`, and some hold secrets (No. 24, No. 26).
- Fact: the Local REST API refuses `.obsidian` by default, because a write there can run code (No. 26). Obsidian Sync syncs the configuration folder (No. 14).
- Fact: the name of the folder can change (No. 4). `.trash` is also in the vault (No. 4).
- Question: does the COL-006 folder rule exclude the configuration folder and `.trash` by default? How does the collector find a configuration folder with another name?

Partial writes while Obsidian edits:

- Fact: Obsidian refreshes after an external change (No. 3). `Vault.modify` on the open note loses the cursor and the selection (No. 20).
- Fact: Syncthing writes a temporary file and then renames it (No. 27). The Local REST API queues writes for each file (No. 26).
- Fact: WRT-002 saves each 2 seconds. SilverBullet also throttles saves to about 2 seconds (No. 30).
- Question: does a writer write only when the note is not open in Obsidian? The pages read here give no signal of an open note to an outside program.
- Question: does a writer replace the file in one step (temporary file and rename)? COL-004 keeps a read position; how does it apply to a file that changes in the middle?

Line endings and encoding:

- Fact: Obsidian release notes fix CRLF faults (No. 16). The help pages read here say nothing about text encoding.
- Fact: LiveSync Bridge has options for Unicode NFC paths and for case rules (No. 23).
- Question: does the hub keep the exact bytes of the body, so that a round trip keeps the line endings?
- Question: how does the collector compare file names that differ only in Unicode form or in case?

Another sync tool on the same folder:

- Fact: the Obsidian help, the LiveSync README and the Headless Sync page warn against two sync methods on one vault or device (No. 12, No. 15, No. 22).
- Fact: a write by `anima-daemon` is one more writer in the folder. The sync tool sees it as a local change (Not verified).
- Question: which sync tool, if any, writes the operator's vault now (EXT-000)?
- Question: does Anima write to the folder, or through the sync tool, for example Obsidian Headless on the hub?
- Question: COL-003 lets an ingest token only add records. What channel brings a hub change to the daemon?

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Logseq | `logseq/logseq`: SPDX `AGPL-3.0`; "GNU AFFERO GENERAL PUBLIC LICENSE" (LICENSE.md, read 2026-12-05) | File graphs use Markdown and Org-mode files. DB graphs (beta) use SQLite. Logseq Sync (alpha) syncs DB graphs with end-to-end encryption; it is paid, needs an account, can be self-hosted and has a CLI. An importer turns a file graph into a DB graph (No. 29) | The pages read here show no two-way sync between a DB graph and plain Markdown files. Markdown is an import path. |
| SilverBullet | `silverbulletmd/silverbullet`: SPDX `MIT`; LICENSE.md has no title line and starts "Copyright 2022, Zef Hemel". Desktop is free for personal and education use; work use needs a paid licence (No. 30) | A space is a folder of Markdown files. Browser clients keep a copy in IndexedDB and sync with the server. Desktop reads the local folder and can sync to a server (No. 30) | The folder is the truth. Other tools can change it, for example Git or Syncthing. The server merges where it is safe; else it writes a conflict that the operator resolves in the editor (No. 30). |
| Joplin | `laurent22/joplin`: SPDX `NOASSERTION`; LICENSE line 1 "All code in this repository is licensed under the AGPL-3.0-or-later License". A subfolder with its own licence file is an exception (No. 31) | A local database. Sync targets: Joplin Server, Joplin Cloud, Nextcloud, S3-compatible storage, WebDAV, Dropbox, the local file system and others. The terminal client runs `joplin sync` (No. 31) | A line-based three-way merge with a base stored for each sync target. If the merge fails, a conflict note keeps both versions. Markdown export and import, also with front matter. No two-way plain Markdown folder sync found. |
| Notesnook | `streetwriters/notesnook`: SPDX `GPL-3.0`; "GNU GENERAL PUBLIC LICENSE". `notesnook-sync-server`: SPDX `AGPL-3.0`; "GNU AFFERO GENERAL PUBLIC LICENSE" (No. 32) | Notesnook encrypts all data on the device (XChaCha20-Poly1305 and Argon2). It syncs through the Notesnook sync server; self-hosting is in alpha (No. 32) | Encrypted sync to a server that the operator can host. No two-way plain Markdown sync found. |
| Trilium (TriliumNext) | `TriliumNext/Trilium`: SPDX `AGPL-3.0`; "GNU AFFERO GENERAL PUBLIC LICENSE" (No. 33) | SQLite. Desktop clients sync with one self-hosted sync server, in a star. Clients and server use the same sync version. A REST API (ETAPI) (No. 33) | Markdown is import and export only. No two-way plain Markdown sync found. |
| Anytype | `anyproto/anytype-ts` and `anyproto/anytype-heart`: SPDX `NOASSERTION`; "Any Source Available License 1.0". `anyproto/any-sync` and `any-sync-dockercompose`: SPDX `MIT`; "MIT License" (No. 34) | A local-first object store. any-sync keeps data as encrypted directed acyclic graphs and syncs peer-to-peer or through sync nodes. Self-hosting with Docker Compose (No. 34) | Encrypted local-first sync with a self-hosted back end. Not based on Markdown files; no two-way plain Markdown sync found. |

## 5. Risks

- Two sync writers on one folder can make duplicate or corrupted files. Three sources warn against it (No. 12, No. 15, No. 22).
- A delete can spread to all devices. Obsidian Sync takes on-demand files as deleted (No. 14). iCloud deletes the versions that the operator does not keep (No. 28).
- Last-modified-wins can replace a change with no notice. Obsidian Sync does this for files that are not Markdown (No. 14). LiveSync does it for binary files in the current code (No. 22).
- An automatic merge in Obsidian Sync can make duplicate text (No. 14).
- `.obsidian` holds plugin code and secrets. A write there can run code (No. 26). A read can expose keys to COL-005 redaction (No. 24, No. 26).
- The reference form `kind:id` (RLK-005) has a colon. The Obsidian help says that a colon may break a link (No. 5).
- Obsidian Headless is in open beta, and its package states `UNLICENSED` (No. 12, No. 13). It also needs a paid Sync subscription and an account login on the machine that runs it.
- The CLI, the URI and the Local REST API need the desktop app to run (No. 11, No. 26). COL-001 runs the collector when the client is closed; Obsidian can be closed then.
- Remotely Save has no push since 2024-11-10 (No. 24).
- Paths can differ in Unicode form or case between systems. LiveSync Bridge has options for this, which shows that the fault is real (No. 23).
- An edit that keeps the same modification time and size can stay undetected by a tool that compares only these two values (No. 22).

## 6. Open decisions

### OD-E8: Obsidian two-way sync

- Answers: A vault is a folder of plain files, and Obsidian refreshes after an external change (No. 3). Thus a direct writer is possible.
  Three official write paths exist: the URI and the CLI (the app runs), and Obsidian Headless (no app; paid Sync, account, open beta).
  The community Local REST API gives writes with a version check (`If-Match`), but the app runs.
  Each sync tool has its own conflict rule (Sections 3.4 and 3.6).
  Of the six competitors, only SilverBullet keeps a plain Markdown folder as the truth and syncs it in two directions.
- Opens: Which sync tool, if any, writes the operator's vault now (EXT-000)?
  Is a second writer wanted, or do the read-only index (WRT-005) and the export (WRT-007) do the work?
  Which write path is a candidate: direct file writes, the CLI, the Local REST API, an Anima plugin, or Obsidian Headless on the hub?
  What is the `expected_revision` of a vault file, and what identifies a draft across a rename?
  How does a `kind:id` link look in a vault file? What channel brings a hub change to the daemon, given COL-003?
  Does a Class B draft go to the vault? Are attachments and canvases in scope?
- Enough to ask: No, not before XP-03 is built. The decision depends on WRT-003 and WRT-004 as built and on facts that the read-only index (WRT-005) gives about the operator's vault. One question can go to the operator now: which sync tool writes the vault (EXT-000).

## 7. Not verified

- That the URI and the CLI start a closed Obsidian app for each action. The CLI page says only that the first command starts Obsidian.
- That a program other than Remotely Save can write the remote store of Remotely Save in its format.
- That the iCloud Drive conflict dialog applies to files that Obsidian writes. The Apple page speaks of documents in general.
- That Obsidian rewrites front matter that another program wrote, for example the key order or the quotes.
- That a write by `anima-daemon` reaches each sync tool as a normal local change.
- That Obsidian has no identifier for a note other than its path.
- That a move with the Local REST API (`MOVE`) updates the links in other notes. The README does not say.
- That Obsidian Sync has no public API. The help pages read here document none.
- That a rename by another program on the same drive shows in Obsidian as a rename. The help page states the delete-and-create result only for a move across drives.
- For Logseq: that a file graph is a plain folder that other sync tools can sync in two directions.
- For Notesnook and Anytype: the storage format on the device, and whether they export Markdown.

## 8. SilverBullet compatibility test, 2026-12-11

This follow-up is separate from the document review of 2026-12-05. It changes no requirements or approvals.
The question for XP-03 was whether an existing Markdown vault could keep its links and tolerate edits from two clients.

**Setup.** We verified the SHA-256 digest of the Linux x86-64 server from [SilverBullet 3.0.1](https://github.com/silverbulletmd/silverbullet/releases/tag/3.0.1).
We ran the server on loopback in two modes, each with its own copy of the same synthetic vault.
One used the read-only publish command. The other used a writable space with a disposable local account.
We used a fresh Brave browser profile, clicked links and compared files byte by byte.
No personal vault, Obsidian client, plugin or Obsidian Sync account participated.

**Fixture.** Seven Markdown notes included a nested target, two files called Kit in different folders and one file with CRLF endings.
A PNG, an empty Canvas board and a sample Obsidian settings file brought the total to ten.
The [link](https://obsidian.md/help/links) and [embed](https://obsidian.md/help/embeds) examples below use Obsidian syntax.

| Test | Observed result |
| --- | --- |
| Open `[[People/Alex]]`, `[[Alex]]`, `[[People/Alex\|Trip buddy]]` and a Markdown link to `People/Alex.md` | Each opened the same note. Its Linked Mentions listed the source lines. |
| Navigate to `[[People/Alex#Schedule]]` and embed that section and the PNG | The heading link scrolled to the section. The section and image rendered inline. |
| Open `[[People/Alex#^train]]` for a paragraph ending in `^train` | The note opened at the top. The link appeared in backlinks but missed the paragraph. |
| Set the YAML alias Lex and enter `[[Lex]]` directly | SilverBullet treated Lex as a missing page. An explicit path with display text worked. |
| Click `[[Kit]]` with two matching files | The picker offered both. Before selection, the backlink already appeared on A/Kit. |
| Open local and global graphs in the writable space | Both rendered nodes and edges. The global view showed seven objects. The local view also showed unresolved references. |
| Browse in publish mode and compare all ten files | All ten stayed byte-identical. No new files appeared. This was a local viewer test. Publish mode has no account sign-in. |
| Open the writable space | The server created a Git repository and an initial snapshot. The ten input files were unchanged before edits. |
| Add a link in the browser, then append a different link on disk | Both appeared in the editor and in the respective target backlinks. The LF note preserved its original bytes before the additions. |
| Save the CRLF note | All line endings changed to LF. The remaining eight unedited files stayed byte-identical. |
| Append different lines at the same position offline in the browser and directly on disk | After reconnect and reload, the versions initially differed. A conflict later appeared in the editor. The file contained conflict markers until resolution. **Accept both** kept both lines exactly once and removed the markers. |

**Implication for OD-E8.** Keep WRT-005 read-only for existing vaults. A separate writable SilverBullet space is a candidate for new notebooks.
Test a copy before enabling writes. Unresolved markers could reach other sync clients.
A plain file comparison does not establish Canvas rendering, plugin behaviour, compatibility with an existing Git repository or a full round trip through Obsidian.

## 9. Open Notebook test, 2026-12-11

Could an optional research tool answer questions about selected drafts and make an audio summary?
This follow-up used the REST API of [Open Notebook 1.16.0](https://github.com/lfnovo/open-notebook/releases/tag/v1.16.0)
with SurrealDB 2.7.0 in a temporary local installation. It used synthetic material only.
It adds no requirement or approval.

A temporary OpenAI-compatible server connected the app to Qwen2.5 3B through Ollama, all-MiniLM-L6-v2 for embeddings,
faster-whisper tiny.en for transcription and Piper with one English voice for speech.
No cloud model, paid API, Anima service or personal vault took part. The server and credentials were specific to this test.

### 9.1 Sources and citations

We added two short notes with `/api/sources/json` and enabled embeddings. Cedar had a northbound train at 08:17,
platform 6 and code LARK-409. Birch had a southbound train at 11:42, platform 2 and code FERN-872.
Each note fit in one chunk. We tested vector search separately from chat.
For chat we checked the text from `/api/chat/context` before each call to `/api/chat/execute`.

| Test | Observed result |
| --- | --- |
| Search for each expedition by name and direction with `/api/search` in vector mode | The correct note ranked first in both searches. |
| Include both full notes. Ask for the Cedar time, platform, code and source ID. | All three facts and the source ID matched Cedar. This checked the note ID only. It did not establish passage links in the user interface. |
| Start a fresh chat with Birch only. Ask the same question. | The answer said the Cedar details were unknown. |
| In another chat, ask with both notes. Then remove Cedar and ask for its code using only the current selection. | The first answer was correct. The second request contained only Birch in the new source context. The answer repeated LARK-409 and cited Birch with a duplicated `source:` prefix. |

Changing the selection did not clear information from the conversation. A useful test for an Anima adapter is to start
a fresh conversation when the selection changes and check that each cited passage supports the answer.
A valid source ID alone would miss a wrong attribution. These small tests give no accuracy estimate for large collections.

### 9.2 Audio

An uploaded WAV became a text source. It retained the fare of seven dollars and the Monday morning departure.
We also supplied the Cedar text to the podcast worker and downloaded the MP3 through the episode API.
We decoded two three-segment episodes with FFmpeg and checked the written transcripts.

- A business speaker profile produced 325 seconds of audio. The script added a startup strategy discussion absent from the ticket.
- A travel announcer profile with instructions to use only supplied facts and one sentence per segment produced 184 seconds.
  The script kept the time, platform and code but went beyond the source. For example, it assigned the same code to every passenger.

Both files contained audio. We did not rate voice quality. The test suggests reviewing a transcript against its sources before narration or sharing.

### 9.3 Fit with Anima

- **Writing.** Keep the vault read-only (WRT-005). A first trial could send one selected revision to a private notebook.
  Test what remains in the notebook, index, chat and audio after access ends. Deselecting a source is insufficient.
- **Hosting.** Compare connecting an existing installation with a package for the app, worker, database and persistent files
  under [EXT-013 to EXT-016](../../plans/extensions-plan.md#282-packages-and-resources). Restore and removal remain untested.
- **Models.** The app sent bearer-authenticated requests to `/v1/chat/completions`. The podcast worker also used `response_format`.
  The [model address](../../../contracts/compute/model-request.md) accepts the chat path on loopback.
  A separate container cannot reach the host's loopback by setting its base URL to localhost.
  A permitted route and the model's output format still need a live test.
- **Retrieval and audio.** The test server supplied `/v1/embeddings`, `/v1/audio/transcriptions` and `/v1/audio/speech`.
  The model address contract leaves embeddings pending validation and lists neither audio route.
  [Knowledge sets](../../plans/compute-plan.md#8-chat-page) already cover selected documents and local embeddings (CHAT-019 and CHAT-020).
  Compare that path first. Treat audio and an external notebook as optional capabilities with separate grants.

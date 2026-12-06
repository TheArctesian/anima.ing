# Record: research pass for People (XP-05), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-05 People: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.6; work item [XP-05](../../work-items/extensions/XP-05.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.6 and Section 7 (no open row; OD-E9 is decided) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes.
This record is the research pass for People. It covers the five sources of OD-E9 (decided): macOS Contacts,
iMessage, Instagram, X and GitHub. For each source, it records the access path, the permission and the data layout.
It also records six competitors.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- The layouts of the Instagram export and the X archive come from public repositories that read them. No export was made.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan Sections 2.4, 2.5, 2.9, 4.6, row OD-E9, and work item XP-05 | [extensions-plan.md](../../plans/extensions-plan.md), [XP-05](../../work-items/extensions/XP-05.md) | 2026-12-05 | Classes, PPL-001 to PPL-014, the five sources |
| 2 | Apple Developer, CNContactStore (page data) | https://developer.apple.com/documentation/contacts/cncontactstore | 2026-12-05 | Platforms, access methods, fetch methods, notes entitlement |
| 3 | Apple Developer, CNAuthorizationStatus.limited (page data) | https://developer.apple.com/documentation/contacts/cnauthorizationstatus/limited | 2026-12-05 | Platforms of limited access |
| 4 | Apple Developer, CNContactVCardSerialization (page data) | https://developer.apple.com/documentation/contacts/cncontactvcardserialization | 2026-12-05 | vCard read and write methods |
| 5 | IETF, RFC 6350 vCard Format Specification | https://www.rfc-editor.org/rfc/rfc6350 | 2026-12-05 | Version 4.0, media type, required properties, character set |
| 6 | Apple Support, change Privacy and Security settings on Mac | https://support.apple.com/guide/mac-help/change-privacy-security-settings-on-mac-mchl211c911f/mac | 2026-12-05 | What Full Disk Access opens |
| 7 | ReagentX/imessage-exporter (API: repository, licence, README, `docs/faq.md`, `docs/tables/messages.md`, `table.rs`, `body.rs`, `streamtyped.rs`, latest release) | https://github.com/ReagentX/imessage-exporter | 2026-12-05 | Database path, permission, `attributedBody`, licence, state |
| 8 | Instagram help, export your information (Meta help address) | https://www.facebook.com/help/instagram/181231772500920 | 2026-12-05 | Steps, options, download window |
| 9 | Instagram help, same article at help.instagram.com | https://help.instagram.com/181231772500920 | 2026-12-05 | Not read: the page gave only its title to the automatic reader. Row 8 is the same article. |
| 10 | Meta for Developers blog, update on Instagram Basic Display API (2024-09-04) | https://developers.facebook.com/blog/post/2024/09/04/update-on-instagram-basic-display-api/ | 2026-12-05 | End date of the API for consumer apps |
| 11 | Meta for Developers, Instagram Platform | https://developers.facebook.com/docs/instagram-platform | 2026-12-05 | Account types of the API |
| 12 | prnvvv/Instalytics, `docs/parser/instagram-export-format.md` (API) | https://github.com/prnvvv/Instalytics | 2026-12-05 | Layout and entry shape of followers and following |
| 13 | cecobask/instagram-insights, `pkg/instagram/constants.go` (API) | https://github.com/cecobask/instagram-insights | 2026-12-05 | Paths of followers and following |
| 14 | Androz2091/instaddict, `src/app/extractor.js` (API) | https://github.com/Androz2091/instaddict | 2026-12-05 | Path of message files in the JSON export, text decoding |
| 15 | Antrubtor/SocialStats, `src/instagram.py` (API) | https://github.com/Antrubtor/SocialStats | 2026-12-05 | Path of message files in the JSON export |
| 16 | ethanriverpage/memoria, `docs/Instagram-Messages-Schema.md` (API) | https://github.com/ethanriverpage/memoria | 2026-12-05 | Message folders, message requests, older layout |
| 17 | X help, how to download your X archive | https://help.x.com/en/managing-your-account/how-to-download-your-x-archive | 2026-12-05 | Not read: the server returned HTTP 403. |
| 18 | lhl/tweetxvault, `docs/ANALYSIS-archive-import.md` (API) | https://github.com/lhl/tweetxvault | 2026-12-05 | File list of an X archive of 2026-03-16 |
| 19 | timhutton/twitter-archive-parser, `parser.py` (API) | https://github.com/timhutton/twitter-archive-parser | 2026-12-05 | Shape of `follower.js` and `following.js` |
| 20 | X developer docs, about the X API and pricing | https://docs.x.com/x-api/getting-started/about-x-api, https://docs.x.com/x-api/getting-started/pricing | 2026-12-05 | Access model, paid reads of follows and direct messages |
| 21 | GitHub Docs, REST followers | https://docs.github.com/en/rest/users/followers | 2026-12-05 | Paths, pagination, private profiles |
| 22 | GitHub Docs, endpoints available for GitHub App installation access tokens | https://docs.github.com/en/rest/authentication/endpoints-available-for-github-app-installation-access-tokens | 2026-12-05 | The followers paths are on the list |
| 23 | GitHub Docs, permissions required for GitHub Apps | https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps | 2026-12-05 | The "Followers" user permission |
| 24 | monicahq/monica (API: repository, licence, README) | https://github.com/monicahq/monica | 2026-12-05 | Licence, state, hosting, reminders |
| 25 | twentyhq/twenty (API) and twenty.com | https://github.com/twentyhq/twenty, https://twenty.com/ | 2026-12-05 | Licence file, purpose, free and paid |
| 26 | Clay: clay.earth redirects to me.sh | https://clay.earth/, https://me.sh/ | 2026-12-05 | Product page of Mesh. The page does not name Clay. |
| 27 | Dex home page and pricing | https://getdex.com/, https://getdex.com/pricing/ | 2026-12-05 | Sources, paid with a trial |
| 28 | mattogodoy/nametag (API: repository, licence, README) | https://github.com/mattogodoy/nametag | 2026-12-05 | Licence, state, CardDAV, vCard, merge |
| 29 | moritzWa/orbit (API: repository, README) | https://github.com/moritzWa/orbit | 2026-12-05 | Local-first sources, Full Disk Access, no licence file |

## 3. Facts

### 3.1 macOS Contacts

- `CNContactStore` fetches and saves contacts, groups and containers. Lowest versions: macOS 10.11, iOS 9.0, Mac Catalyst 13.1.
- The access methods are `requestAccess(for:completionHandler:)` and `authorizationStatus(for:)`.
- The Info.plist key `NSContactsUsageDescription` holds the text that tells the person why the app asks for access.
- The fetch methods include `enumerateContacts(with:usingBlock:)`, `unifiedContacts(matching:keysToFetch:)` and `unifiedMeContactWithKeys(toFetch:)`.
- Apple recommends these practices: fetch only the keys that you need, fetch again after `CNContactStoreDidChange`, and do not fetch on the main thread.
- The notes of a contact need the entitlement `com.apple.developer.contacts.notes`.
- `CNAuthorizationStatus.limited` gives access to a subset of contacts. Its platforms are iOS 18.0, iPadOS 18.0, Mac Catalyst 18.0, visionOS 2.0 and watchOS 11.0. The page data does not list macOS.
- `CNContactVCardSerialization` reads (`contacts(with:)`) and writes (`data(with:)`) vCard data from macOS 10.11. The page does not name the vCard version.
- RFC 6350 (August 2011, Standards Track) defines vCard 4.0. It obsoletes RFC 2425, RFC 2426 and RFC 4770.
- RFC 6350: the media type is `text/vcard`. `BEGIN` and `END` enclose a vCard. `VERSION` and `FN` are required.
- RFC 6350 names these properties: `N`, `FN`, `TEL`, `EMAIL`, `BDAY`, `PHOTO` and `UID`. A vCard uses UTF-8 only.

### 3.2 iMessage on macOS

- The default database is `Library/Messages/chat.db` in the home folder (`DEFAULT_PATH_MACOS` in `table.rs` of imessage-exporter).
- Attachments are under `~/Library/Messages` in the folders `Attachments` and `StickerCache` (FAQ of imessage-exporter).
- The FAQ tells the person to give the terminal Full Disk Access. The Contacts database is also protected, and without the permission the export shows phone numbers and addresses only.
- Apple: Full Disk Access lets an app reach almost all files. This includes data of Mail, Messages, Safari and Home, Time Machine backups and some administration settings.
- The setting is in System Settings > Privacy & Security > Full Disk Access.
- imessage-exporter reads only data on the disk. It cannot read messages that are only in iCloud.
- The `message` table has the column `attributedBody` (BLOB). imessage-exporter reads the message text from a `typedstream` `NSAttributedString` payload in that column.
- imessage-exporter has a second, older parser (`streamtyped`). It gets plain text when the full `typedstream` reader fails.
- The README credits sources that the project used to reverse engineer the `typedstream` format. Apple does not document the database.
- The README states support for each iMessage feature up to macOS 27.2 and iOS 27.2. The latest release is 5.0.1 of 2026-10-29.
- Licence: GPL-3.0; "GNU GENERAL PUBLIC LICENSE" (read 2026-12-05). Last push 2026-11-15; not archived.

### 3.3 Instagram

- The help article now names the tool "Export your information". It is in Settings > Meta Account > Your information and permissions.
- The steps: Create export, select the profile, and select Export to device. Then select the information, a date range, a format, an email and a media quality.
- When the export is ready, Instagram sends an email and a notification. The person has 4 days to download it from "Available downloads".
- The article says that the email with the link can take up to 30 days.
- The article text that was read names a format choice, but not the names HTML and JSON. Public readers read both JSON files and HTML files.

The JSON layout below comes from public repositories (rows 12 to 16 of Section 2):

| Data | Path in the JSON export | Repositories that read it |
| --- | --- | --- |
| Followers | `connections/followers_and_following/followers_1.json`, `followers_2.json` and more | Instalytics, instagram-insights, instaddict |
| Following | `connections/followers_and_following/following.json` (key `relationships_following`) | Instalytics, instagram-insights |
| Messages | `your_instagram_activity/messages/inbox/<name>_<id>/message_1.json`, `message_2.json` and more | instaddict, SocialStats |
| Message requests | `your_instagram_activity/messages/message_requests/` | memoria (HTML export) |
| Older exports | `followers_and_following/` and `messages/inbox/` at the root of the archive | Instalytics, memoria (before 2023) |

- An entry of the followers and following files has `string_list_data` with `href`, `value` (the username) and `timestamp` (Unix seconds).
- Instalytics: the followers and following files hold no display name. In newer exports, the following file gives the username in `title`.
- instaddict decodes text of the JSON export again with `decodeURIComponent(escape(...))`.
- Meta ended the Instagram Basic Display API on 4 December 2024.
- The Meta blog says: "there will no longer be a set of Instagram APIs for consumer developer apps".
- The Instagram Platform APIs are for Instagram Business accounts and Creator accounts.

### 3.4 X

- The X help page was not read (HTTP 403). The facts below come from public repositories.
- tweetxvault read an archive of 2026-03-16. `data/manifest.js` lists the datasets of the archive.
- That archive has `data/follower.js`, `data/following.js`, `data/direct-messages.js` and `data/direct-messages-group.js`.
- It also has `data/tweets.js`, `data/account.js`, `data/profile.js`, `data/like.js` and the folder `data/tweets_media/`.
- Each `.js` file holds JSON after a `window.YTD.` assignment. A reader removes that wrapper and parses the JSON.
- In `follower.js` and `following.js`, each entry holds an `accountId`. twitter-archive-parser gets the handle from other data, or writes an unknown marker.
- The X API uses pay-per-usage credits. The pages read describe no free level.
- Reads of followers and following are paid. Reads of the own followers and following ("Owned Reads") are also paid.
- Reads of direct message events are paid.

### 3.5 GitHub

- `GET /users/{username}/followers` and `GET /users/{username}/following` list the followers of a user and the users that a user follows.
- Both paths take `per_page` (default 30, maximum 100) and `page`.
- For a private profile, both paths give an empty list, unless the request is authenticated as that user.
- Both paths are on the GitHub list of endpoints for GitHub App installation access tokens.
- `GET /user/followers` and `GET /user/following` (the authenticated user) need the user permission "Followers" (read). That permission applies to user access tokens only.

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Monica | AGPL-3.0; "### GNU AFFERO GENERAL PUBLIC LICENSE" (file `LICENSE.md`, read 2026-12-05). Free to self-host; a paid hosted account exists. Last push 2026-12-04. | The person types the data. Reminders go by email or another notification channel. | A single-user directory with reminders, like PPL-013. |
| Twenty | NOASSERTION. The licence file says that the project is mostly under AGPL v3.0, and that marked files are under a commercial licence. Self-hosting is free; the cloud is paid. | CSV import and an API. The page describes no email or contacts sync. | A CRM for sales teams, not a personal directory. |
| Clay (clay.earth now goes to me.sh, "Mesh") | Closed source. Free and paid. | Hosted. The page names Facebook, LinkedIn, Instagram, Notion, WhatsApp and X, and email and meetings. | Reminders to reconnect, and one person across many networks. |
| Dex | Closed source. Paid, with a trial. | Hosted. The page names email, calendar, LinkedIn, WhatsApp, iMessage, Facebook, Instagram, phone contacts and CSV. | A timeline of contact (PPL-003) and keep-in-touch reminders (PPL-013). |
| Nametag | AGPL-3.0; "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05). Free to self-host; the hosted version is free with limits and paid. Last push 2026-12-02. | CardDAV sync, and vCard and JSON import and export. | Duplicate detection and merge of contacts, like PPL-005. |
| Orbit (moritzWa/orbit) | GitHub shows no licence file. The README calls it open source. Last push 2026-10-24. | Local-first, one SQLite file. It reads `chat.db` and the AddressBook files directly, with Full Disk Access for the terminal. Instagram from the export. X followers from a CSV of a browser extension; X direct messages from the archive. | The same sources as OD-E9. Its merge keeps redirect records, so a new import stays stable (PPL-009). |

## 5. Risks

- Full Disk Access opens almost all files to the program that holds it. The collector is a part of `anima-daemon` (OD-E2).
- Apple does not document `chat.db` or `attributedBody`. The readers reverse engineer the format, and a macOS update can change it.
- imessage-exporter shows GPL-3.0. This record quotes the licence and does not interpret it.
- The Instagram layout changed in the past: the folders moved, and file names such as `followers.json` and `followers_1.json` both occur.
- The Instagram followers and following files give a username and a URL, not a numeric account ID. A username can change.
  PPL-004 and PPL-009 name a stable identifier and an external ID.
- The X follower files give an account ID without a handle. The X API that gives handles is paid, and the plan does not use it.
- The X help page was not read. The X layout comes from public repositories only.
- Messages that are only in iCloud are not on the disk, so the collector cannot read them.
- Limited access to Contacts is not listed for macOS. A grant on macOS is for all contacts.
- The Instagram download stays for 4 days only. PPL-011 sends a reminder each 3 months.

## 6. Open decisions

No open row of Section 7 names this extension.

What the facts add to OD-E9 (decided: macOS Contacts, iMessage, Instagram, X and GitHub):

- macOS Contacts: `CNContactStore` works from macOS 10.11 and needs `NSContactsUsageDescription`. Contact notes need an extra entitlement. A vCard upload follows RFC 6350 (vCard 4.0); Apple does not name the version that it writes.
- iMessage: the collector reads `~/Library/Messages/chat.db` with Full Disk Access. The text is in the `attributedBody` column, in a format that Apple does not document.
- Instagram: the tool is now "Export your information" in the Meta Account settings. The JSON layout is known from public readers. No Instagram API is for personal accounts. This agrees with Section 4.6.
- X: the archive has `follower.js`, `following.js`, `direct-messages.js` and `direct-messages-group.js`. The X API reads of follows and direct messages are paid. This agrees with Section 4.6.
- GitHub: an installation access token can call the public followers and following paths of a user. This answers the check in the GitHub row of Section 4.6.

Questions for the launch brief (ENG-012):

1. Which program holds Full Disk Access: all of `anima-daemon`, or a small separate reader? The permission opens almost all files.
2. How does `anima-daemon` show the Contacts prompt? The prompt text comes from `NSContactsUsageDescription` in an Info.plist.
3. Does the collector read the notes of contacts? That needs the entitlement `com.apple.developer.contacts.notes`.
4. Does the collector use `CNContactStore`, or read the AddressBook files directly as Orbit does?
5. Which vCard versions does the upload accept: 4.0 (RFC 6350) only, or also older versions?
6. Which `typedstream` reader does the collector use? imessage-exporter shows GPL-3.0; this record does not interpret it.
7. What is the external ID of an Instagram account for PPL-009, if the export gives only a username?
8. Does the Instagram import accept the current layout and the older layout at the root of the archive?
9. How does the person page show an X handle, if the archive gives only an account ID and the API is not used?
10. Does the X archive hold the encrypted direct messages of X? No page read answers this.
11. Does People use the installation token of Projects (public lists only), or a user access token with the "Followers" permission?
12. Does the reminder of PPL-011 tell the operator that the Instagram download stays for 4 days only?

## 7. Not verified

- That the Instagram export offers the format names HTML and JSON (the help text read names "a format" only).
- The current names of the Instagram export files on a Meta page. The record took them from public repositories.
- The reason for the second decoding step of instaddict (the text encoding of the export).
- The layout of the X archive on an X page (the help page was not read).
- That the X archive holds all direct messages, among them encrypted ones.
- That newer macOS versions leave the `text` column of `message` empty and keep the text only in `attributedBody`.
- The vCard version that macOS Contacts writes on export.
- How macOS shows the Contacts prompt for a program without an app bundle.
- The rate limits of a GitHub App installation token (not read).
- That Monica imports vCard files (the README read does not say).
- That Clay and Mesh are the same product. The clay.earth address redirects to me.sh, but the page does not say so.

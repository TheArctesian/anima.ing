# Record: research pass for History (XP-07), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-07 History: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.8; work item [XP-07](../../work-items/extensions/XP-07.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.8 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes. This record is the research pass for History (XP-07). It covers open-source personal timelines and other timeline products. For each, it gives the licence, the sources that it reads, how it shows unknown time and how it marks inferred entries. It also gives facts about three import formats for a history page: the Google Maps Timeline export, Apple Photos metadata and Strava activity time.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- GitHub repositories were read with `gh api` (repository, licence, readme and single files). No repository was cloned.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan, Sections 2.3, 2.7 and 4.8 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | TML-001 to TML-012, HIS-001 to HIS-008, the rows of OD-E16 and OD-E17 |
| 2 | Work item XP-07 | [XP-07.md](../../work-items/extensions/XP-07.md) | 2026-12-05 | "Done when": one week with entries from three extensions; hours with no data show as "Unknown" |
| 3 | Timelinize repository | https://github.com/timelinize/timelinize | 2026-12-05 | Licence, readme: sources, import model, map of items with no location |
| 4 | Timelinize schema | https://github.com/timelinize/timelinize/blob/main/timeline/schema.sql | 2026-12-05 | The time columns of an item: timestamp, timespan, timeframe, time offset, offset origin, time uncertainty |
| 5 | Timelinize documents | https://timelinize.com/docs | 2026-12-05 | The list of data sources |
| 6 | Timelinize: Google Location History | https://timelinize.com/docs/data-sources/google-location-history | 2026-12-05 | The on-device Timeline export, its file name, no source device in the file |
| 7 | Timelinize: Apple Photos | https://timelinize.com/docs/data-sources/apple-photos | 2026-12-05 | It reads the library database and the originals |
| 8 | Timelinize: Strava | https://timelinize.com/docs/data-sources/strava | 2026-12-05 | It reads the bulk export: profile and activity log |
| 9 | HPI repository | https://github.com/karlicoss/HPI | 2026-12-05 | Licence, readme, module list, `doc/DESIGN.org`, `src/my/time/tz/via_location.py` |
| 10 | Promnesia repository | https://github.com/karlicoss/promnesia | 2026-12-05 | Licence, readme: sources, the fields of a visit |
| 11 | Perkeep repository | https://github.com/perkeep/perkeep | 2026-12-05 | Licence, readme, the folder names of `pkg/importer` |
| 12 | Dawarich repository | https://github.com/Freika/dawarich | 2026-12-05 | Licence, readme, the import source list in `app/models/import.rb` |
| 13 | Dawarich: import existing data | https://dawarich.app/docs/tutorials/import-existing-data | 2026-12-05 | Import formats, inferred end of a Swarm visit |
| 14 | Memacs repository | https://github.com/novoid/Memacs | 2026-12-05 | Licence, readme: sources, output to Org mode |
| 15 | TimelineBuilder repository | https://github.com/facebookresearch/personal-timeline | 2026-12-05 | Licence, archived state, readme: sources |
| 16 | Candid repository | https://github.com/candid-oss/candid | 2026-12-05 | Licence, readme: sources, how it keeps inferences |
| 17 | GitHub repository search | `gh api search/repositories` (topic `lifelogging`; "personal timeline" in the description) | 2026-12-05 | Other open-source timelines (rows 14 to 16) |
| 18 | Exist.io home page | https://exist.io/ | 2026-12-05 | Connected services, what it shows, paid |
| 19 | Day One home page | https://dayoneapp.com/ | 2026-12-05 | A journal app, export, free with a paid plan |
| 20 | Google Maps Help: Manage your Timeline (three platform tabs) | https://support.google.com/maps/answer/6258979 | 2026-12-05 | Timeline on each device, export menu paths on Android and iPhone, file name on iPhone |
| 21 | Google Maps Help: Timeline on your device | https://support.google.com/maps/answer/14169818 | 2026-12-05 | Timeline data comes from the device, not available on a computer |
| 22 | Apple: Manage location metadata in Photos | https://support.apple.com/guide/personal-safety/manage-location-metadata-in-photos-ips0d7a5df82/web | 2026-12-05 | Coordinates in each photo, hide or revert a location |
| 23 | Apple: Photos on Mac, titles, dates and locations | https://support.apple.com/guide/photos/add-titles-captions-and-more-phta4e5a733f/mac | 2026-12-05 | Adjust Date and Time with a time zone, change a location |
| 24 | Apple: Photos on Mac, export | https://support.apple.com/guide/photos/export-photos-videos-and-slideshows-pht6e157c5f/mac | 2026-12-05 | Export Unmodified Original, IPTC as an XMP sidecar |
| 25 | Strava API reference | https://developers.strava.com/docs/reference/ | 2026-12-05 | Time fields of an activity, the time stream |
| 26 | Strava support: export | https://support.strava.com/hc/en-us/articles/216918437-Exporting-your-Data-and-Bulk-Export | 2026-12-05 | Export of one activity and of the account |

## 3. Facts

### 3.1 What History reads (from the plan)

- HIS-002: History reads only the timeline (Section 2.3). It reads no domain table.
- TML-002 gives each Evidence entry a start time, an optional end time, a basis and a list of uncertainty notes. The notes are text.
- TML-003 gives four values of the basis: observed, planned, reported by the operator, inferred.
- TML-010 keeps a calendar date as a date. TML-011 forbids a claim of exact order across the clocks of different machines.
- Section 7 of this copy of the plan shows OD-E16 (clock skew) and OD-E17 (record references) as not decided. Both were decided by the operator on 2026-12-04. The text of that decision is not in the plan on this branch.

### 3.2 Unknown or approximate time in other projects

| Project | What it records about time | Source |
| --- | --- | --- |
| Timelinize | Each item has a start (`timestamp`) and an optional end (`timespan`). A separate column, `timeframe`, marks an item that "takes place somewhere between timestamp and timeframe, but it's not certain exactly when". `time_offset` keeps the zone of the source; a null offset means wall time. `time_offset_origin` records how the offset was found or inferred. `time_uncertainty` gives a fuzz in milliseconds. | Row 4 |
| Timelinize | `coordinate_uncertainty` gives a fuzz for latitude and longitude. | Row 4 |
| HPI | A module (`my.time.tz.via_location`) guesses the time zone of a time with no zone from location data. Its design note says data is messy and that it keeps the good part of the data when some records have errors. | Row 9 |
| Promnesia | The timestamp of a visit is required. The readme says that it can become optional, because "sometimes you don't have a meaningful timestamp". | Row 10 |
| Dawarich | A Foursquare Swarm export has no check-out time. Dawarich ends each visit at the next check-in, or after two hours at most. | Row 13 |

### 3.3 Inferred entries in other projects (HIS-003)

- Timelinize marks an item that the operator changed by hand. Its `modified` column keeps the time of the change, and the schema then treats the item as changed, not as imported. Compare HIS-008 (basis "reported by the operator").
- Timelinize shows items with no location on its map. It uses the entity: a message received near the time of a located photo of the same person gets a grey pin. The readme shows this as a grey dot or pin, separate from located items.
- Candid says that it keeps raw records, episodes and memories apart. Its readme says that "every AI inference keeps its source, model and confidence".
- Dawarich suggests visits. The operator can confirm or reject each suggestion (readme, "Visits (Beta)").
- No other page read in this pass shows a visual mark for an inferred entry.

### 3.4 Coverage and hours with no data (HIS-004)

- No product read in this pass shows a count of sources for each hour.
- No product read in this pass shows an hour with no data as "Unknown".
- Timelinize has a dashboard chart of the kinds of data at each time of day over the years (readme). It is a density chart, not a coverage strip.
- Dawarich has an endpoint for the months that have points (`/api/v1/points/tracked_months`, routes file). This is coverage at month scale.

### 3.5 Import format: Google Maps Timeline on the device

Google is not a supplier option in this record. These are facts about a file that the operator can already have.

- Timeline data comes from the device. Maps keeps visits and routes on each signed-in device. Timeline is not available in Maps on a computer (row 21).
- A backup is optional. With backup on, Maps keeps an encrypted copy on Google servers (row 20).
- Android export: Settings, Location, Location services, Timeline, "Export Timeline data". The operator picks a place to save the file (row 20, Android tab). The page does not name the file.
- iPhone export: Google Maps, profile picture, Settings, Location & Privacy, export Timeline data, save to Files. The page names the file `location-history.json` (row 20, iOS tab).
- Timelinize and Dawarich call the on-device export `Timeline.json` (rows 6 and 13). Timelinize needs the original file name, because its import planner reads the name.
- Timelinize says that the on-device file does not name its source device. The operator types a device name at import (row 6).
- Timelinize says that the on-device format is a reduced form of the older Takeout data (row 6).

### 3.6 Import format: Apple Photos metadata

- The Camera app writes the coordinates of the place into each photo and video when it has location access (row 22).
- On a Mac, Image, Location, Hide Location or Revert to Original Location removes or restores a location (row 22).
- Image, Adjust Date and Time changes the date and time of selected photos. The operator can pick a time zone on a map (row 23).
- The page does not say how to restore the original date and time (row 23).
- "Export Unmodified Original" exports the file in its import format. "Export IPTC as XMP" writes IPTC metadata and keywords to a sidecar XMP file (row 24).
- Timelinize reads the Photos library package: the database and the original files. It imports only originals that are on the Mac (row 7).

### 3.7 Import format: Strava activity time

- An activity has `start_date` ("The time at which the activity was started") and `start_date_local` (the start in the local time zone) (row 25).
- It also has `timezone`, `elapsed_time` and `moving_time`. Both durations are in seconds (row 25).
- The time stream is a sequence of time values in seconds. A latitude and longitude stream is also available (row 25).
- The Strava API has no field for an end time in the fields read. An end time is start plus a duration.
- One activity exports from its page as the original file or as GPX. The export of the account starts in Settings, My Account. Strava sends a link by email (row 26).

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Timelinize | SPDX `AGPL-3.0`; title line "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05) | Imports of exports and files: Google Location History, Google Photos, Apple Photos, Apple Messages, iPhone, iCloud, Android text messages, Facebook, Instagram, X, Telegram, WhatsApp, Google Voice, Strava, emails, calendars, contacts, vCard, GPX, GeoJSON, KML, NMEA, media files | Time as columns, not text: an end, an uncertain interval, a zone and how the zone was found, a fuzz. A mark for items changed by hand. |
| HPI | SPDX `MIT`; title line "MIT License" (read 2026-12-05) | Python modules that read exports on disk: location, photos, health, reading, messages, browser history, code and more | A time zone guessed from location is an inference. Keep the good records when some records have errors. |
| Promnesia | SPDX `MIT`; title line "MIT License" (read 2026-12-05) | Browser history, Google Takeout, chat and social exports (through HPI), plain-text notes | A visit has a "locator", a link back to the source record. Compare HIS-006. |
| Perkeep | SPDX `Apache-2.0`; title line "Apache License" (read 2026-12-05) | Importers in `pkg/importer`: bluesky, feed, flickr, googletakeout, instapaper, livejournal, mastodon, pinboard, plaid, raindrop, runkeeper, strava, swarm, twitter | A store first, a timeline second. No timeline page was read. |
| Dawarich | SPDX `AGPL-3.0`; title line "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05). Self-host free; Dawarich Cloud paid | Location only: phone apps, Google Timeline files, OwnTracks, GPX, GeoJSON, KML, CSV, TCX, FIT, Polarsteps, Swarm, Immich, Photoprism | An inferred end of a visit has a fixed rule (two hours at most). The operator confirms or rejects a suggested visit. |
| Memacs | SPDX `GPL-3.0`; title line "GNU GENERAL PUBLIC LICENSE" (read 2026-12-05) | Modules that read email, browser history, SMS, RSS, bank statements, git logs, phone calls and more, and write Org mode files | A timeline can be a plain agenda of timestamped entries. |
| TimelineBuilder (facebookresearch/personal-timeline) | SPDX `Apache-2.0`; title line "Apache License" (read 2026-12-05). The repository is archived | Exports of health, shopping, books, music, payments, photos, location and posts | Archived. Its map view needs a key of a commercial map service, so it is not an option here. |
| Candid | SPDX `Apache-2.0`; title line "Apache License" (read 2026-12-05) | macOS capture: apps and windows, screenshots, audio, speech, mail and calendar | Keep raw records apart from inferences. Each inference keeps its source and confidence. |
| Exist.io | Paid | Connected services: health, fitness, productivity, music, code, calendar, weather and more | Daily attributes and correlations, not a timeline of entries. The home page says nothing about missing days. |
| Day One (a journal only) | Free; a paid plan exists | Entries written by the person, with photos, video and audio | A journal: every entry is "reported by the operator" (HIS-008). "On This Day" shows past entries. |

## 5. Risks

- Uncertainty as text only. TML-002 keeps uncertainty as a list of notes. A coverage strip or an interval on a day view can need a structured value. Timelinize keeps it in columns. A change here is an engine change (XP-001).
- Time zone of a day. TML-008 says that a time zone changes only how an instant is shown. HPI shows that the zone at a past moment is often an inference from location. A day view across time zones can show a day of 23 or 25 hours, or split a trip.
- Date-only records. TML-010 keeps a date as a date. Promnesia shows that some records have no meaningful time. The hour scale of HIS-001 has no place for a date-only entry.
- Inferred ends. Dawarich ends a Swarm visit after two hours at most. Strava gives a duration, not an end. An adapter that computes an end time makes an inferred value from observed data.
- Google on-device export. The file names no device. The format is a reduced form of the older export. A user report says that some exports cover only a short window (Not verified).
- Photo times. The operator can change the date and time of a photo in Photos. The original time is then not certain to be the camera time.
- Coverage strip. No product read in this pass has a coverage strip. There is no tested pattern to copy.

## 6. Open decisions

No open row of Section 7 names this extension.

Questions for the launch brief (ENG-012):

1. HIS-004 counts "sources with data" for each hour. Is that a source with an entry in the hour? Or is it a source that was able to record in that hour, for example a phone collector that was on?
2. What does the coverage strip show for an hour that has only inferred entries: covered, or a separate state?
3. Where does the day view put an entry that has only a date (TML-010): in an all-day row, or not at all at the hour scale?
4. Which time zone sets the bounds of a day in the day view? The options are the zone of the hub, a zone that the operator sets, or the zone of the place.
5. Is a list of text notes (TML-002) enough to draw an uncertain interval, as Timelinize does with `timeframe`? If not, the change is an engine change (XP-001).
6. When an adapter computes an end time (Strava start plus `elapsed_time`, a Swarm visit), is the entry "observed" with an uncertainty note, or "inferred"?
7. OD-E16 and OD-E17 were decided by the operator on 2026-12-04. How does that decision change HIS-003 (basis shown on each entry) and HIS-006 (open the source record)?
8. Is the Google Timeline file (`location-history.json` or `Timeline.json`) a History source through Map, or only a Map source?
9. Does History show an Apple Photos time that the operator changed in Photos as "observed" or as "reported by the operator"?

## 7. Not verified

- Timelinize says that Google deleted the server copy of the history by 2025 and that the device deletes old history after a period. No Google page read in this pass says this.
- A Google Maps community thread says that some on-device exports cover only the current day. This record did not read the thread.
- The Google Android help page does not name the export file. The name `Timeline.json` comes from Timelinize and Dawarich only.
- A search result summary says that Apple's guide names a camera clock set to the home zone as a reason to adjust the time. The page read in this pass did not show that sentence.
- The contents of the Strava bulk export archive, for example a list of activities and the original files. The page read does not describe them.
- The Day One home page shows a calendar and a timeline in pictures only. Its text does not describe them.
- Exist.io: the home page does not say how it shows a day with no data.

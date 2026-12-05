# Record: research pass for Map (XP-01), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-01 Map: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.1; work item [XP-01](../../work-items/extensions/XP-01.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.1 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes. This record is the research pass for Map (XP-01). It covers four subjects: location intake, map tiles and map libraries, reverse geocoding for place names, and competitors for the map of a life. Each tile and geocoding option in this record runs on a self-hosted machine or on an independent service. None needs a large cloud supplier.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- GitHub repositories were read with `gh api` (repository, licence, readme and single files). No repository was cloned.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan, Sections 2.7 and 4.1, task rows of E0-5, rows OD-E24 to OD-E26 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | MAP-001 to MAP-009, PLC-001 to PLC-006, what the engine already reads |
| 2 | Work item XP-01 | [XP-01.md](../../work-items/extensions/XP-01.md) | 2026-12-05 | "Done when": an OwnTracks or Overland fix and a Google Timeline export as trails and visits; no tile request leaves the network |
| 3 | Dawarich repository | https://github.com/Freika/dawarich | 2026-12-05 | Licence, readme, `config/routes.rb`, `swagger/v1/swagger.yaml`, `app/models/import.rb`, `app/services/users/safe_settings.rb` |
| 4 | Dawarich home page | https://dawarich.app/ | 2026-12-05 | Self-host free, Dawarich Cloud paid |
| 5 | Dawarich: import existing data | https://dawarich.app/docs/tutorials/import-existing-data | 2026-12-05 | Import formats, reverse geocoding of each imported point |
| 6 | OwnTracks iOS app repository | https://github.com/owntracks/ios | 2026-12-05 | Licence |
| 7 | OwnTracks Android app repository | https://github.com/owntracks/android | 2026-12-05 | Licence |
| 8 | OwnTracks Recorder repository | https://github.com/owntracks/recorder | 2026-12-05 | Licence, readme: HTTP mode, reverse-geo cache |
| 9 | OwnTracks booklet: HTTP | https://owntracks.org/booklet/tech/http/ | 2026-12-05 | HTTP mode of the apps, headers, server reply |
| 10 | OwnTracks booklet: JSON | https://owntracks.org/booklet/tech/json/ | 2026-12-05 | Fields of the `location` payload |
| 11 | Overland repository | https://github.com/aaronpk/Overland-iOS | 2026-12-05 | Licence, readme |
| 12 | Overland API page | https://overland.p3k.app/api | 2026-12-05 | Request body, token, required reply |
| 13 | Traccar repository and client | https://github.com/traccar/traccar and https://github.com/traccar/traccar-client | 2026-12-05 | Licences, readme |
| 14 | Traccar home page | https://www.traccar.org/ | 2026-12-05 | Self-host free, managed hosting paid |
| 15 | GPSLogger repository | https://github.com/mendhak/gpslogger | 2026-12-05 | Licence, readme: output formats |
| 16 | OSMF tile usage policy | https://operations.osmfoundation.org/policies/tiles/ | 2026-12-05 | Rules of `tile.openstreetmap.org` |
| 17 | PMTiles repository | https://github.com/protomaps/PMTiles | 2026-12-05 | Licence, readme, `js/package.json` |
| 18 | Protomaps basemaps repository | https://github.com/protomaps/basemaps | 2026-12-05 | Licence |
| 19 | Protomaps documents | https://docs.protomaps.com/ and https://docs.protomaps.com/basemaps/downloads | 2026-12-05 | Single-file archive, daily builds, `pmtiles extract`, ODbL attribution |
| 20 | OpenFreeMap repository | https://github.com/hyperknot/openfreemap | 2026-12-05 | Licence |
| 21 | OpenFreeMap home page and terms | https://openfreemap.org/ and https://openfreemap.org/tos/ | 2026-12-05 | Free public instance, limits of offline downloads, terms |
| 22 | MapLibre GL JS repository | https://github.com/maplibre/maplibre-gl-js | 2026-12-05 | Licence, `package.json` |
| 23 | Leaflet repository | https://github.com/Leaflet/Leaflet | 2026-12-05 | Licence |
| 24 | OpenStreetMap copyright page | https://www.openstreetmap.org/copyright | 2026-12-05 | ODbL, attribution |
| 25 | OSMF attribution guidelines | https://osmfoundation.org/wiki/Licence/Attribution_Guidelines | 2026-12-05 | Attribution on an interactive map |
| 26 | OSMF Nominatim usage policy | https://operations.osmfoundation.org/policies/nominatim/ | 2026-12-05 | Rules of the public Nominatim |
| 27 | Nominatim repository | https://github.com/osm-search/Nominatim | 2026-12-05 | Licence |
| 28 | Photon repository | https://github.com/komoot/photon | 2026-12-05 | Licence, readme: reverse geocoding, data dumps |
| 29 | Pelias repositories | https://github.com/pelias/pelias and https://github.com/pelias/api | 2026-12-05 | Licences, readme: data sources, reverse geocoding |
| 30 | Google Maps Help: Manage your Timeline | https://support.google.com/maps/answer/6258979 | 2026-12-05 | Timeline on the device (fact only); details in the History record |
| 31 | Arc Timeline page | https://www.bigpaua.com/arcapp/ | 2026-12-05 | What Arc Timeline records, storage, export, paid |
| 32 | LocoKit and LocoKit2 repositories | https://github.com/sobri909/LocoKit and https://github.com/sobri909/LocoKit2 | 2026-12-05 | Licences |
| 33 | Life Cycle page and App Store listing | https://www.northcube.com/lifecycle/ and https://apps.apple.com/us/app/life-cycle-track-your-time/id1064955217 | 2026-12-05 | What Life Cycle records, free with paid Premium |
| 34 | REVER home page | https://www.rever.co/ | 2026-12-05 | Ride recording, free with a paid Pro plan |

## 3. Facts

### 3.1 What the engine already reads (E0-5, from the plan)

- The plan (E0-5, R-145) names the order of location providers: Dawarich, then OwnTracks, then the Anima phone apps. All go through one ingestion contract.
- The hub has an OwnTracks path, `POST /locations/v1/owntracks`, with ingest tokens. Its live check is HT-040.
- The hub pulls points from a Dawarich account with an API key of that account (OD-E24, R-261). Its live check is HT-063.
- Plain `http` to a Dawarich server is possible only when each address of the host is private or a VPN address (OD-E26).
- `deploy/owntracks/` holds a Recorder in HTTP mode behind nginx, which copies each post to the hub (E0-5 T6).
- The plan names no Overland path in E0-5. Section 4.1 and XP-01 name "OwnTracks or Overland".

### 3.2 Licences read

All licences were read on 2026-12-05 with `gh api repos/OWNER/REPO/license`.

| Repository | SPDX (GitHub API) | Title line of the licence file |
| --- | --- | --- |
| Freika/dawarich | `AGPL-3.0` | "GNU AFFERO GENERAL PUBLIC LICENSE" |
| owntracks/ios | `NOASSERTION` | "MIT License" |
| owntracks/android | `EPL-1.0` | "Eclipse Public License - v 1.0" |
| owntracks/recorder | `NOASSERTION` | "OwnTracks Recorder". The text below names the GNU General Public License, version 2 or a later version. |
| aaronpk/Overland-iOS | `Apache-2.0` | "Apache License" |
| traccar/traccar | `Apache-2.0` | "Apache License" |
| traccar/traccar-client | `Apache-2.0` | "Apache License" |
| mendhak/gpslogger | `NOASSERTION` | "The GNU General Public License, Version 2, June 1991 (GPLv2)" |
| protomaps/PMTiles | `NOASSERTION` | "The below license (BSD-3) applies to the reference implementations in this repository." The file says that the specification is public domain or CC0. `js/package.json` gives `BSD-3-Clause`. |
| protomaps/basemaps | `NOASSERTION` | "# Code Licenses and Attribution". The next heading is "The BSD 3-Clause License (BSD-3-Clause)". The file gives CC0 for the visual design. |
| hyperknot/openfreemap | `NOASSERTION` | "## Licenses". The next line names MIT for the project. |
| maplibre/maplibre-gl-js | `NOASSERTION` | "Copyright (c) 2023, MapLibre contributors". `package.json` gives `BSD-3-Clause`. |
| Leaflet/Leaflet | `BSD-2-Clause` | "BSD 2-Clause License" |
| osm-search/Nominatim | `GPL-3.0` | "GNU GENERAL PUBLIC LICENSE" |
| komoot/photon | `Apache-2.0` | "Apache License" |
| pelias/pelias | `MIT` | "The MIT License (MIT)" |
| pelias/api | `MIT` | "The MIT License (MIT)" |
| sobri909/LocoKit | `LGPL-3.0` | "GNU LESSER GENERAL PUBLIC LICENSE" |
| sobri909/LocoKit2 | `MPL-2.0` | "Mozilla Public License Version 2.0" |

The data of OpenStreetMap has its own licence: the Open Data Commons Open Database License (ODbL) (row 24).

### 3.3 Location intake: OwnTracks

- HTTP mode: the app sends each JSON payload in a POST with `Content-Type: application/json` (row 9).
- The app uses HTTP Basic authentication. The booklet strongly recommends TLS (row 9).
- The app can send `X-Limit-U` (user) and `X-Limit-D` (device) headers. The Recorder needs both (row 9).
- The app does not poll. A 2xx reply is a success. When the server is not available, the app queues the payload (row 9).
- A reply is normally an empty JSON array. It can hold objects of type `location`, `cmd`, `card` or `transition` (row 9).
- A `location` payload needs `lat`, `lon` and `tst`. In HTTP mode it also needs `tid` (row 10).
- `tst` is the time of the fix in epoch seconds. `acc` is the accuracy in metres. `vel` is km/h (row 10).
- `created_at` is the time when the app made the message, if it is different from `tst` (row 10). Compare TML-009.
- `t` gives the trigger of the report, for example a manual publish or a timer in move mode. `m` gives the monitoring mode on iOS (row 10).
- The Recorder takes HTTP posts at `/pub`, with the user and the device as parameters or headers (row 8).

### 3.4 Location intake: Overland

- The app sends a POST with `Content-Type: application/json` and a `locations` array of GeoJSON Point features (row 12).
- The default batch is 200 points. The app keeps points when the phone is offline and sends them later (rows 11 and 12).
- Each point has `timestamp` in ISO 8601 with an offset, `horizontal_accuracy`, `speed`, `motion`, `battery_level`, `device_id` and `wifi` (row 12).
- When a trip is active, the body also holds `trip` with its mode, start and distance (row 12).
- An access token goes in the `Authorization: Bearer` header (row 12).
- The server replies with JSON that holds `"result": "ok"`. With any other reply the app keeps the batch and tries again. A setting on the phone can accept any 2xx reply (row 12).
- The server reply can also change the settings of the app (row 12).

### 3.5 Location intake: Dawarich

- `GET /api/v1/points` returns points in pages. Its parameters are `start_at`, `end_at`, `page`, `per_page` and `order` (row 3, swagger).
- The swagger file gives two ways to send the key: the `api_key` query parameter or a bearer token (row 3).
- Dawarich takes posts from phone apps at `/api/v1/owntracks/points`, `/api/v1/overland/batches` and `/api/v1/traccar/points` (row 3, routes).
- `app/models/import.rb` lists 17 import sources (row 3):
  - Google: semantic history, records, phone takeout, Google Photos.
  - Files: OwnTracks, GPX, GeoJSON, KML, CSV, TCX, FIT.
  - Services and archives: Immich, Photoprism, Polarsteps, Swarm, mobile photo library, user data archive.
- Each import starts a reverse geocoding run for each imported point (row 5).
- A GPX waypoint becomes a place, not a point. A GPX planned route is ignored (row 5).
- By default, Dawarich breaks a route line at 30 minutes or 500 metres between points (`minutes_between_routes`, `meters_between_routes`, row 3). Compare MAP-002 (20 minutes, a change of source or device, or 400 km/h).
- Dawarich has its own vector tile endpoints for points and tracks (`/api/v1/tiles/...`, row 3).
- Self-hosting is free. Dawarich Cloud is paid (row 4).

### 3.6 Location intake: Traccar and GPSLogger

- Traccar is a GPS tracking server. Its readme says that it reads more than 200 GPS protocols (row 13).
- Traccar Client is a phone app that sends the position to an own Traccar server (row 13).
- Traccar self-hosting is free. Managed hosting is paid (rows 13 and 14).
- GPSLogger is an Android app. It logs to GPX, KML, CSV, NMEA and a custom URL (row 15).

### 3.7 Map tiles

OpenStreetMap tile server (row 16):

- The policy forbids bulk download and prefetch. Only the tiles in view and a small look-ahead are permitted.
- Offline use is not permitted on this server.
- The application sends a distinct User-Agent. A web page sends a valid Referer.
- The application keeps tiles in a cache and obeys the cache headers. Without those headers, it keeps a tile for 7 days at least.
- The service has no guarantee. The OSMF can block heavy use with no notice and can change the policy at any time.

Protomaps and PMTiles (rows 17 to 19):

- PMTiles is a single-file archive of tiles. A client reads it with HTTP range requests.
- The Protomaps basemap is one large PMTiles archive made from OpenStreetMap data.
- Protomaps builds the basemap each day. The build store keeps the builds of the last week and the last build of each patch version.
- The page asks users not to link to the builds directly. It says to copy the file to their own storage.
- `pmtiles extract` takes a region from the planet file. `--maxzoom` limits the detail. Each more zoom level makes the file about two times larger.
- The basemap is an ODbL Produced Work of OpenStreetMap. Attribution to OpenStreetMap is required.

OpenFreeMap (rows 20 and 21):

- The public instance is free. It has no registration, no API key and no cookies, and no limit on map views.
- An offline download is limited to 3,000 tiles and 50 MB, with 4 parallel requests at most and a distinct User-Agent.
- OpenFreeMap publishes a full planet each week, also as a PMTiles file. Self-hosting is possible.
- The terms give the service as it is, with no promise of uptime. The site can close at any time.
- The terms say that a CDN (Cloudflare) can process the requests.

Map libraries (rows 22 and 23):

- MapLibre GL JS draws vector tiles in the browser. The PMTiles readme says that demos need MapLibre GL JS 1.15 or later.
- Leaflet draws interactive maps. The PMTiles readme gives examples for Leaflet and MapLibre GL JS.

### 3.8 OpenStreetMap data licence and attribution

- The data is under the ODbL (row 24).
- The credit names OpenStreetMap and says that the data is under the ODbL. "© OpenStreetMap contributors" is still accepted (row 25).
- The credit is in a corner of the map, normally the lower right, or next to the map (row 25).
- The credit can collapse after a close action, after the first pan or zoom, or after five seconds. The licence text then stays easy to find, for example behind an "(i)" button (row 25).
- A link to openstreetmap.org/copyright is expected, normally on the word OpenStreetMap (row 25).
- The OSMF board adopted the guidelines on 25 June 2021 (row 25).

### 3.9 Reverse geocoding

Nominatim, public service of the OSMF (row 26):

- One request each second at most. A script that runs longer than a day, or runs at intervals, is limited to 4 requests each minute.
- Each request names the application in a User-Agent or a Referer.
- The client keeps results in a cache. Repeated equal queries can cause a block.
- Large bulk geocoding is not welcome. Autocomplete is forbidden.
- For larger needs, the policy names an own Nominatim instance.

Self-hosted geocoders:

- Nominatim is the software of the OSMF service (row 27).
- Photon is a geocoder for OpenStreetMap data. It does reverse geocoding. It runs on OpenSearch (row 28).
- Photon can import from Nominatim, or start from a prepared database dump. The readme names dumps for the world and for some countries on a GraphHopper download server (row 28).
- Pelias is a geocoder on Elasticsearch 7 or 8. It imports OpenStreetMap, OpenAddresses, Who's on First and Geonames. It has a point-in-polygon service for reverse geocoding (row 29).

A model for MAP-005 (row 8):

- The OwnTracks Recorder computes a geohash of each fix and cuts it to a set precision. It sends a lookup only for a geohash that is not in its cache.
- At the default precision 7, the fixes in an area of about 150 square metres share one address.

### 3.10 Google Maps Timeline export (fact only)

Google is not a supplier option. The facts about the on-device export, its menu paths and its file names are in the History record, [history.md](history.md) Section 3.5. For Map, one more fact applies: Timelinize says that the on-device file does not name its source device.

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Dawarich | SPDX `AGPL-3.0` (read 2026-12-05). Self-host free; Dawarich Cloud paid | Phone apps (its own, OwnTracks, Overland, GPSLogger, PhoneTrack, Home Assistant), imports, Immich and Photoprism | Layers for heatmap, points, lines and "fog of war". Visits suggested for the operator to confirm. Places with a visit radius. Route breaks at 30 minutes or 500 metres. |
| Google Maps Timeline | Free; needs an account. Fact only, not an option | Location on each signed-in phone, kept on the device | Timeline is not available on a computer. Data stays on the device unless the person turns on a backup. |
| Arc Timeline | Paid | Background location and motion on the iPhone, Apple Health, photos of the day | Data on the phone with no account. Export as JSON or GPX. The person corrects a place or a travel mode and the app learns. Its recording frameworks LocoKit and LocoKit2 are open source (Section 3.2). |
| Life Cycle | Free; Premium paid | Cell tower and Wi-Fi locations, not background GPS. Apple Health | Time in slices by place and activity, as a ring, by day, week, month and year. Places without GPS. |
| REVER | Free; Pro paid | GPS recording of motorcycle rides on the phone | A ride is a route with its own record. Recording works with no mobile signal. |

## 5. Risks

- A tile request that leaves the network. MAP-001 forbids it. A MapLibre style can name other files, for example fonts and icon sprites. If the style points to a public server, a request leaves the network.
- Size of the tile file. Each zoom level makes a PMTiles extract about two times larger. A planet file with full detail is large (size Not verified).
- A daily build is kept for a week only. Protomaps asks for a copy, not a direct link. The hub keeps its own copy.
- Attribution. Tiles that the hub serves still hold ODbL data. The OSM credit stays on the map.
- Raw fixes to a geocoder outside Anima. MAP-005 sends only place centres. Dawarich reverse geocodes each imported point. If the operator's Dawarich uses a public geocoder, its raw points leave the network from Dawarich, not from the hub.
- Key in the address. The Dawarich API accepts `api_key` as a query parameter. A query parameter can go into proxy logs. The bearer form keeps the key out of the address.
- Overland path. Section 4.1 and XP-01 name Overland, but the engine has no Overland path. Overland needs a specific reply, or it sends the same batch again.
- Time fields. OwnTracks gives seconds and Overland gives an ISO 8601 text with an offset. TML-008 stores one count in microseconds. `created_at` of OwnTracks is not the event time (TML-009).
- A Google file with no device. MAP-002 breaks a trail at a change of device. The on-device export does not name the device.
- Geocoder data. Photon starts from a large database dump on a download server, or from a Nominatim import. Both are large (size Not verified). The download is a step for the operator.
- Licences. Dawarich is `AGPL-3.0`, Nominatim is `GPL-3.0`, the OwnTracks Recorder names the GPL, and Photon is `Apache-2.0`. This record does not judge what each licence means for Anima.

## 6. Open decisions

No open row of Section 7 names this extension.

Questions for the launch brief (ENG-012):

1. Which phone app does the operator use today: OwnTracks, Overland, the Dawarich app, or none (EXT-000)? Is an Overland path a part of XP-01?
2. The "Done when" of XP-01 names an OwnTracks or Overland fix. Does a point that the hub pulls from Dawarich count?
3. Which area and which highest zoom level does the hub's PMTiles file cover? Who gets a new file, and how often?
4. Does the hub also serve the fonts and icon sprites of the map style, so that no map request leaves the network (MAP-001)?
5. Where and in which form does the map show the OpenStreetMap credit (ODbL)?
6. MAP-005 names Photon or Nominatim. Which one, for which area, and from which data: a Photon dump or an import of an OpenStreetMap extract?
7. Does the hub keep a cache of place names by a cell, as the OwnTracks Recorder does with a geohash? Or does it look up only place centres, as MAP-005 says?
8. Does MAP-002 measure the 20-minute gap on the event time of a point, also for points that arrive late in a batch?
9. Which device does the hub record for a fix from a Google on-device export, which names no device?
10. Dawarich breaks lines at 30 minutes or 500 metres by default. Does the hub keep MAP-002 for Dawarich points, or follow the line breaks of the source?
11. Strava gives a start time and a time stream in seconds. Does the hub make fixes from the start time plus each stream value?

## 7. Not verified

- That LocoKit and LocoKit2 are the recording frameworks of Arc Timeline. The repositories belong to the same author, but no Arc page read in this pass names them.
- That the free tier of REVER records rides. The home page promotes a trial of REVER Pro and does not describe the free tier.
- That the Strava time stream counts seconds from the start of the activity. The reference says only that the values are in seconds.
- Which geocoder a default Dawarich installation uses for its reverse geocoding.
- That `preferred_map_layer` `OpenStreetMap` in the Dawarich defaults loads tiles from `tile.openstreetmap.org`.
- The size of a planet PMTiles file, of a Photon dump and of a Nominatim import.
- That a default MapLibre style of Protomaps or OpenFreeMap loads fonts and sprites from a public server.
- The Life Cycle home page does not say what the app tracks. The facts come from the App Store listing, not from the page of the developer.

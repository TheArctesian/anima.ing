# Record: research pass for Health (XP-08), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-08 Health: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.9 and Section 4.9.1; work item [XP-08](../../work-items/extensions/XP-08.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.9, Section 4.9.1 and Section 7 (no open row; OD-E7 was decided by the operator on 2026-12-04) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes. This record is the research pass for Health (XP-08). It covers the OAuth sources (Strava, WHOOP, Oura), the Garmin bridge and the official Garmin programs. It also covers the Apple Health export and Health Records, InBody, FHIR patient access, and competitors. Anima does not diagnose (HLT-006). This record makes no medical claim.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- GitHub repositories were read with `gh api` (repository, licence, readme, releases, issues and single files). No repository was cloned.
- Terms of service are paraphrased. A paraphrase is not a reading of what the terms permit for Anima.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan, Sections 4.9, 4.9.1 and row OD-E7 of Section 7 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | HLT-001 to HLT-007, GAR-001 to GAR-010, the claims checked in Section 3.10 |
| 2 | Work item XP-08 | [XP-08.md](../../work-items/extensions/XP-08.md) | 2026-12-05 | Owned paths, "Done when", accounts and keys |
| 3 | python-garminconnect repository | https://github.com/cyberjunky/python-garminconnect | 2026-12-05 | Licence, releases, `pyproject.toml`, readme, `CHANGELOG.md`, `garminconnect/api/base.py`, `garminconnect/client/*.py` |
| 4 | python-garminconnect issues | https://github.com/cyberjunky/python-garminconnect/issues | 2026-12-05 | Open items, issues opened since 2026-06-01, issue #476 and its comments |
| 5 | Garmin Connect Personal API client (Garmin) | https://github.com/garmin/connect-personal-api-python | 2026-12-05 | Licence, releases, readme, the endpoint list |
| 6 | Garmin Connect Developer Program overview | https://developer.garmin.com/gc-developer-program/overview/ | 2026-12-05 | The Personal, Business Starter and Business Enterprise levels |
| 7 | Garmin Personal API page | https://developer.garmin.com/gc-developer-program/personal/personal-api | 2026-12-05 | Key creation and the token exchange |
| 8 | Garmin Personal API FAQ | https://developer.garmin.com/gc-developer-program/personal/personal-faq/ | 2026-12-05 | Who it is for, key expiry, token life, no refresh token |
| 9 | Garmin program FAQ (business) | https://developer.garmin.com/gc-developer-program/enterprise/program-faq/ | 2026-12-05 | Who can apply, the request form |
| 10 | Garmin Health API page (business) | https://developer.garmin.com/gc-developer-program/enterprise/health-api/ | 2026-12-05 | Data, delivery, enterprise-only features |
| 11 | Open Wearables blog: Garmin program reopened | https://openwearables.io/blog/garmin-connect-developer-program-reopened.md | 2026-12-05 | Secondary source: the date of the reopening, Starter limits |
| 12 | Strava API Agreement | https://www.strava.com/legal/api | 2026-12-05 | Effective date, display rule, deletion on termination |
| 13 | Strava API Policy | https://www.strava.com/legal/api_policy | 2026-12-05 | AI rule, cache limit, capacity tiers, subscription rule |
| 14 | Strava rate limits | https://developers.strava.com/docs/rate-limits/ | 2026-12-05 | Default limits, Single Player Mode, the upgrade to 10 athletes |
| 15 | Strava getting started | https://developers.strava.com/docs/getting-started/ | 2026-12-05 | App registration, token life, webhooks |
| 16 | WHOOP getting started | https://developer.whoop.com/docs/developing/getting-started | 2026-12-05 | Developer Dashboard, five apps for each account |
| 17 | WHOOP OAuth | https://developer.whoop.com/docs/developing/oauth | 2026-12-05 | `offline` scope, refresh token rotation |
| 18 | WHOOP rate limiting | https://developer.whoop.com/docs/developing/rate-limiting | 2026-12-05 | Default limits |
| 19 | WHOOP webhooks | https://developer.whoop.com/docs/developing/webhooks | 2026-12-05 | Event types, signature, retries |
| 20 | WHOOP app approval | https://developer.whoop.com/docs/developing/app-approval | 2026-12-05 | Sandbox tier, member limits |
| 21 | WHOOP API reference | https://developer.whoop.com/api | 2026-12-05 | Scopes and v2 endpoints |
| 22 | WHOOP API Terms of Use | https://developer.whoop.com/api-terms-of-use/ | 2026-12-05 | Effective date, storage rule, AI rule |
| 23 | Oura authentication | https://cloud.ouraring.com/docs/authentication | 2026-12-05 | OAuth flows, scopes, refresh tokens |
| 24 | Oura OpenAPI 1.43 (linked from the v2 documentation page) | https://cloud.ouraring.com/v2/static/json/openapi-1.43.json | 2026-12-05 | Data access, retired personal access tokens, rate limit layers, webhooks, data types |
| 25 | Oura support: The Oura API | https://support.ouraring.com/hc/en-us/articles/4415266939155-The-Oura-API | 2026-12-05 | Membership rule, data export from the Membership Hub |
| 26 | Oura API and MCP Agreement | https://cloud.ouraring.com/legal/api-agreement | 2026-12-05 | Effective date, storage rule, AI rule, deletion rule |
| 27 | Apple iPhone User Guide: share your health data | https://support.apple.com/guide/iphone/share-your-health-data-iph5ede58c3d/ios | 2026-12-05 | "Export All Health Data" steps, XML format |
| 28 | Apple HealthKit documentation | https://developer.apple.com/documentation/healthkit/accessing-health-records | 2026-12-05 | Health Records as FHIR, `HKClinicalRecord`, `HKFHIRVersion` (read as the JSON data of the documentation pages) |
| 29 | DuckDB community extension `healthkit_export` | https://duckdb.org/community_extensions/extensions/healthkit_export | 2026-12-05 | Secondary source: the parts of `export.zip` that a parser reads |
| 30 | LookinBody guide FAQ | https://lookinbody.gitbook.io/guide/en/faq | 2026-12-05 | Members see results in the InBody app |
| 31 | LookinBody Web FAQ: export data as Excel | https://lbwebfaq.inbodyusa.com/support/solutions/articles/69000815297-export-data-as-excel-from-lookinbody-web | 2026-12-05 | The export path of LookinBody Web |
| 32 | InBody app on the App Store | https://apps.apple.com/us/app/inbody/id884923678 | 2026-12-05 | Apple Health sync of steps and body composition |
| 33 | CMS Interoperability and Patient Access final rule (CMS-9115-F) | https://www.cms.gov/priorities/burden-reduction/overview/interoperability/policies-regulations/cms-interoperability-patient-access-final-rule-cms-9115-f | 2026-12-05 | The payers that the rule names |
| 34 | CMS Blue Button 2.0 | https://bluebutton.cms.gov/ and https://bluebutton.cms.gov/api-documentation/ | 2026-12-05 | Medicare claims API, FHIR R4, sandbox and production access |
| 35 | ASTP/ONC test method (g)(10) | https://www.healthit.gov/test-method/standardized-api-patient-and-population-services | 2026-12-05 | FHIR version and implementation guides of certified EHR APIs (first 100,000 characters read) |
| 36 | HL7 FHIR Bulk Data Access | https://hl7.org/fhir/uv/bulkdata/export.html | 2026-12-05 | Version 3.0.0 only; the page text read gave no file format |
| 37 | HL7 FHIR R4 Bundle | https://hl7.org/fhir/R4/bundle.html | 2026-12-05 | `Bundle.type` values (first 100,000 characters read) |
| 38 | Fasten OnPrem repository | https://github.com/fastenhealth/fasten-onprem | 2026-12-05 | Licence, archive state, readme |
| 39 | Gadgetbridge repository (Codeberg) and its archived GitHub mirror | https://codeberg.org/Freeyourgadget/Gadgetbridge | 2026-12-05 | Licence file, releases, the move to Codeberg |
| 40 | Gadgetbridge: Garmin devices | https://gadgetbridge.org/basics/topics/garmin/ | 2026-12-05 | Bluetooth pairing, data read, FIT files |
| 41 | GarminDB repository | https://github.com/tcgoetz/GarminDB | 2026-12-05 | Licence, readme, `requirements.txt`, releases |
| 42 | Open Wearables repository | https://github.com/the-momentum/open-wearables | 2026-12-05 | Licence, readme, releases |
| 43 | intervals.icu integrations | https://www.intervals.icu/integrations/ | 2026-12-05 | List of connections, public API |
| 44 | Exist home page | https://exist.io/ | 2026-12-05 | Connections, paid with a trial, public API |
| 45 | Bevel home page | https://www.bevel.health/ | 2026-12-05 | Integrations, iOS only, AI coach |

Not read:

- https://cloud.ouraring.com/v2/docs: the page is a script shell with no text for an automatic reader. Row 24 is the specification that the page loads.
- https://developer.garmin.com/gc-developer-program/program-faq and `/health-api`: HTTP 404 at these addresses. Rows 9 and 10 are the pages at the `enterprise/` addresses.
- The Terms and Conditions of the Garmin Personal API: Garmin Connect shows them only at key creation, after sign-in.
- The support article "How Do I Export Data Out of Garmin Connect?" (https://support.garmin.com/en-US/?faq=W1TvTPW8JZ6LfJSfK512Q8): only a search result summary was read.

## 3. Facts

### 3.1 Strava

| Item | Fact | Row |
| --- | --- | --- |
| Agreement | The Strava API Agreement and the Strava API Policy are effective from 2026-06-01. The Agreement includes the Policy by reference. | 12, 13 |
| Display | The data of a user shows only to that user. Data of other users does not show, also when it is public on Strava. | 12, 13 |
| AI | Policy §5.3: no use of Strava data, or data derived from it, to develop, train, fine-tune, evaluate or operate an AI application. The rule names embeddings, retrieval-augmented generation and model context. | 13 |
| AI exception | Policy §3.5: the Strava MCP server is the only authorized interface for agents. Subscribers can use it with their own data for personal purposes. | 13 |
| Cache | Policy §6.2: a cache of Strava data holds data for seven days or less. A resource that Strava removes leaves the cache at once. | 13 |
| Index | Policy §5.5: no Strava data in a persistent index, for example a vector store or a search index. | 13 |
| Deletion | Policy §6.3: a deletion on Strava shows in the application within 48 hours. A deletion request, a revocation or an account deletion starts a permanent deletion within 30 days. | 13 |
| Combination | Policy §5.4: no combination of Strava data with other customer data, for analytics or for another purpose. | 13 |
| Credentials | Policy §5.16: no shared API tokens, no pass-through proxy, no reuse of credentials across servers, services, applications or end users. | 13 |
| Garmin data | Policy §4.4: Garmin-sourced data on Strava shows with a Garmin attribution. | 13 |
| Registration | An application needs a Strava account and an active Strava subscription (paid). The developer creates it at `strava.com/settings/api`. | 15 |
| Subscription rule | Policy §3.3: a Standard Tier application keeps an active subscription, held by the developer or by named end users. | 13 |
| Capacity | A new application is in "Single Player Mode": one athlete, the developer only. The settings dashboard upgrades it to 10 athletes. More than 10 athletes needs a review by Strava. | 14, 15 |
| Rate limits | Default: 200 requests each 15 minutes and 2,000 each day overall. Read requests: 100 each 15 minutes and 1,000 each day. | 14 |
| Rate limits, 10 athletes | 400 each 15 minutes and 4,000 each day overall. Read requests: 200 each 15 minutes and 2,000 each day. | 14 |
| Over the limit | HTTP 429. A request over the 15-minute limit also counts against the daily limit. | 14 |
| Tokens | The access token expires after about 6 hours. A refresh token gets a new one. | 15 |
| Webhooks | Strava recommends webhooks for deauthorization events, activity updates and changes between public and private. | 15 |

### 3.2 WHOOP

| Item | Fact | Row |
| --- | --- | --- |
| Registration | The Developer Dashboard signs in with a WHOOP account. An app needs a Team. One account has a maximum of five apps. | 16 |
| Member limit | A new app is on the Sandbox tier: up to 10 WHOOP members connect. A higher tier needs a request and a manual review. | 20 |
| Scopes | `read:recovery`, `read:cycles`, `read:workout`, `read:sleep`, `read:profile`, `read:body_measurement`, and `offline` for a refresh token. | 17, 21 |
| Data | v2 endpoints for cycle (day strain), recovery, sleep, workout, basic profile and body measurement (height, weight, maximum heart rate). | 21 |
| Tokens | The access token lives one hour in the sample. Each refresh returns a new refresh token and ends the old one. Two refreshes at the same time: only the first succeeds. | 17 |
| Rate limits | 100 requests each minute and 10,000 each day. Headers report the limits. HTTP 429 when over. A request in the dashboard can raise them. | 18 |
| Webhooks | v2 only. Six events: updated and deleted, for workout, sleep and recovery. Cycles and body measurements have no webhook. | 19 |
| Webhook content | The body has the user ID, the object ID, the event type and a trace ID. It has no health data. | 19 |
| Webhook signature | HMAC-SHA256 of the timestamp header plus the raw body, with the client secret, in base64. | 19 |
| Webhook retries | Five retries in about one hour. WHOOP recommends a periodic reconciliation through the API. | 19 |
| Terms | The WHOOP API Terms of Use are effective from 2026-10-06. | 22 |
| Terms: storage | No databases or permanent copies of WHOOP data. A cached copy lives no longer than the cache header permits. Encryption at rest and in transit. | 22 |
| Terms: AI | No use of the APIs or WHOOP data to create, develop, test, train, fine-tune or improve an AI model, application or system. | 22 |
| Terms: display | No display to other users or third parties without the explicit opt-in consent of the owner of the data. | 22 |

### 3.3 Oura

| Item | Fact | Row |
| --- | --- | --- |
| API | Oura API v2 is the only API. The V1 API is sunset. All v2 user collection paths are read-only (GET). | 24 |
| Personal access tokens | Oura deprecated them in December 2025. They are no longer available. The authentication page lists them as "[Deprecated]". | 23, 24 |
| Applications | Data access needs a registered API Application and OAuth2. An application has a limit of 10 users before approval by Oura. | 24 |
| Membership | Gen3 and later rings need an active Oura Membership (paid) for API data. The API returns HTTP 403 when the subscription has expired. | 24, 25 |
| Scopes | `email`, `personal`, `daily`, `heartrate`, `workout`, `tag`, `session`, `spo2`. | 23 |
| Tokens | A refresh token works one time. Each exchange returns a new refresh token. The client-side flow has no refresh token. | 23 |
| Data types | Daily activity, daily readiness, daily sleep, sleep periods, sleep time, heart rate, workout, session, tags, daily SpO2, daily stress, daily resilience, cardiovascular age, VO2 max, rest mode, ring configuration and battery. | 24 |
| Rate limits | Two layers: one for each access token and one for each application. The specification gives no numbers. A 429 response has `Retry-After` and `X-RateLimit-*` headers. | 24 |
| User-Agent | Each request sends a `User-Agent` header. A request without one can be refused. | 24 |
| Webhooks | Subscription routes under `/v2/webhook/subscription`, with a renewal route. Operations: create, update, delete. A GET challenge verifies the endpoint. Oura sends a notification about 30 seconds after the app syncs. | 24 |
| Export | A member can download data files from the Membership Hub without the API. | 25 |
| Agreement | The Oura API and MCP Agreement is effective from 2026-06-08. | 26 |
| Agreement: storage | API data stays only as long as strictly necessary. An aggregator stores or caches no user data. | 26 |
| Agreement: AI | No training or fine-tuning of an AI model with Oura data. Section 4(d): Oura data goes to a large language model only through the Oura MCP server, not through the API. | 26 |
| Agreement: deletion | A deletion request is complete within 72 hours. | 26 |

### 3.4 Garmin: the library python-garminconnect

| Item | Fact | Row |
| --- | --- | --- |
| Licence | `MIT`, "MIT License" (read 2026-12-05). | 3 |
| Latest release | 0.3.21, published 2026-11-28. Ten releases from 0.3.12 (2026-08-22) to 0.3.21. | 3 |
| Python | `requires-python=">=3.12"`. The classifiers name Python 3.12, 3.13 and 3.14. | 3 |
| Dependencies | `curl_cffi`, `requests`, `ua-generator`. There is no `garth`. | 3 |
| garth | The readme says that the library has not used `garth` since 0.3.0. Tokens from `garth` cannot be converted. | 3 |
| Login | The readme says that the login uses the mobile SSO flow of the Garmin Connect apps, with the iOS client ID. It exchanges the service ticket for DI OAuth access and refresh tokens at `diauth.garmin.com`. | 3 |
| Login strategies | `client/sso.py` tries five strategies in order: mobile iOS with `curl_cffi`, mobile iOS with `requests`, the SSO embed widget, and the web portal with and without `curl_cffi`. | 3 |
| TLS imitation | The `curl_cffi` strategies rotate TLS fingerprints. The web portal strategy waits 10 to 20 seconds. The code names this a delay against a web application firewall. | 3 |
| `return_on_mfa` | It exists. With it, `login()` returns `("needs_mfa", client_state)`. `client_state` is JSON-serializable. | 3 |
| `resume_login` | `resume_login(client_state, mfa_code)` exists. Since 0.3.20 a new `Garmin` instance, also in another process, can finish the login. | 3 |
| `client_state` | It contains Garmin session cookies. The readme says to keep it as securely as a password and to delete it after the login. | 3 |
| Tokens without a file (GAR-002) | `login(tokenstore=...)` accepts a JSON string and loads it with `client.loads()`. `client.dumps()` returns the tokens as a JSON string. With a JSON string the library writes no token file. | 3 |
| Refreshed tokens | Before each request the library refreshes the DI token when it is near expiry. It writes the new token to a file only when a file path is set. Without a path, `client.dumps()` after the request gives the new tokens. | 3 |
| Token content | `di_token`, `di_refresh_token`, `di_client_id`. The readme says that the refresh token gives persistent account access. | 3 |
| Stale tokens (GAR-007) | When the API refuses loaded tokens, and the `Garmin` object holds a user name and password, `login()` runs a new password login. Without a password it raises an error. | 3 |
| Revocation (GAR-009) | `logout()` clears only local state. It does not revoke a token at Garmin. | 3 |
| Write functions (GAR-003) | The library has upload, edit and delete functions. Release 0.3.21 added more, for example `set_sleep_window` and `upload_activity_image`. | 3 |
| Open issues | 0 open issues on 2026-12-05. The 13 open items are pull requests. | 4 |
| Recent login issues | Of 24 issues opened since 2026-06-01, 9 have a title about login, tokens, MFA, HTTP 401, 403 or 429. All 9 are closed. | 4 |
| Example titles | #453 "0.3.17 mobile+requests: first SSO request returns 429 without Retry-After" (2026-10-07). #444: a valid DI token got HTTP 403 with plain `requests` (2026-09-28). | 4 |
| Login breaks in 2026 | The 0.3.20 changelog (2026-10-23): from April 2026 the mobile strategy got HTTP 429 on each login, until that fix. Garmin started to answer blocked widget logins with HTTP 427. | 3 |
| Token break in 2026 | Issue #369 (2026-06-02): the API refused tokens with 401 "Token is not active" from about 2026-06-01. | 4 |

### 3.5 Garmin: the official programs

| Item | Fact | Row |
| --- | --- | --- |
| Levels | Three levels: Personal, Business Starter and Business Enterprise. | 6 |
| Personal API | Access to the person's own Garmin Connect data: activity data (JSON and FIT), health data (JSON) and women's health data (JSON). Pull only. | 6 |
| Personal: who | Individual users, for their own data. The FAQ says it is "not intended for commercial applications serving multiple end users". | 8 |
| Personal: key | The person creates a key on Garmin Connect Web and accepts the Terms and Conditions. The key shows one time. Expiry: 30, 90 or 180 days, or one year. | 7, 8 |
| Personal: tokens | The key is exchanged for an access token. A token lives 24 hours, or less if the key expires first. There is no refresh token. | 7, 8 |
| Personal: revoke | Deletion of the key on Garmin Connect Web stops the key and its tokens. | 8 |
| Personal: limits | The pages give no rate limit and no history limit. | 6, 7, 8 |
| Personal: data | The official client wraps 26 endpoints. They include sleep, HRV, Body Battery, stress, heart rate, steps, SpO2, VO2 max, weight measurements, activity search, activity details and activity file download (ZIP). | 5 |
| Official client | `garmin/connect-personal-api-python`: `Apache-2.0`, "Apache License" (read 2026-12-05). v1.0.0 on 2026-10-21, v1.1.0 on 2026-11-20. Python 3.12 or later. | 5 |
| Library view | In issue #476 the maintainer of python-garminconnect closed the request to change to the Personal API. He wrote that it has about 35 data points against more than 300. | 4 |
| Business Starter | Activity, Courses, Health, Training and Women's Health APIs. Push only, no history, limited user capacity. Access by a request form. | 6, 9 |
| Business: who | The program FAQ names organizations "from individual developers and startups" to large companies. The Health API page places the Health API under Business. | 9, 10 |
| Business Enterprise | Push or ping/pull, history of one month or more, unlimited users, support. Some Health API features are Enterprise only. | 6, 10 |
| Reopening | Open Wearables reports that Garmin reopened the program on 2026-10-21, after it was closed to new applications for most of the year. Not verified on a Garmin page. | 11 |

### 3.6 Garmin: the export fallback

- Garmin Connect has an account data export (Export Your Data). Only a search summary of the Garmin support article was read. Not verified.
- A forum report says that the export is a ZIP with JSON files and the original FIT files under `DI_CONNECT`. Not verified.
- A comment in issue #476 links a blog post. The post says that the API gives a rewritten FIT file and the manual exports give the original file. Not verified.

### 3.7 Apple Health export and Health Records

| Item | Fact | Row |
| --- | --- | --- |
| Export path | Health app, Summary, profile picture, "Export All Health Data". Apple says the export is XML. | 27 |
| `export.zip` | Third-party parsers read `export.zip` or `export.xml`, workout route GPX files and electrocardiogram CSV files. Apple publishes no schema. Not verified on an Apple page. | 29 |
| `export_cda.xml` | Not verified. Community pages give different descriptions of this file. | — |
| Health Records | HealthKit gives FHIR records that the user downloads from supported healthcare institutions. Each record is an `HKClinicalRecord` with a `fhirResource` that holds FHIR JSON. | 28 |
| FHIR versions | `HKFHIRVersion` has `primaryDSTU2()` and `primaryR4()`. | 28 |
| App setup | An app that reads clinical records needs the Clinical Health Records capability and a Health Records usage string. | 28 |
| CDA | HealthKit also has `HKCDADocumentSample` for a Clinical Document Architecture document. | 28 |

### 3.8 InBody

| Item | Fact | Row |
| --- | --- | --- |
| Consumer app | The InBody app syncs steps and body composition to Apple Health. Version notes also name sleep and lean body mass. | 32 |
| Consumer export | The App Store page names no CSV, PDF or e-mail export. A version note says "improved data export functionality" with no format. | 32 |
| LookinBody Web | Setup menu, "Export Data as Excel". One export covers one year or less. The export asks for the login password. | 31 |
| Members | Members see results in the InBody app. A QR code on the result sheet saves a result to the app. The guide names no member export. | 30 |

### 3.9 FHIR patient access and bundle formats

| Item | Fact | Row |
| --- | --- | --- |
| Certified EHR APIs (US) | Criterion (g)(10): FHIR R4.0.1, US Core 6.1.0, SMART App Launch 2.0.0, Bulk Data Access 1.0.0. Newer versions are approved alternatives. | 35 |
| Patient apps | A patient can authorize a third-party app to read the data. Refresh tokens live at least three months. The API has no write functions. | 35 |
| Data set | USCDI v3 is the base. v4 and v5 are approved alternatives. | 35 |
| Payers (US) | CMS-9115-F (2020) names Medicare Advantage, Medicaid, CHIP and QHP issuers on the Federally-facilitated Exchanges. CMS encourages the HL7 FHIR implementation guides. | 33 |
| Medicare | Blue Button 2.0 gives Medicare Part A, B and D claims. v2 and v3 use FHIR R4. OAuth 2.0. A sandbox account first, then production access after approval. | 34 |
| Bundle types | FHIR R4 `Bundle.type`: document, message, transaction, transaction-response, batch, batch-response, history, searchset, collection. | 37 |
| Bulk Data | The current version is 3.0.0 (STU 3) on FHIR R4. | 36 |

### 3.10 The claims of the plan, checked

| Claim in the plan | Result |
| --- | --- |
| Strava: "Rate limit: 100 requests per 15 minutes" (Section 4.9) | Partly. 100 each 15 minutes is the read limit. The overall limit is 200. The daily limits are 1,000 (read) and 2,000. |
| Garmin: the official Health API needs partner approval (Section 4.9, 4.9.1) | Changed. The Health API is a Business API by request form. Since about 2026-10-21 a Personal API gives a person their own data with a key. |
| From 0.3.0 the library uses the mobile SSO flow with OAuth tokens and no `garth` (Section 4.9.1) | Confirmed. The library also falls back to the widget and the web portal flows, with TLS fingerprint rotation. |
| Python 3.12 or later (Section 4.9.1) | Confirmed. |
| Tokens without a file (GAR-002) | Confirmed: a JSON string in, `client.dumps()` out. |
| `return_on_mfa` and `resume_login` (GAR-005) | Confirmed. `client_state` holds session cookies between the two steps. |
| The library cannot revoke a token (GAR-009) | Confirmed. |
| Oura OAuth pull | Confirmed. Personal access tokens are gone. |
| InBody "CSV export upload" | Not verified. No page names a CSV export for a member. LookinBody Web exports Excel. |
| Apple Health `export.zip` upload | Apple confirms an XML export. The ZIP layout is from third-party parsers. |

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Fasten OnPrem (fastenhealth/fasten-onprem) | `GPL-3.0`, "GNU GENERAL PUBLIC LICENSE" (read 2026-12-05). The repository is archived; last push 2026-02-13. | Manual entry or upload of FHIR bundles. The readme says that it does not import from providers directly. | A self-hosted health record works with bundle upload only. The repository is archived since 2026. |
| Gadgetbridge | `AGPL-3.0` on the archived GitHub mirror; the Codeberg `LICENSE` title is "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05). Release 2026.11.1. | Bluetooth from the watch to an Android phone, with no vendor cloud. It reads Garmin activities, sleep, HRV, stress and more, and keeps FIT files. | A path to Garmin data with no Garmin login. It needs an Android phone. |
| GarminDB (tcgoetz/GarminDB) | `GPL-2.0`, "GNU GENERAL PUBLIC LICENSE" (read 2026-12-05). Release v4.0.1, 2026-11-16. | `garminconnect==0.3.11` in `requirements.txt`. The user name and password go in a JSON configuration file. | It keeps the downloaded JSON and FIT files and rebuilds its database from them, as HLT-003 does. |
| Open Wearables (the-momentum/open-wearables) | `MIT`, "MIT License" (read 2026-12-05). Release 0.11.0, 2026-11-02. | Self-hosted. The deployer registers each provider app (Garmin, Oura, WHOOP, Strava and others). OAuth, webhooks, backfill, mobile SDKs for HealthKit, Apple XML upload. | Close to the XP-08 design. It includes an MCP server for AI agents. |
| garmin/connect-personal-api-python | `Apache-2.0`, "Apache License" (read 2026-12-05). | Official Personal API with a personal key. | The official read path for one person's Garmin data. |
| intervals.icu | Closed source. Terms not read. | Connections to Garmin, Strava, Oura, WHOOP, Polar, Suunto, Coros, Wahoo and others. A public API. | One page for workouts and wellness from many sources, as HLT-005. |
| Exist | Closed source. Paid, with a trial. | Apple Health, Health Connect, Garmin, Oura, Withings, Strava. A public API. | It shows correlations of habits and metrics, and trends. |
| Bevel | Closed source, iOS only. Free; the page names no paid tier. | Apple Watch, Oura, Garmin, Amazfit; lab results and records. | An AI coach over the same data. The page shows no terms of each source. |

## 5. Risks

- The Strava Policy, the WHOOP terms and the Oura agreement each limit storage of their data. HLT-003 and SRC-011 keep the provider records.
- The three texts each limit AI use of their data. The Anima agent tools can read extension data.
- Strava Policy §5.4 limits the combination of Strava data with other data. HLT-002 ranks sources for each metric.
- The Garmin library imitates the mobile app and rotates TLS fingerprints. During 2026 Garmin answered its logins and API calls with HTTP 401, 403, 427 and 429.
- The library has frequent releases (ten in about three months). GAR-008 pins one version, so a Garmin change can break the pinned version.
- The Oura Membership and a Strava subscription are paid. A source can stop when a subscription ends.
- Oura and WHOOP rotate refresh tokens. WHOOP says that of two refresh calls at the same time, only the first succeeds.
- `client_state` of a Garmin MFA login holds session cookies. A stateless bridge (GAR-002) hands it to the hub between the two steps.
- The Apple export layout has no published schema and can change with iOS.

## 6. Open decisions

No open row of Section 7 names this extension. OD-E7 was decided by the operator on 2026-12-04.

Facts that bear on the accepted risk of OD-E7 (use the Garmin bridge, accept the risk):

- Garmin opened an official Personal API in October 2026. A person gets their own data with a key, pull only (Section 3.5).
- The Personal API covers the GAR-003 data by name: activities and files, sleep, HRV, Body Battery, stress, heart rate, steps and weigh-ins.
- The Personal API has no refresh token. The key expires after one year or less, and the key creator accepts terms that this pass did not read.
- The library has more data than the Personal API. Its maintainer counts about 35 data points against more than 300.
- From April 2026 to the 0.3.20 fix (2026-10-23), the mobile login strategy got HTTP 429. After a 429 the chain tries the next strategy. Whether those logins succeeded in that time is Not verified.
- From about 2026-06-01 the API refused some library tokens with HTTP 401 (issue #369, closed).
- The library uses TLS fingerprint rotation and waits against a web application firewall.
- A participant of issue #476 wrote a concern: Garmin can act more strongly on unofficial access now that an official API exists. This is an opinion, not a fact.
- GAR-002, GAR-005 and GAR-009 match the library: tokens as a JSON string, `return_on_mfa` and `resume_login`, and no revocation.

Questions for the launch brief (ENG-012):

1. Does XP-08 read Garmin through the Personal API, the bridge, or both? Which data does each give?
2. Who reads the Terms and Conditions of the Garmin Personal API before a key is made, and where is the result recorded?
3. A Personal API key expires after one year or less. How does the operator replace it, and what state does the source show (SRC-009)?
4. Where does the Garmin bridge run: on the hosted hub (OD-E1) or on a home machine? From which IP address does Garmin see the login?
5. How does the hub hold `client_state` between the two MFA steps, and when does it delete it?
6. Does the bridge build the `Garmin` object without a password for token calls, so that the stale-token fallback cannot run (GAR-007)?
7. Strava Policy §6.2 limits a cache to seven days, and §5.5 names persistent indexes. How does HLT-003 apply to Strava records?
8. Strava §5.4 limits combination with other data. Does the Strava source join the ranking of HLT-002?
9. Strava, WHOOP and Oura limit AI use. Can the Anima agent tools and the MCP server read health records from these sources?
10. Which sources does the operator use today (EXT-000): Strava, WHOOP, Oura, Garmin, Apple Health, InBody?
11. Does the operator hold a Strava subscription and an Oura Membership? A Strava application needs a subscription. Oura data from a Gen3 or later ring needs a membership.
12. Does each operator register an own Strava, WHOOP and Oura application? Strava §5.16 is about shared tokens and credentials.
13. WHOOP and Oura send webhooks to a public address. Does the webhook receiver (WHK-001, WHK-009) take them, and with which signature check?
14. How does the hub serialize refresh calls for WHOOP and Oura, which rotate refresh tokens?
15. The InBody app syncs body composition to Apple Health. Is the Apple Health export enough for InBody, or is a LookinBody Excel upload needed?
16. Which FHIR input does the hub take: a single `Bundle` JSON file, Apple Health Records, or a Bulk Data export? Which FHIR versions (DSTU2, R4)?
17. Does the hub read `export_cda.xml` and the electrocardiogram files of the Apple export, or only `export.xml` and the GPX files?

## 7. Not verified

- The layout of `export.zip` (`export.xml`, `export_cda.xml`, `workout-routes/` with GPX files, `electrocardiograms/` with CSV files, and a clinical records folder). Apple says only "XML". The layout comes from third-party parsers and forum posts.
- Whether the Apple export contains the Health Records as FHIR JSON files.
- That Garmin reopened its developer program on 2026-10-21 and was closed before. Source: the Open Wearables blog.
- That Business Starter is free and the size of its user limit. Source: press reports cited by Open Wearables.
- The rate limits and history limits of the Garmin Personal API. No Garmin page read in this pass gives them.
- The Terms and Conditions of the Garmin Personal API (shown only after sign-in).
- That the Personal API gives body composition beyond weight. The official client wraps weight measurements only.
- That the Personal API gives a rewritten FIT file and the manual export gives the original file. Source: a blog post linked in issue #476.
- The layout of the Garmin account data export (a ZIP with JSON files and FIT files under `DI_CONNECT`). Source: forum posts.
- A member export of InBody results as CSV. No InBody page read in this pass names it.
- That FHIR Bulk Data output is NDJSON. The page read gave only the version.
- Whether a private person can register an app for a production EHR API (for example a patient portal of a US health system). Not checked in this pass.
- Whether the widget and web portal strategies of the library logged in while the mobile strategy got HTTP 429 (April to 2026-10-23).
- The terms of intervals.icu, Exist and Bevel, and how each of them reads Strava data under the Strava Policy of 2026-06-01.
- That a WHOOP account without an active membership can register an app. The page says only "WHOOP account".

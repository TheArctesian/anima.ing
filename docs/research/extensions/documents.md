# Record: research pass for Documents (XP-09), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-09 Documents (legal and identity): [extensions-plan.md](../../plans/extensions-plan.md) Section 4.10; work item [XP-09](../../work-items/extensions/XP-09.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.10 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes.
This record is the research pass for Documents. It covers the machine-readable zone (MRZ) of passports and
identity cards, text recognition on the client, open MRZ parsers, public expiry rules and five competitors.
OD-E4 was decided by the operator on 2026-12-04. For Documents, the extraction stays on the client (VIS-002).

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- The PDF files of ICAO Doc 9303 were not read, because to read a PDF file is to download it.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan Sections 2.4, 2.5, 2.9, 4.10 and work item XP-09 | [extensions-plan.md](../../plans/extensions-plan.md), [XP-09](../../work-items/extensions/XP-09.md) | 2026-12-05 | VLT-001 to VLT-007, RED-001 to RED-004, VIS-001 to VIS-004, IDD-001 to IDD-007 |
| 2 | ICAO, Doc 9303 page | https://www.icao.int/publications/doc-series/doc-9303 | 2026-12-05 | The titles of Parts 1 to 13. No edition date on the page. |
| 3 | Apple Developer, VNRecognizeTextRequest (page data) | https://developer.apple.com/documentation/vision/vnrecognizetextrequest | 2026-12-05 | Platforms, lowest OS versions, properties, deprecated revisions |
| 4 | Apple Developer, RecognizeTextRequest (page data) | https://developer.apple.com/documentation/vision/recognizetextrequest | 2026-12-05 | Platforms, lowest OS versions, Swift only |
| 5 | romanmazeev/MRZScanner (API: repository, licence, README) | https://github.com/romanmazeev/MRZScanner | 2026-12-05 | Swift scanner on Vision, OS versions, licence, state |
| 6 | romanmazeev/MRZParser (API) | https://github.com/romanmazeev/MRZParser | 2026-12-05 | Swift parser, formats, licence, state |
| 7 | Mattijah/QKMRZParser (API) | https://github.com/Mattijah/QKMRZParser | 2026-12-05 | Swift parser, licence, state |
| 8 | cheminfo/mrz (API: README, `src/parsers/check.ts`, `src/parse/td1.ts`, `td2.ts`, `td3.ts`, `td3Fields.ts`) | https://github.com/cheminfo/mrz | 2026-12-05 | JavaScript parser, line lengths, check digit code, TD3 fields, licence, state |
| 9 | asmarques/mrtd (API: README, licence) | https://github.com/asmarques/mrtd | 2026-12-05 | Rust parser, licence, state |
| 10 | konstantint/PassportEye (API: README, licence) | https://github.com/konstantint/PassportEye | 2026-12-05 | Python reader with OCR, dependencies, licence, state |
| 11 | Arg0s1080/mrz (API: README, licence) | https://github.com/Arg0s1080/mrz | 2026-12-05 | Python generator and checker, licence, state |
| 12 | GOV.UK, France entry requirements | https://www.gov.uk/foreign-travel-advice/france/entry-requirements | 2026-12-05 | Schengen passport validity rules for a British passport |
| 13 | GOV.UK, Thailand entry requirements | https://www.gov.uk/foreign-travel-advice/thailand/entry-requirements | 2026-12-05 | A six-month validity rule |
| 14 | GOV.UK, renew or replace your adult passport | https://www.gov.uk/renew-adult-passport | 2026-12-05 | Renewal guidance, new number |
| 15 | USCIS, replace your green card | https://www.uscis.gov/green-card/after-we-grant-your-green-card/replace-your-green-card | 2026-12-05 | Renewal lead time of a permanent resident card |
| 16 | US Department of State, renew online | https://travel.state.gov/content/travel/en/passports/need-passport/renew-online.html | 2026-12-05 | Not read: the server returned HTTP 403 to the automatic reader. |
| 17 | paperless-ngx/paperless-ngx (API: repository, licence, `docs/usage.md`, `docs/index.md`) | https://github.com/paperless-ngx/paperless-ngx | 2026-12-05 | Licence, state, OCR, workflow triggers and actions |
| 18 | Paperless-ngx documentation site | https://docs.paperless-ngx.com/usage/ | 2026-12-05 | Not read: the server returned HTTP 403. Row 17 has the same text from the repository. |
| 19 | eikek/docspell (API) and Docspell features page | https://github.com/eikek/docspell, https://docspell.org/docs/features/ | 2026-12-05 | Licence, state, OCR, due-date notifications |
| 20 | bitwarden/clients and bitwarden/server (API: licence, `identity.view.ts`) | https://github.com/bitwarden/clients | 2026-12-05 | Licence files, fields of the identity item |
| 21 | Bitwarden help, managing items; Bitwarden pricing | https://bitwarden.com/help/managing-items/, https://bitwarden.com/pricing/ | 2026-12-05 | Item types; free plan exists |
| 22 | 1Password support, item categories and Watchtower; 1Password pricing | https://support.1password.com/item-categories/, https://support.1password.com/watchtower/, https://1password.com/pricing | 2026-12-05 | Document categories, expiry alerts, paid |
| 23 | Proton Pass: ProtonMail/WebClients and protonpass/android-pass (API); custom items blog; pricing | https://github.com/ProtonMail/WebClients, https://proton.me/blog/password-manager-custom-item-management, https://proton.me/pass/pricing | 2026-12-05 | Licence, item types, free plan exists |
| 24 | Proton Pass support, identity item | https://proton.me/support/pass-identity | 2026-12-05 | Not read: the server returned HTTP 404. |

## 3. Facts

### 3.1 The machine-readable zone (ICAO Doc 9303)

ICAO publishes Doc 9303, "Machine Readable Travel Documents", in 13 parts. The ICAO page lists these parts
that bear on the MRZ:

| Part | Title on the ICAO page |
| --- | --- |
| 3 | Specifications Common to all MRTDs |
| 4 | Specifications for Machine Readable Passports (MRPs) and other TD3 Size MRTDs |
| 5 | Specifications for TD1 Size Machine Readable Official Travel Documents (MROTDs) |
| 6 | Specifications for TD2 Size Machine Readable Official Travel Documents (MROTDs) |
| 7 | Machine Readable Visas |

The page does not say which part holds the check digit rule. The facts below come from the source of
cheminfo/mrz and the README of romanmazeev/MRZParser, not from the ICAO text.

| Format | Lines and characters | Document (from the parsers) |
| --- | --- | --- |
| TD1 | 3 lines of 30 characters | Identity card |
| TD2 | 2 lines of 36 characters | Official travel document of TD2 size |
| TD3 | 2 lines of 44 characters | Passport |
| MRV-A, MRV-B | Not read (romanmazeev/MRZParser lists both types) | Visa |

- Check digit (cheminfo/mrz, `computeCheckDigit`): a digit keeps its value, A to Z give 10 to 35, and the filler `<` gives 0.
  The weights 7, 3 and 1 repeat. The check digit is the sum modulo 10.
- TD3 line 2 (cheminfo/mrz, `td3Fields.ts`): document number and check digit, nationality, birth date and check digit, sex,
  expiry date and check digit, personal number and check digit, and one composite check digit.
- The birth date and the expiry date have the form YYMMDD. The year has two digits, so a reader selects the century itself.
- cheminfo/mrz does not stop on an invalid field. It sets `valid` to false and gives the details of each field.
- cheminfo/mrz has an `autocorrect` option. It changes ambiguous characters, for example the letter O to the digit 0 in a date field.

### 3.2 Text recognition on the client (Apple Vision)

| API | Kind | Lowest OS versions (Apple page data) |
| --- | --- | --- |
| `VNRecognizeTextRequest` | Class | iOS 13.0, iPadOS 13.0, Mac Catalyst 13.1, macOS 10.15, tvOS 13.0, visionOS 1.0 |
| `RecognizeTextRequest` | Swift structure | iOS 18.0, iPadOS 18.0, Mac Catalyst 18.0, macOS 15.0, tvOS 18.0, visionOS 2.0 |

- `VNRecognizeTextRequest` has these properties: `recognitionLevel`, `recognitionLanguages`, `automaticallyDetectsLanguage`,
  `usesLanguageCorrection` and `customWords`.
- Apple marks revisions 1 and 2 of `VNRecognizeTextRequest` as deprecated. Revision 3 is not deprecated.
- The Apple pages do not name the MRZ or its font.
- Apple Vision is on Apple platforms only. The plan gives it as an example for VIS-002.

### 3.3 Open MRZ parsers that can run on the client

| Library | Language | What it does | Licence (SPDX; title line), read 2026-12-05 | State on 2026-12-05 |
| --- | --- | --- | --- | --- |
| [romanmazeev/MRZScanner](https://github.com/romanmazeev/MRZScanner) | Swift | Scans an MRZ with `VNRecognizeTextRequest`. README: iOS 13.0+, macOS 10.15+. | MIT; "MIT License" | Last push 2026-03-15; not archived |
| [romanmazeev/MRZParser](https://github.com/romanmazeev/MRZParser) | Swift | Parses TD1, TD2, TD3, MRV-A and MRV-B | MIT; "MIT License" | Last push 2025-05-05; not archived |
| [Mattijah/QKMRZParser](https://github.com/Mattijah/QKMRZParser) | Swift | Parses an MRZ | MIT; "MIT License" | Last push 2023-10-07; not archived |
| [cheminfo/mrz](https://github.com/cheminfo/mrz) | JavaScript (npm `mrz`) | Parses TD1, TD2, TD3, the Swiss driving licence, the French identity card and driving licence | MIT; "The MIT License (MIT)" | Last push 2026-08-20; not archived |
| [asmarques/mrtd](https://github.com/asmarques/mrtd) | Rust (crate `mrtd`) | Parses the MRZ of a passport and an identity card | Apache-2.0; "Apache License" (file `LICENSE-APACHE`) | Last push 2026-08-23; not archived |
| [konstantint/PassportEye](https://github.com/konstantint/PassportEye) | Python | Finds and reads the MRZ in an image with Tesseract OCR. Needs numpy, scipy, scikit-image and the `tesseract` tool. | MIT; the file has no title line and starts with a copyright line | Last push 2026-11-23; not archived |
| [Arg0s1080/mrz](https://github.com/Arg0s1080/mrz) | Python | Makes and checks MRZ text for TD1, TD2, TD3, MRV-A and MRV-B. It does no OCR. | GPL-3.0; "GNU GENERAL PUBLIC LICENSE" | Last push 2024-04-27; not archived |

### 3.4 Expiry rules on official pages (facts only)

| Source | Rule |
| --- | --- |
| GOV.UK, France (Schengen) | The passport has an issue date less than 10 years before arrival. It expires at least 3 months after the planned date of departure from the Schengen area. A passport renewed before 1 October 2018 can have an older issue date. |
| GOV.UK, Thailand | The passport has "an 'expiry date' at least 6 months after the date you arrive". |
| GOV.UK, renew a passport | The page gives no fixed processing time and links to a check of the current time. It tells the reader not to book travel before the new passport arrives, because the new passport has a different number. |
| USCIS, green card | A permanent resident files Form I-90 when the card has expired or expires within the next six months. |
| US Department of State | Not read (HTTP 403). |

- The pages give these rules for British passport holders (GOV.UK) and permanent residents of the United States (USCIS).
  Other nationalities have other rules.
- Plan IDD-005 gives these defaults: passport and visa 9, 6 and 3 months; other documents 60, 30 and 7 days.

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Paperless-ngx | GPL-3.0; "GNU GENERAL PUBLIC LICENSE" (read 2026-12-05). Free, self-hosted. Last push 2026-12-05. | The server does OCR with Tesseract. Its `docs/index.md` also lists an opt-in hosted OCR service. | A workflow has a "Scheduled" trigger on a date custom field with a day offset. A negative offset runs before the date. Actions include email and webhook. This has the shape of IDD-005. The OCR runs on the server, so it does not meet VIS-002 for Class A. |
| Docspell | AGPL-3.0; "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05). Free, self-hosted. Last push 2026-12-02. | OCR with Tesseract | It sends notifications for documents with due dates by email, Matrix or Gotify. |
| Bitwarden | `bitwarden/clients`: NOASSERTION. Its licence file names two licences: GPL v3.0 and the Bitwarden License v1.0. `bitwarden/server` names AGPL v3.0 and the Bitwarden License v1.0. Free plan and paid plans. | The operator types the fields. The identity item has `passportNumber`, `licenseNumber` and `ssn` fields. | The identity item has no expiry field in `identity.view.ts`, so it gives no expiry reminder. |
| 1Password | Closed source. Paid. | The operator types the fields. Item categories include Passport, Driver License and Membership. | Watchtower "Expiring items" shows passports that expire within 10 months, and driver licences and memberships within 2 months. A date field can carry one expiry alert for each item. |
| Proton Pass | `ProtonMail/WebClients` and `protonpass/android-pass`: GPL-3.0; "GNU GENERAL PUBLIC LICENSE" (read 2026-12-05). A free plan exists. Custom item types are on paid plans. | The operator types the fields. The blog names 14 new item types, among them the driver's licence. | The pages read name no expiry reminder. |

## 5. Risks

- OCR can confuse characters such as O and 0 in the MRZ. The check digits show many such errors, and cheminfo/mrz reports each invalid field.
- The two-digit year of the expiry date and the birth date needs a century rule.
- Apple Vision works only on Apple platforms. A client on another platform needs another OCR engine for VIS-002.
- PassportEye needs Python, Tesseract and scientific libraries on the client.
- Arg0s1080/mrz shows GPL-3.0. This record quotes the licence and does not interpret it.
- The Schengen rule also uses the issue date. IDD-002 leaves only the kind and the expiry date unsealed on the hub.
- A renewed passport has a new number (GOV.UK). The old record and the new record have different numbers.
- Entry rules change and differ by nationality. This record gives the state of the pages on 2026-12-05 only.

## 6. Open decisions

No open row of Section 7 names this extension.

OD-E4 was decided by the operator on 2026-12-04. For Documents, the extraction stays on the client (VIS-002).
Section 7 of the plan still shows the row as a recommendation. This record does not change the plan.

Questions for the launch brief (ENG-012):

1. Which clients do the extraction of IDD-003? Apple Vision needs macOS 10.15 or iOS 13.0 and later. What does a client on another platform do?
2. Does the client use one MRZ parser for all platforms (Rust or JavaScript), or a Swift parser on Apple clients?
3. Which century rule does the client apply to a two-digit expiry year and birth year?
4. How does a failed check digit show in the proposal of VIS-001? Does it set a low confidence value (VIS-004)?
5. Does the hub also need the issue date of a passport, for the Schengen rule of 10 years from issue? IDD-002 unseals only the kind and the expiry date.
6. Do the passport defaults of IDD-005 (9, 6 and 3 months) suit travel to a country with a six-month rule? 1Password starts at 10 months.
7. Does a residence permit get the visa defaults or its own defaults? USCIS takes a green card renewal from six months before expiry.
8. How does a renewed passport with a new number link to the record of the old passport?
9. Which countries and documents does the operator use (EXT-000)? The rules of this record apply only to the pages read.

## 7. Not verified

- The ICAO part that defines the check digit rule and the line lengths. The record took them from cheminfo/mrz and romanmazeev/MRZParser.
- The line lengths of MRV-A and MRV-B.
- The accuracy of Apple Vision on MRZ characters.
- That Docspell does its OCR on the server.
- The passport guidance of the US Department of State (page not read).
- That a password manager reads the MRZ of a photo.
- The fields of the Proton Pass identity item (support page not found).
- The free and paid state of 1Password comes from a short reading of the pricing page only.

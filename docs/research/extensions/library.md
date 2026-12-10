# Record: research pass for Library (XP-13), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-13 Library: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.14; work item [XP-13](../../work-items/extensions/XP-13.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.14 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes. This record is the research pass for Library (XP-13). It covers the sources of Section 4.14: Open Library, Goodreads, Letterboxd and the Kindle clippings file. It also covers barcode reading on Apple clients, other book and film sources, and competitors.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- GitHub repositories were read with `gh api` (repository, licence, readme and single files). No repository was cloned.
- Some public endpoints got one request each, with no key and no account: Open Library, two Goodreads feeds and two Letterboxd feeds. Only the status and the field names were kept. No personal data from a feed is in this record.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan, Sections 2.9 and 4.14 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | VIS-001 to VIS-004, LIB-001 to LIB-011, the source table |
| 2 | Work item XP-13 | [XP-13.md](../../work-items/extensions/XP-13.md) | 2026-12-05 | "Done when", owned paths, the link to OD-E4 |
| 3 | Open Library: Developer Center | https://openlibrary.org/developers/api | 2026-12-05 | Rate limits, the `User-Agent` rule, bulk access through the dumps |
| 4 | Open Library: Books API | https://openlibrary.org/dev/docs/api/books | 2026-12-05 | `/isbn/{isbn}.json`, the legacy `/api/books` endpoint |
| 5 | Open Library: Search API | https://openlibrary.org/dev/docs/api/search | 2026-12-05 | `search.json`, `fields`, paging |
| 6 | Open Library: Covers API | https://openlibrary.org/dev/docs/api/covers | 2026-12-05 | Cover URL form, sizes, the limit by key type, `default=false` |
| 7 | Open Library: Licensing | https://openlibrary.org/developers/licensing | 2026-12-05 | The rights statement of the data |
| 8 | Open Library: Data dumps | https://openlibrary.org/developers/dumps | 2026-12-05 | Dump types, format, frequency |
| 9 | Open Library live endpoints | `https://openlibrary.org/isbn/9780140328721.json`, `search.json?isbn=...`, `covers.openlibrary.org/b/isbn/...` and `/b/id/...` | 2026-12-05 | Status codes, redirects, field names of an edition |
| 10 | Goodreads developer page | https://www.goodreads.com/api | 2026-12-05 | It redirected to the home page |
| 11 | Goodreads import and export page | https://www.goodreads.com/review/import | 2026-12-05 | Not read: it showed a sign-up page |
| 12 | Goodreads help article on import and export | https://help.goodreads.com/s/article/How-do-I-import-or-export-my-books-1553870934590 | 2026-12-05 | Not read: HTTP 404 |
| 13 | Goodreads shelf feed and shelf page | `https://www.goodreads.com/review/list_rss/{id}?shelf=read` (two IDs), `https://www.goodreads.com/review/list/{id}?shelf=read` | 2026-12-05 | Feed without `key`: HTTP 404. Shelf page: redirect to sign-in |
| 14 | Blog post on Goodreads shelf feeds (2023) | https://www.raymondcamden.com/2023/06/08/using-goodreads-data-in-eleventy-update | 2026-12-05 | Feed URL with `key`, item fields, 100-item cap |
| 15 | astro-loader-goodreads readme | https://github.com/sadmanca/astro-loader-goodreads | 2026-12-05 | Shelf feed holds the last 100 books added |
| 16 | BookWyrm repository | https://github.com/bookwyrm-social/bookwyrm | 2026-12-05 | Licence, the list of importers, the column map, the ISBN clean-up |
| 17 | Letterboxd API access page | https://letterboxd.com/api-beta/ | 2026-12-05 | Not read: HTTP 403. A search summary of the page was read (Section 7) |
| 18 | Letterboxd API documents | https://api-docs.letterboxd.com/ | 2026-12-05 | Not read: HTTP 403 |
| 19 | Letterboxd: Importing your data | https://letterboxd.com/about/importing-data/ | 2026-12-05 | Import formats and the columns of the Letterboxd import CSV |
| 20 | Letterboxd FAQ | https://letterboxd.com/about/faq/ | 2026-12-05 | It points to a new FAQ on support.letterboxd.com, which was not found |
| 21 | Letterboxd terms and privacy notice | https://letterboxd.com/terms, https://letterboxd.com/privacy/ | 2026-12-05 | Not read: HTTP 403 |
| 22 | Letterboxd member feeds | `https://letterboxd.com/{username}/rss/` (two members) | 2026-12-05 | One feed: RSS, no key, element names. The other: HTTP 404 |
| 23 | Letterboxd CSV mapper readme | https://github.com/Tetrax-10/letterboxd-csv-imdb-tmdb-mapper | 2026-12-05 | Export file names, list CSV columns |
| 24 | Movary: Letterboxd | https://docs.movary.org/features/letterboxd | 2026-12-05 | Movary imports `diary.csv` and `ratings.csv` by manual upload |
| 25 | Letterboxd export readme (third party) | https://git.aaronmanning.net/aaronmanning/letterboxd-export | 2026-12-05 | Not read: HTTP 403 |
| 26 | Tutorial on `My Clippings.txt` | https://flaviocopes.com/apps/tutorials/kindle-my-clippings-mac/ | 2026-12-05 | The format of an entry |
| 27 | Readwise: Import from Amazon Kindle | https://docs.readwise.io/readwise/docs/importing-highlights/kindle | 2026-12-05 | Highlights of documents not bought from Amazon, sync limits |
| 28 | kindle-my-clippings-parser readme | https://github.com/icyflame/kindle-my-clippings-parser | 2026-12-05 | Language variants, duplicates, clipping-limit entries |
| 29 | Apple: VNDetectBarcodesRequest | https://developer.apple.com/documentation/vision/vndetectbarcodesrequest | 2026-12-05 | Lowest versions (read from the data file of the page) |
| 30 | Apple: DataScannerViewController | https://developer.apple.com/documentation/visionkit/datascannerviewcontroller | 2026-12-05 | Lowest versions (read from the data file of the page) |
| 31 | Hardcover documents site | https://docs.hardcover.app/api/getting-started/ | 2026-12-05 | Not read: HTTP 403. Its source file was read (No. 32) |
| 32 | Hardcover documents repository | https://github.com/hardcoverapp/hardcover-docs/blob/main/src/content/docs/api/Getting-Started.mdx | 2026-12-05 | Token, rate limits, use rules, licence of the documents repository |
| 33 | The StoryGraph help site | https://help.thestorygraph.com/ | 2026-12-05 | Not read: the host name did not resolve |
| 34 | The StoryGraph: Bulk import template | https://thestorygraph.freshdesk.com/support/solutions/articles/79000146300-bulk-import-template | 2026-12-05 | Goodreads CSV columns that StoryGraph reads |
| 35 | Calibre repository and manual | https://github.com/kovidgoyal/calibre, https://manual.calibre-ebook.com/gui.html | 2026-12-05 | Licence, how Calibre adds books and metadata |
| 36 | Trakt legacy API description | https://jsapi.apiary.io/apis/trakt.apib | 2026-12-05 | Marked deprecated by Trakt. App, headers, OAuth, rate limits |
| 37 | Trakt developer site | https://developer.trakt.tv/ | 2026-12-05 | Not read: the page gives no text without a script |
| 38 | TMDB: Getting started, FAQ, Rate limiting | https://developer.themoviedb.org/docs/getting-started, https://developer.themoviedb.org/docs/faq, https://developer.themoviedb.org/docs/rate-limiting | 2026-12-05 | Account and key, attribution, use rules, rate limit |
| 39 | Wikidata: Licensing | https://www.wikidata.org/wiki/Wikidata:Licensing | 2026-12-05 | The licence of the structured data |

## 3. Facts

### 3.1 Open Library

| Item | Fact | No. |
| --- | --- | --- |
| Rate limit | Requests without identification: 1 each second. Identified requests: 3 each second. The page says "identified requests will enjoy a 3x request limit". | 3 |
| Identification | The page asks for a `User-Agent` header with the application name and a contact email or telephone. Its example is `MyLibraryApp (contact@example.org)`. | 3 |
| Bulk access | The page asks for the dumps, not the APIs, for bulk data. It asks for search instead of hundreds of single-book requests. | 3 |
| Book by ISBN | `/isbn/{isbn}.json` takes ISBN-10 or ISBN-13. It redirects to the edition record. A test redirected to `/books/OL7353617M.json`. | 4, 9 |
| Edition fields | The test edition had `title`, `authors`, `works`, `publishers`, `publish_date`, `number_of_pages`, `isbn_10`, `isbn_13`, `identifiers`, `covers`, `languages` and others. | 9 |
| Legacy Books API | `/api/books?bibkeys=ISBN:{isbn}&format=json&jscmd=data`. The page calls it a legacy endpoint that can be removed later. | 4 |
| Search API | `search.json` with `fields`, `limit`, `offset` and `page`. The page calls `fields=*` expensive. It documents no `isbn` parameter, but a test with `isbn=` gave one result. | 5, 9 |
| Cover URL | `https://covers.openlibrary.org/b/{key}/{value}-{S, M or L}.jpg`. Keys: ISBN, OCLC, LCCN, OLID, ID. | 6 |
| Cover limit | "The cover access by ids other than CoverID and OLID are rate-limited." The limit is 100 requests for each IP address in 5 minutes. Above it, the answer is HTTP 403. | 6 |
| Missing cover | The default answer is a blank image. `?default=false` gives HTTP 404. A test confirmed the 404. | 6, 9 |
| Cover host | A cover request by ISBN redirected (HTTP 302) to an `archive.org` address. A cover request by cover ID gave the image directly. | 9 |
| Rights | The licensing page names no licence. It says the Internet Archive "does not assert any new copyright or other proprietary rights". It also says existing rights can apply to some contributions. It says nothing about covers. | 7 |
| Dumps | Free, made each month, old dumps kept on archive.org. Most are tab-separated with five columns: type, key, revision, last modified, JSON record. | 8 |
| Dump types | Editions, works, authors, all types, complete (with all revisions), ratings, reading log, redirects, deletes, lists, other, covers metadata, Wikidata (authors only). | 8 |

### 3.2 Goodreads

- The developer page `goodreads.com/api` redirected to the home page on 2026-12-05.
- Secondary sources say that Goodreads stopped new developer keys in December 2020. No Goodreads page confirmed this on 2026-12-05.
- The import and export page showed a sign-up page to a reader that was not signed in. The help article address gave HTTP 404. No Goodreads page confirmed the CSV export on 2026-12-05.
- Other services still read the Goodreads CSV. The StoryGraph article (No. 34) names the columns Title, Author, My Rating, Date Added, Exclusive Shelf and Read Count.
- The same article names optional columns: Date Read, My Review, Owned Copies, ISBN13, Bookshelves. Its dates are in the form `yyyy/mm/dd`.
- The BookWyrm importer finds columns by name, for example "exclusive shelf", "my rating", "date read" and "isbn13". It removes a `="..."` wrapper from a value.
- The feed address in a 2023 post has the form `review/list_rss/{user id}?key={key}&shelf={shelf}`. The post does not say where the key comes from.
- On 2026-12-05, two feed addresses without `key` gave HTTP 404. The HTML shelf page redirected to the sign-in page.
- The plan says that the RSS feeds need no key. The tests of this pass do not support that sentence. They do not disprove it either: the two members can have private shelves.
- Item fields in the 2023 post: `book_id`, `title`, `link`, `author_name`, `isbn`, `user_rating`, `user_read_at`, `user_date_added`, `user_date_created`, `user_shelves`, `user_review`, `average_rating`, `book_published` and cover image addresses.
- Two sources say that a shelf feed holds only the last 100 books added to that shelf.

### 3.3 Letterboxd

- API: the access page refused automatic reading (HTTP 403). A search summary of that page says that access is by request only. It also says that Letterboxd does not give access for personal projects at this time.
- Export: the export page (`letterboxd.com/settings/data/`) needs a sign-in. Third-party sources say the zip holds `diary.csv`, `watched.csv`, `watchlist.csv`, `ratings.csv`, `reviews.csv`, `comments.csv` and `profile.csv`.
- The same sources name the folders `likes/`, `lists/` and `deleted/` in the zip. A mapper readme says that `diary.csv` has no direct film link.
- The mapper readme gives the columns of a list CSV: Position, Title, Year, URL. The URL is a `boxd.it` short address. It does not give a TMDB or IMDb identifier.
- Import: the Letterboxd import CSV has the columns LetterboxdURI, tmdbID, imdbID, Title, Year, Directors, Rating, Rating10, WatchedDate, Rewatch, Tags and Review.
- Feed: `https://letterboxd.com/{username}/rss/` gave `application/rss+xml` with no key and no sign-in. The feed uses the namespaces `letterboxd` and `tmdb`.
- The feed read had 100 items: 50 diary entries (guid prefix `letterboxd-watch-`) and 50 lists (guid prefix `letterboxd-list-`).
- Diary item elements: `title`, `link`, `guid`, `pubDate`, `description` (HTML), `dc:creator`, `letterboxd:filmTitle`, `letterboxd:filmYear`, `letterboxd:watchedDate`, `letterboxd:rewatch`, `letterboxd:memberLike`.
- More diary item elements: `letterboxd:memberRating` (48 of 50 items), `tmdb:movieId` (48 of 50) and `tmdb:tvId` (2 of 50).
- The `link` of a diary item has the form `letterboxd.com/{username}/film/{slug}/...`. This form differs from the `boxd.it` form of the export.

### 3.4 Kindle `My Clippings.txt`

- One entry has five parts. Line 1 is the title with the author in brackets. Line 2 gives the type, the location and the date.
- Then come a blank line, the text, and a line of ten `=` signs.
- An example of the second line: `- Your Highlight on Location 112-113 | Added on Saturday, October 3, 2026 9:14:22 PM`.
- The types are Highlight, Note and Bookmark. A bookmark has no text. New entries go at the end of the file.
- The words of the second line follow the language of the device. A parser readme counts a Japanese bookmark marker beside the English one.
- The same parser has options to remove duplicate highlights and entries that the clipping limit stopped.
- The Readwise documents say that the file holds highlights of sideloaded and emailed documents. Amazon's cloud sync does not carry highlights of personal documents.
- The Readwise documents also say that publishers can limit the exported text of a store book. The parser readme reads clippings of books that were not bought from Amazon.

### 3.5 Barcodes on Apple clients (LIB-001)

| API | Framework | Lowest iOS | Lowest macOS | Abstract (paraphrase) |
| --- | --- | --- | --- | --- |
| `VNDetectBarcodesRequest` | Vision | 11.0 | 10.13 | Finds barcodes in an image |
| `DataScannerViewController` | VisionKit | 16.0 | Not listed | Scans live camera video for text and machine-readable codes |

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Hardcover | Documents repository: MIT. Title line: "MIT License" (read 2026-12-05). API: a beta; a personal token from the account settings, so it needs an account. Free plan: 5,000 requests a day, burst 10, 60 a minute. The `Supporter` plan has a higher daily limit. | One GraphQL API, the same as its own apps. Queries run outside a browser, 30 seconds at most. The documents say "The API is still heavily in flux right now." | The documents, in paraphrase: tokens can be reset in the beta. A script sends a `User-Agent`. No use to train public or commercial language models. A commercial product uses the data of a user only for that user. |
| The StoryGraph | Terms not read. No public API was found. | Imports a Goodreads CSV with set column names. Secondary sources say an export to CSV is on the Manage Account page. | The Goodreads CSV is the common import format of reading services. |
| BookWyrm | NOASSERTION. Title line: "ANTI-CAPITALIST SOFTWARE LICENSE (v 1.4)" (read 2026-12-05). | Importers for Goodreads, StoryGraph, LibraryThing, Calibre, Open Library, Openreads and BookWyrm files. | One importer with lists of column-name guesses serves all CSV formats. It removes the `="..."` wrapper of ISBN values. |
| Calibre | GPL-3.0. Title line: "GNU GENERAL PUBLIC LICENSE", "Version 3, 29 June 2007" (read 2026-12-05). | Reads metadata in the e-book file or the file name. "Add from ISBN". "Download metadata and covers": the page names no sources. | The metadata in the file comes first; the network comes second. |
| Trakt | The legacy API description is marked deprecated. It says: create an API app; send `trakt-api-key` (the client ID), `trakt-api-version: 2` and a `User-Agent`. | OAuth for user data and for all writes. GET: 1,000 calls each 5 minutes. Some methods are for VIP users only. | A film tracker with an API; a second source only if the operator uses it (EXT-000). |
| TMDB | Needs an account and an API key; the terms of use come first. The FAQ says: free for non-commercial use with credit; commercial use needs a licence. | API. Rate limit: about 40 requests each second, which can change. | Required notice: "This product uses the TMDB API but is not endorsed or certified by TMDB." The logo is less prominent than the logo of the application. |
| Wikidata | Main, Property, Lexeme and EntitySchema namespaces: CC0. Text in other namespaces: CC BY-SA 4.0. | Not read for this pass. | Open Library publishes a Wikidata dump (authors only). |

## 5. Risks

- The Goodreads feed can need a key for each member. The plan says that no key is necessary (Section 4.14). The tests of 3.2 gave HTTP 404 without a key.
- A Goodreads shelf feed holds at most 100 books. A larger shelf needs the CSV export, which needs a sign-in by the operator.
- Goodreads has no developer page now. It can change or stop the feeds without a notice.
- The Letterboxd feed mixes diary entries and lists. A parser that reads each item as a diary entry adds lists as films.
- The Letterboxd export and the feed use different film identifiers (`boxd.it` short address, film slug, `tmdb:movieId`). LIB-010 says that an RSS entry does not add a copy. A wrong join key adds copies.
- A cover request by ISBN goes on to `archive.org`. LIB-002 says the hub sends only the ISBN. The ISBN then reaches a second host of the same organisation.
- Covers by ISBN have a limit of 100 requests for each IP address in 5 minutes. A first import of a large library can pass that limit. A hosted hub that serves many operators shares one address.
- Open Library names no licence for its data or covers. This record does not interpret that statement.
- `My Clippings.txt` changes with the language of the device. It keeps duplicates and entries that the clipping limit stopped.
- The Letterboxd API is not for personal projects (search summary, Section 7). Thus the export and the feed stay the only paths that this pass found.

## 6. Open decisions

No open row of Section 7 names this extension.

Questions for the launch brief (ENG-012):

1. Which of these services does the operator use: Goodreads, Letterboxd, a Kindle, Hardcover, StoryGraph, Trakt (EXT-000)?
2. Which application name and contact does the hub send in the `User-Agent` to Open Library? Does a hosted hub use one name for all operators?
3. Does the hub get covers by cover ID (the `covers` field of an edition), which has no named limit, rather than by ISBN?
4. Does the cover redirect to `archive.org` agree with LIB-002, "send only the ISBN"?
5. Does the hub use the monthly dumps for a local index, or only the live API?
6. How does the operator give the Goodreads feed address, if it has a key? Is that key a secret for the vault?
7. What does the hub do when a Goodreads shelf has more than 100 books?
8. Which identifier joins a Letterboxd export row to a feed item: the Letterboxd address, the TMDB ID, or title and year?
9. How does the parser tell a Letterboxd diary entry from a list? The guid prefix and `letterboxd:watchedDate` are two signs.
10. Which device languages of `My Clippings.txt` does the parser read? What does it do with duplicates and with entries that the clipping limit stopped?
11. Does Library use TMDB or Wikidata for film data? If TMDB, where does the notice show? Is a hosted hub a commercial use in the words of the TMDB FAQ?
12. LIB-003 (a shelf photo) falls under OD-E4, decided by the operator on 2026-12-04. Which model, run by the operator or offered by Anima.ing, reads book spines? What does a client do without one?
13. On macOS, `DataScannerViewController` is not listed. Does a Mac client read a barcode from a still photo with `VNDetectBarcodesRequest`?

## 7. Not verified

- Goodreads stopped new developer keys in December 2020 (secondary sources only).
- Goodreads still offers the library export to CSV (the page needs a sign-in; the help article gave HTTP 404).
- The Goodreads shelf feed needs a `key` for every member. The two tests can show only private shelves.
- A Goodreads shelf feed holds the last 100 books added (a blog post and a readme only).
- Letterboxd gives API access by request only and not for personal projects (a search summary of the access page; the page gave HTTP 403).
- The files and folders of the Letterboxd export zip, and the columns of each file (third-party sources only).
- A Letterboxd feed always holds at most 50 diary entries, and it never shows private diary entries (one feed read only).
- The second line of a clipping can also have a page number, for example `on page 12 | Location ...` (parser sources only).
- Kindle devices keep deleted highlights in `My Clippings.txt`, and some new Kindles have no such file (forum and search sources only).
- No Amazon page about `My Clippings.txt` was read.
- The StoryGraph has an export to CSV on its Manage Account page, and it has no public API (roadmap and third-party sources only).
- The current Trakt API rules (the current developer site gave no text; the legacy description is marked deprecated).
- Vision runs barcode detection on the device without a network request (the pages read do not say).

// The books of the hub and the export of a reading tracker: generated, the same at each run (pure).
import type { Answers } from "../detail/answers.ts";

type Row = Record<string, unknown>;

export const BOOKS = 2000;
/** The most copies that the hub gives after a copy. */
const PAGE = 200;
const SHELVES = 20;
const AUTHORS = 400;
export const SUBJECTS = ["The history of the sea", "Letters from the north", "A theory of small machines", "The garden and the wall", "On friendship", "Notes of a traveller", "The long winter"];
const STATES = ["finished", "unread", "reading", "stopped"];

const idOf = (kind: number, at: number): string => `0190b${kind}00-0000-7000-8000-${String(at).padStart(12, "0")}`;
const titleOf = (at: number): string => `${SUBJECTS[at % SUBJECTS.length]}, volume ${at}`;
const authorOf = (at: number): string => `Author ${String((at * 7) % AUTHORS).padStart(3, "0")}`;

/** With the check digit that the page asks for. */
export function isbnOf(at: number): string {
  const digits = `978${String(at + 100_000_000).slice(-9)}`;
  const sum = [...digits].reduce((all, digit, place) => all + Number(digit) * (place % 2 === 0 ? 1 : 3), 0);
  return `${digits}${(10 - (sum % 10)) % 10}`;
}

const bookOf = (at: number): Row => ({
  id: idOf(1, at), revision: 1, workId: idOf(2, at), translationId: null, editionId: idOf(3, at), title: titleOf(at), author: authorOf(at), written: 1500 + (at % 520), writtenUntil: null, approximate: at % 9 === 0,
  firstPublished: 1501 + (at % 520), origin: "", synopsis: `What the author of volume ${at} saw, and what came of it. `.repeat(4), translator: null, language: null, translationYear: null, editionYear: 1990 + (at % 35), isbn: isbnOf(at),
  format: at % 6 === 0 ? "ebook" : "physical", placeId: idOf(4, at % SHELVES), spot: `Row ${at % 6}`, ownership: "owned", personId: null, lentOn: null, status: STATES[at % STATES.length], finished: null, rating: null,
  page: at % 4 === 2 ? 120 : null, pages: 320, notes: at % 5 === 0 ? `Read this with volume ${at + 1}.` : "",
});

/** The library is no extension of the synthetic hub, so its list of extensions comes from here. */
const EXTENSION = { key: "library", name: "Library", built: true, fixed: false, on: true, needs: [], worksWith: [], neededBy: [] };

export function libraryAnswers(): Answers {
  const books = Array.from({ length: BOOKS }, (_, at) => bookOf(at));
  return {
    Extensions: () => ({ extensions: [EXTENSION] }),
    LibraryList: ({ after }) => {
      const start = typeof after === "string" ? books.findIndex((book) => book["id"] === after) + 1 : 0;
      return { libraryBooks: books.slice(start, start + PAGE) };
    },
    LibraryPlaces: () => ({ places: Array.from({ length: SHELVES }, (_, at) => ({ id: idOf(4, at), title: `Shelf ${at}` })) }),
    LibraryConnections: () => ({ libraryConnections: [] }),
    LibraryImportLinks: () => ({ libraryImportLinks: [] }),
  };
}

export const EXPORTED = 5000;

/** The number of the first book of the export; each row after it has the number below. */
const FIRST_EXPORTED = 5999;

/** An export of Goodreads: its first rows are not in the library, and its last 1,000 are. */
export function exportOf(): string {
  const rows = Array.from({ length: EXPORTED }, (_, at) => {
    const book = FIRST_EXPORTED - at;
    return `${900_000 + book},"${titleOf(book)}",${authorOf(book)},"=""${isbnOf(book)}""",${at % 6},${300 + (at % 200)},2024/0${1 + (at % 9)}/1${at % 10},${at % 3 === 0 ? "to-read" : "read"},"A note with a comma, and ""quotes"" of row ${at}"`;
  });
  return ["Book Id,Title,Author,ISBN13,My Rating,Number of Pages,Date Read,Exclusive Shelf,My Review", ...rows].join("\n");
}

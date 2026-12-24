import { parse } from 'papaparse';
import type { Book } from '../catalogue';
import { blank, canonical } from '../catalogue';

export interface Row {
  title: string;
  author: string;
  isbn: string;
  externalId: string;
  invalidIsbn?: string;
  details?: Partial<Book>;
  place?: string;
  status?: string;
  rating?: number;
  finished?: string;
}
const normalized = (s: string) =>
  s
    .toLowerCase()
    .normalize('NFKC')
    .replace(/[^\p{L}\p{N}]/gu, '');
function historic(value: string) {
  if (!value) return null;
  const parsed = /^(?:c\.?\s*)?(-?\d{1,5})\s*(BCE?|CE|AD)?$/i.exec(value);
  if (!parsed || !Number(parsed[1])) throw new Error('Check the year ' + value + '. Use a negative number for BCE.');
  return parsed[2]?.toLowerCase().startsWith('b') ? -Math.abs(Number(parsed[1])) : Number(parsed[1]);
}
function details(pick: (...names: string[]) => string): Partial<Book> {
  const written = pick('originaldate', 'written');
  const ownership = pick('ownership').toLowerCase();
  const format = normalized(pick('format'));
  return {
    written: historic(written),
    writtenUntil: historic(pick('writtenuntil')),
    approximate: /^c/i.test(written) || pick('approximate') === 'true',
    firstPublished: historic(pick('firstpublished')),
    editionYear: historic(pick('releasedate', 'editionyear').replace(/^(\d{4})-\d{2}-\d{2}.*$/, '$1')),
    translationYear: historic(pick('translationdate', 'translationyear')),
    translator: pick('translator') || null,
    language: pick('language') || null,
    notes: pick('notes', 'note', 'review'),
    synopsis: pick('description', 'synopsis'),
    origin: pick('origin', 'datasource'),
    page: Number(pick('atpage', 'page')) || null,
    pages: Number(pick('pagecount', 'pages')) || null,
    ownership: ['owned', 'borrowed', 'lent', 'wanted'].includes(ownership) ? ownership : 'owned',
    format: format === 'audiobook' || format === 'audio' ? 'audio' : format === 'ebook' ? 'ebook' : 'physical',
    spot: pick('spot'),
  };
}
function read(record: Record<string, string>): Row {
  const pick = (...keys: string[]) => keys.map((k) => record[k]?.trim()).find(Boolean) ?? '';
  const title = pick('title', 'booktitle', 'productname', 'producttitle');
  const author = pick('author', 'authors', 'authorname');
  const isbn = pick('isbn13', 'isbn', 'isbnuid').replace(/[^\dX]/gi, '');
  const code = canonical(isbn);
  const externalId =
    pick('copyid', 'bookid', 'asin', 'productasin', 'id', 'uid') ||
    code ||
    (author && title ? normalized(title) + '/' + normalized(author) : '');
  const rating = Number(pick('myrating', 'rating', 'starrating'));
  const finished = pick('dateread', 'finishedat', 'lastdateread', 'datefinished').replaceAll('/', '-').split('T')[0];
  const state = normalized(pick('state', 'exclusiveshelf', 'readstatus', 'readingstatus', 'status'));
  const status: Record<string, string> = {
    read: 'finished',
    finished: 'finished',
    completed: 'finished',
    currentlyreading: 'reading',
    reading: 'reading',
    toread: 'unread',
    dnf: 'stopped',
    didnotfinish: 'stopped',
  };
  if (!title || !externalId) throw new Error('Each row needs a title and an author, ISBN or record ID.');
  return {
    externalId,
    title,
    author,
    isbn: code,
    invalidIsbn: !code ? pick('isbn13', 'isbn') : undefined,
    details: details(pick),
    place: pick('place', 'shelf'),
    status: status[state] || undefined,
    rating: rating > 0 && rating <= 5 ? rating : undefined,
    finished: /^\d{4}-\d\d-\d\d$/.test(finished) ? finished : undefined,
  };
}
function jsonRows(value: unknown): Row[] {
  if (!value || typeof value !== 'object') throw new Error('Expected a book or list of books.');
  const list = Array.isArray(value) ? value : 'books' in value ? value.books : [value];
  if (!Array.isArray(list) || !list.length) throw new Error('No books found.');
  return list.map((entry) => {
    if (!entry || typeof entry !== 'object' || Array.isArray(entry)) throw new Error('Invalid book record.');
    return read(
      Object.fromEntries(
        Object.entries(entry).map(([key, v]) => [normalized(key), v == null ? '' : Array.isArray(v) ? v.join(', ') : String(v)]),
      ),
    );
  });
}
export function rows(csv: string): Row[] {
  if (/^[{[]/.test(csv.trimStart())) return jsonRows(JSON.parse(csv.trim()));
  const parsed = parse<Record<string, string>>(csv, { header: true, skipEmptyLines: 'greedy', transformHeader: normalized });
  if (parsed.errors.length || !parsed.data.length) throw new Error('Check the CSV headers and row lengths.');
  return parsed.data.map(read);
}
export function matches(row: Row, books: Book[], linked?: string) {
  if (linked) return books.filter((b) => b.id === linked);
  const exact = books.filter((b) => row.isbn && row.isbn === b.isbn);
  if (exact.length) return exact;
  return books.filter(
    (b) =>
      row.author &&
      normalized(b.author) === normalized(row.author) &&
      normalized(b.title) === normalized(row.title) &&
      !(row.isbn && b.isbn && row.isbn !== b.isbn),
  );
}
export function imported(row: Row, provider: string, existing?: Book): Book {
  const b = existing
    ? { ...existing }
    : {
        ...blank(),
        title: row.title,
        author: row.author,
        format: provider === 'Audible' ? 'audio' : provider === 'Kindle' ? 'ebook' : 'physical',
        isbn: row.isbn || null,
        ...(provider === 'Texts' ? row.details : {}),
      };
  b.rating = row.rating ?? b.rating;
  b.status = row.status ?? (row.finished ? 'finished' : b.status);
  b.finished = b.status === 'finished' ? (row.finished ?? b.finished) : null;
  return b;
}

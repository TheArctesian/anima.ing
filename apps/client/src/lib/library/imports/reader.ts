import { parse } from 'papaparse';
import type { Book } from '../catalogue';
import { blank, canonical } from '../catalogue';

export interface Row {
  title: string;
  author: string;
  isbn: string;
  externalId: string;
  status?: string;
  rating?: number;
  finished?: string;
}
const normalized = (s: string) =>
  s
    .toLowerCase()
    .normalize('NFKC')
    .replace(/[^\p{L}\p{N}]/gu, '');
function read(record: Record<string, string>): Row {
  const pick = (...keys: string[]) => keys.map((k) => record[k]?.trim()).find(Boolean) ?? '';
  const title = pick('title', 'booktitle', 'productname', 'producttitle');
  const author = pick('author', 'authors', 'authorname');
  const isbn = pick('isbn13', 'isbn', 'isbnuid').replace(/[^\dX]/gi, '');
  const code = canonical(isbn);
  const externalId =
    pick('bookid', 'asin', 'productasin', 'id', 'uid') ||
    code ||
    (author && title ? normalized(title) + '/' + normalized(author) : '');
  const rating = Number(pick('myrating', 'rating', 'starrating'));
  const finished = pick('dateread', 'finishedat', 'lastdateread', 'datefinished').replaceAll('/', '-').split('T')[0];
  const state = normalized(pick('exclusiveshelf', 'readstatus', 'readingstatus', 'status'));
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
    status: status[state] || undefined,
    rating: rating > 0 && rating <= 5 ? rating : undefined,
    finished: /^\d{4}-\d\d-\d\d$/.test(finished) ? finished : undefined,
  };
}
export function rows(csv: string): Row[] {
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
        format: provider === 'Audible' ? 'audio' : 'physical',
        isbn: row.isbn || null,
      };
  b.rating = row.rating ?? b.rating;
  b.status = row.status ?? (row.finished ? 'finished' : b.status);
  b.finished = b.status === 'finished' ? (row.finished ?? b.finished) : null;
  return b;
}

import type { LibraryBookInput, LibraryScanMutation, LibraryPlacesQuery } from '$lib/hub/generated/graphql';

export type Book = LibraryBookInput;
export type Candidate = LibraryScanMutation['scanLibrary'][number];
export type Shelf = LibraryPlacesQuery['places'][number];
export const orders = {
  written: 'Written',
  firstPublished: 'First published',
  translationYear: 'Translation',
  editionYear: 'Edition release',
  title: 'Title',
  author: 'Author',
  spot: 'Shelf',
};
export type Order = keyof typeof orders;
export function year(n?: number | null) {
  return n ? (n < 0 ? Math.abs(n) + ' BCE' : String(n)) : 'Undated';
}
export function period(book: Book) {
  return (
    (book.approximate && book.written ? 'c. ' : '') + year(book.written) + (book.writtenUntil ? ' – ' + year(book.writtenUntil) : '')
  );
}
export function catalogue(books: Book[], sort: Order | { order: Order; reverse: boolean }, search: string, shelves: Shelf[]) {
  const order = typeof sort === 'string' ? sort : sort.order;
  const direction = typeof sort !== 'string' && sort.reverse ? -1 : 1;
  const location = (b: Book) => [shelves.find((s) => s.id === b.placeId)?.title, b.spot].join(' ');
  const terms = search.toLowerCase().trim().split(/\s+/);
  const key = (b: Book) => (order === 'spot' ? location(b).trim() : b[order]);
  return books
    .filter((b) => {
      const text = [
        b.title,
        b.author,
        b.translator,
        b.isbn,
        b.origin,
        b.synopsis,
        b.notes,
        b.language,
        b.format,
        b.ownership,
        b.status,
        location(b),
      ]
        .join(' ')
        .toLowerCase();
      return terms.every((term) => text.includes(term));
    })
    .sort((a, b) => {
      const x = key(a);
      const y = key(b);
      if (!x || !y) return Number(!x) - Number(!y) || a.title.localeCompare(b.title);
      return (
        direction * (typeof x === 'number' ? x - Number(y) : x.localeCompare(String(y), undefined, { numeric: true })) ||
        a.title.localeCompare(b.title)
      );
    });
}
export function blank(): Book {
  return {
    id: crypto.randomUUID(),
    revision: 0,
    workId: crypto.randomUUID(),
    editionId: crypto.randomUUID(),
    title: '',
    author: '',
    approximate: false,
    origin: '',
    synopsis: '',
    format: 'physical',
    spot: '',
    ownership: 'owned',
    status: 'unread',
    notes: '',
  };
}
export function another(b: Book, level: 'copy' | 'edition' | 'translation'): Book {
  const fresh = blank();
  return {
    ...b,
    id: fresh.id,
    revision: 0,
    ownership: 'owned',
    personId: null,
    lentOn: null,
    status: 'unread',
    finished: null,
    rating: null,
    page: null,
    notes: '',
    ...(level === 'copy' ? {} : { editionId: fresh.editionId, isbn: null, editionYear: null, pages: null }),
    ...(level === 'translation'
      ? { translationId: crypto.randomUUID(), translator: null, language: null, translationYear: null }
      : {}),
  };
}
export function field(row: Candidate, name: string) {
  return row.fields.find((f) => f.name === name)?.value ?? '';
}
export function proposed(row: Candidate): Book {
  return {
    ...blank(),
    title: field(row, 'title'),
    author: field(row, 'author'),
    isbn: field(row, 'isbn') || null,
    translator: field(row, 'translator') || null,
    editionYear: Number(field(row, 'edition_year')) || null,
  };
}
export function prepare(b: Book): Book {
  const physical = b.format === 'physical';
  const translated = b.translator || b.language || b.translationYear;
  const loan = b.ownership === 'lent';
  return {
    ...b,
    isbn: b.isbn?.trim() || null,
    translationId: b.translationId || (translated ? crypto.randomUUID() : null),
    translator: b.translator || null,
    language: b.language || null,
    placeId: physical ? b.placeId : null,
    spot: physical ? b.spot : '',
    personId: loan ? b.personId : null,
    lentOn: loan ? b.lentOn : null,
    finished: (b.status === 'finished' && b.finished) || null,
  };
}

/** One event per bibliographic identity. Multiple copies share its date. */
export function chronology(books: Book[]) {
  const entries = new Map<string, { date: number; label: string; book: Book; key: string }>();
  for (const book of books) {
    const add = (id: string, label: string, date?: number | null) => {
      const key = label + '-' + id;
      if (date && !entries.has(key)) entries.set(key, { date, label, book, key });
    };
    add(book.workId, 'Written', book.written);
    add(book.workId, 'First published', book.firstPublished);
    if (book.translationId) add(book.translationId, 'Translated', book.translationYear);
    add(book.editionId, 'Edition released', book.editionYear);
  }
  return [...entries.values()].sort((a, b) => a.date - b.date);
}

/** Compare a printed ISBN-10 to the canonical ISBN-13 stored by the hub. */
export function canonical(value?: string | null) {
  const raw = value?.replace(/[\s-]/g, '').toUpperCase() ?? '';
  let prefix = raw.slice(0, 12);
  if (/^\d{9}[\dX]$/.test(raw)) {
    if ([...raw].reduce((sum, c, i) => sum + (10 - i) * (c === 'X' ? 10 : Number(c)), 0) % 11) return '';
    prefix = '978' + raw.slice(0, 9);
  } else if (!/^97[89]\d{10}$/.test(raw)) return '';
  const sum = [...prefix].reduce((n, c, i) => n + Number(c) * (i % 2 ? 3 : 1), 0);
  const result = prefix + ((10 - (sum % 10)) % 10);
  return raw.length === 10 || result === raw ? result : '';
}
export function reuseEdition(existing: Book, b: Book): Book {
  return {
    ...another(existing, 'copy'),
    placeId: b.placeId || existing.placeId,
    spot: b.spot,
    page: b.page,
    status: b.status,
    rating: b.rating,
    notes: b.notes,
    finished: b.finished,
  };
}

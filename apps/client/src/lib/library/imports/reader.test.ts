import { expect, it } from 'vitest';
import { blank } from '../catalogue';
import { imported, matches, rows } from './reader';

it('matches by ISBN before normalized author and title and preserves a private journal', () => {
  const [row] = rows(
    'Book Id,Title,Author,ISBN13,My Rating,Date Read,Exclusive Shelf\n42,"Leaf, Stone",Author,"=""9780306406157""",4,2020/02/03,read',
  );
  expect(row).toMatchObject({ isbn: '9780306406157', title: 'Leaf, Stone', externalId: '42', finished: '2020-02-03' });
  const exact = { ...blank(), isbn: row.isbn, notes: 'private' };
  const candidate = { ...blank(), title: 'Leaf Stone', author: 'Author' };
  expect(matches(row, [candidate, exact])).toEqual([exact]);
  expect(matches({ ...row, isbn: '' }, [candidate, exact])).toEqual([candidate]);
  expect(imported(row, 'Goodreads', exact)).toMatchObject({ id: exact.id, status: 'finished', rating: 4, notes: 'private' });
});
it('uses ASIN for an Audible book and preserves the explicit link over a title collision', () => {
  const [row] = rows('ASIN,Product Title,Author Name\nB0001,Another Title,John');
  expect(row.externalId).toBe('B0001');
  const b = imported(row, 'Audible');
  expect(b.format).toBe('audio');
  expect(matches(row, [blank(), b], b.id)).toEqual([b]);
  expect(() => rows('Unknown,Author\nBad,Row')).toThrow();
});
it('retains Texts copy identities and separate historical dates while flagging a bad ISBN', () => {
  const book = {
    id: 'a',
    title: 'Ethics',
    author: 'Author',
    original_date: 'c. 350 BCE',
    translation_date: 1960,
    release_date: 2005,
    isbn: '9780306406157',
    notes: 'margin',
  };
  const [first, second, invalid] = rows(
    JSON.stringify({ version: 1, books: [book, { ...book, id: 'b' }, { ...book, id: 'c', isbn: '9780306406150' }] }),
  );
  expect(first.externalId).not.toBe(second.externalId);
  const saved = imported(first, 'Texts');
  expect(saved).toMatchObject({ written: -350, approximate: true, translationYear: 1960, editionYear: 2005, notes: 'margin' });
  expect(matches(second, [saved])).toEqual([saved]);
  expect(invalid.invalidIsbn).toBe('9780306406150');
  expect(rows(JSON.stringify(book))[0]).toEqual(first);
  expect(() => rows(JSON.stringify({ ...book, original_date: 0 }))).toThrow();
});

it('gives Notebook titles an electronic copy without changing existing formats', () => {
  const [row] = rows('ASIN,Title,Author\nB0001,One,Ada');
  expect(imported(row, 'Kindle').format).toBe('ebook');
  expect(imported(row, 'Kindle', { ...blank(), format: 'physical' }).format).toBe('physical');
});

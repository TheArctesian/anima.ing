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

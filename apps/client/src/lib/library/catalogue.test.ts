import { expect, it } from 'vitest';
import { another, blank, canonical, catalogue, chronology, period, prepare } from './catalogue';

it('orders the work independently of its translation and the print edition', () => {
  const a = { ...blank(), written: -350, approximate: true, translationYear: 1960, editionYear: 2020 };
  const b = { ...blank(), written: 1800, translationYear: 2001, editionYear: 1900 };
  const c = blank();
  expect(period(a)).toBe('c. 350 BCE');
  expect(catalogue([c, b, a], 'written', '', [])).toEqual([a, b, c]);
  expect(catalogue([c, b, a], 'editionYear', '', [])).toEqual([b, a, c]);
  expect(catalogue([c, b, a], 'translationYear', '', [])).toEqual([a, b, c]);
});
it('preserves parent identities without copying the reading journal', () => {
  const b = prepare({ ...blank(), notes: 'private', translator: 'Reader', status: 'finished', isbn: '9780306406157' });
  expect(another(b, 'copy')).toMatchObject({ editionId: b.editionId, notes: '', status: 'unread' });
  const other = another(b, 'edition');
  expect(other.translationId).toBe(b.translationId);
  expect(other.editionId).not.toBe(b.editionId);
  expect(other.isbn).toBeNull();
  expect(another(b, 'translation').translationId).not.toBe(b.translationId);
});
it('clears obsolete shelf, completion and loan fields and preserves zero ratings', () => {
  const b = prepare({ ...blank(), format: 'audio', placeId: 'old', spot: '2', rating: 0, finished: '2026-01-01', personId: 'old' });
  expect(b).toMatchObject({ rating: 0, spot: '', placeId: null, finished: null, personId: null });
});

it('shows a single historical event for each identity across copies', () => {
  const b = prepare({ ...blank(), written: -350, translationYear: 1960, editionYear: 2005 });
  const e = { ...another(b, 'edition'), editionYear: 2026 };
  expect(chronology([b, another(b, 'copy'), e]).map((v) => v.date)).toEqual([-350, 1960, 2005, 2026]);
});

it('links ISBN-10 scans to a stored edition and rejects invalid checksums', () => {
  expect(canonical('0-306-40615-2')).toBe('9780306406157');
  expect(canonical('0-8044-2957-X')).toBe('9780804429573');
  expect(canonical('9780306406150')).toBe('');
});
it('keeps unknown years last across the BCE boundary in either direction', () => {
  const books = [-350, null, 1, -400].map((written) => ({ ...blank(), written }));
  const sorted = (reverse: boolean) => catalogue(books, { order: 'written', reverse }, '', []).map((b) => b.written);
  expect(sorted(false)).toEqual([-400, -350, 1, null]);
  expect(sorted(true)).toEqual([1, -350, -400, null]);
});

import { expect, it } from 'vitest';
import { clippings } from './clippings';
import { diary, same } from './diary';
it('separates Kindle notes from printed passages', () => {
  const entries = clippings(
    'Book (Writer)\r\n- Your Highlight on page 7 | Added yesterday\r\n\r\nA passage\r\n==========\r\nBook (Writer)\n- Your Note on Location 4 | Added today\n\nA thought\n==========',
  );
  expect(entries).toEqual([
    { source: 'Book (Writer)', location: 'page 7', text: 'A passage', note: false },
    { source: 'Book (Writer)', location: 'Location 4', text: 'A thought', note: true },
  ]);
});
it('matches diary entries by film and year and reads the viewing date', () => {
  const [row] = diary('Date,Name,Year,Watched Date\n2022-01-01,Moon,2009,2021-12-31');
  expect(row.finished).toBe('2021-12-31');
  expect(same(row, { title: 'moon', released: 2009 })).toBe(true);
  expect(same(row, { title: 'moon', released: 2020 })).toBe(false);
});

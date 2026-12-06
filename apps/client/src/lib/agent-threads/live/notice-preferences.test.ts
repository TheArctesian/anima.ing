import { expect, it } from 'vitest';
import { allowsCodeNotice, saveNotices, storedNotices } from './notice-preferences';

const day = (hour: number, minute = 0): Date => new Date(2026, 11, 5, hour, minute);

it('preserves the selected events and the overnight quiet interval across reload', () => {
  let saved: string | null = null;
  const storage = { getItem: () => saved, setItem: (_key: string, text: string) => { saved = text; } };
  const defaults = storedNotices(storage);
  expect(allowsCodeNotice(defaults, 'approval', day(22))).toBe(true);
  saveNotices(storage, { ...defaults, events: ['approval', 'question'], quiet: true });
  const settings = storedNotices(storage);
  expect(allowsCodeNotice(settings, 'approval', day(21, 59))).toBe(true);
  expect(allowsCodeNotice(settings, 'question', day(22))).toBe(false);
  expect(allowsCodeNotice(settings, 'approval', day(6, 59))).toBe(false);
  expect(allowsCodeNotice(settings, 'approval', day(7))).toBe(true);
  expect(allowsCodeNotice(settings, 'finished', day(12))).toBe(false);
});

it('mutes every event when off and handles a same-day quiet interval', () => {
  const defaults = storedNotices(undefined);
  expect(allowsCodeNotice({ ...defaults, enabled: false }, 'failed', day(12))).toBe(false);
  const settings = { ...defaults, quiet: true, start: '12:00', end: '13:30' };
  expect(allowsCodeNotice(settings, 'failed', day(11, 59))).toBe(true);
  expect(allowsCodeNotice(settings, 'failed', day(12))).toBe(false);
  expect(allowsCodeNotice(settings, 'failed', day(13, 29))).toBe(false);
  expect(allowsCodeNotice(settings, 'failed', day(13, 30))).toBe(true);
});

it('ignores corrupted values and drops unknown event selections', () => {
  const settings = storedNotices({ getItem: () => '{"events":["unknown","question"],"quiet":true,"start":"25:00"}' });
  expect(settings).toMatchObject({ events: ['question'], start: '22:00', end: '07:00' });
  expect(storedNotices({ getItem: () => '{' })).toEqual(storedNotices(undefined));
});

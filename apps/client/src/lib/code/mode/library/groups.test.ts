import { expect, it } from 'vitest';
import type { Entry } from './catalog';
import { grouped } from './groups';

function entry(key: string, updated: Date | null, pinned = false, model = 'local'): Entry {
  return { key, record: null, raw: null, title: key, model, text: '', details: { title: '', folder: '', archived: false, pinned, updated: updated?.getTime() ?? 0 } };
}

it('groups chats by calendar day, with pinned chats first and no empty group', () => {
  const groups = grouped([
    entry('pinned', new Date(2026, 0, 1), true),
    entry('now', new Date(2026, 11, 23, 0, 0)),
    entry('late', new Date(2026, 11, 22, 23, 59)),
    entry('undated', null),
    entry('unused', null, false, ''),
  ], new Date(2026, 11, 23, 9));
  expect(groups.map(({ label, entries }) => [label, entries.map(({ key }) => key)])).toEqual([
    ['Pinned', ['pinned']], ['Today', ['now', 'unused']], ['Yesterday', ['late']], ['Older', ['undated']],
  ]);
});

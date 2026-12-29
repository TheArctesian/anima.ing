import { expect, it } from 'vitest';
import type { Need } from './home';
import { ordered } from './needs-you';

const need = (id: string, severity: Need['severity'], count = 1): Need => ({ id, severity, page: 'home', count });

it('has one row for one id, in the same order for each order of arrival', () => {
  const sent = [need('update-ready', 'info'), need('a-new-one', 'warning'), need('space-low', 'warning'), need('drive-watch', 'warning', 2), need('drive-watch', 'problem'), need('agent-waiting', 'info')];
  const expected = ['drive-watch', 'space-low', 'a-new-one', 'agent-waiting', 'update-ready'];
  for (const items of [sent, sent.toReversed()]) {
    const { items: rows } = ordered(items);
    expect(rows.map((row) => row.id)).toEqual(expected);
    expect(rows[0]).toMatchObject({ severity: 'problem', count: 2 });
  }
});

it('has at most 16 rows and counts the rest', () => {
  const { items, more } = ordered(Array.from({ length: 20 }, (_, index) => need(`n${String(index)}`, 'info')));
  expect([items.length, more]).toEqual([16, 4]);
});

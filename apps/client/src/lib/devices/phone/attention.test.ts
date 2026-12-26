// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { expect, it } from 'vitest';
import { collect, inbox, type Attention } from './attention';
import NeedsYou from './NeedsYou.svelte';

const now = Date.parse('2026-12-21T12:00:00Z');
const activityAt = '2026-12-21T11:58:00Z';
const request = { id: 'a/b', deviceId: 'one', state: 'needs_you', program: 'codex', title: 'Review changes', activityAt };
const check = { id: 'ping', name: 'Ping', status: 'DOWN', paused: false, lastHeartbeat: { at: activityAt } } as const;
const host = { id: 'two', name: 'Mini', status: 'DOWN', expectedOfflineUntil: null, checks: [check] } as const;
const names = new Map([['one', 'Mini'], ['two', 'Mini']]);
const data: Attention = {
  fleet: [],
  threads: [request, { ...request, id: 'second', deviceId: 'two', program: 'claude_code' }, { ...request, id: 'busy', state: 'working' }],
  devices: [{ ...host, checks: [check, { ...check, id: 'paused', paused: true }] }],
};

it('M2-18: joins by ID, clears answered requests and excludes expected restarts', () => {
  const first = inbox(data, names, now);
  expect(first.total).toBe(3);
  expect([...first.counts]).toEqual([['one', 1], ['two', 2]]);
  const restart = { ...host, checks: [check], expectedOfflineUntil: '2026-12-21T12:01:00Z' };
  expect(inbox({ fleet: [], threads: [], devices: [restart] }, names, now).total).toBe(0);
  expect(inbox({ fleet: [], threads: null, devices: [restart] }, names, now + 61_000).total).toBe(1);
});

it('M2-18: keeps the whole fleet in the inbox when the device list is filtered', async () => {
  const target = document.createElement('div');
  const app = mount(NeedsYou, { target, props: { items: inbox(data, new Map(), now), now, historyReady: true } });
  expect(target.querySelector('summary')?.textContent).toContain('Needs you · 3');
  expect([...target.querySelectorAll('a')].map((a) => a.getAttribute('href'))).toEqual([
    '/code?thread=a%2Fb', '/code?thread=second', '/devices/two',
  ]);
  expect(target.textContent).toContain('2 min');
  await unmount(app);
});

it('R-096: keeps active requests available while the device filters load', async () => {
  const target = document.createElement('div');
  const app = mount(NeedsYou, { target, props: { items: inbox(data, new Map(), now), now, historyReady: false } });
  expect(target.querySelector('details.history')?.hasAttribute('hidden')).toBe(true);
  const requests = target.querySelector('details:not([hidden])');
  expect(requests?.querySelector('summary')?.textContent).toContain('Needs you · 3');
  expect(requests?.querySelectorAll('a')).toHaveLength(3);
  await unmount(app);
});

it('M2-18: follows every cursor and counts overlapping rows once', async () => {
  const first = Array.from({ length: 12 }, (_, i) => ({ id: String(i) }));
  const rows = await collect(async (after) => ({
    nodes: after === null ? first : [{ id: '11' }, { id: '12' }],
    pageInfo: { hasNextPage: after === null, endCursor: 'next' },
  }), () => true);
  expect(rows).toHaveLength(13);
});

it('M2-18: a broken cursor or revoked access discards partial results', async () => {
  const page = { nodes: [request], pageInfo: { hasNextPage: true, endCursor: 'next' } };
  expect(await collect(async () => page, () => true)).toBeNull();
  expect(await collect(async (after) => after === null ? page : null, () => true)).toBeNull();
  expect(await collect(async () => page, () => false)).toBeNull();
});

it('M2-18: counts an active job hold once and drops it at the hub deadline', () => {
  const fleet = [{ id: 'one', name: 'Studio', work: { heldOffUntil: new Date(now + 1000).toISOString() } }];
  const result = inbox({ ...data, fleet }, new Map(), now);
  expect(result.threads[0]?.name).toBe('Studio');
  expect(result.counts.get('one')).toBe(2);
  expect(result.total).toBe(4);
  expect(inbox({ ...data, fleet }, names, now + 1000).holds).toEqual([]);
});

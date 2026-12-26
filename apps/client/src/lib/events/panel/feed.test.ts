// @vitest-environment jsdom
import { beforeEach, expect, it } from 'vitest';
import { DEFAULT_LOG_FILTER } from '../log';
import { LogFeed } from './feed.svelte';
import { NOW, deferredHub, event, page } from './panel.fixture';

let hub: ReturnType<typeof deferredHub>;
let feed: LogFeed;
const ids = () => feed.log?.rows.map((row) => row.id);

beforeEach(() => {
  hub = deferredHub();
  feed = new LogFeed(hub.hub, () => NOW);
});

const push = (over: ReturnType<typeof event>) => {
  hub.push('EventAdded', { eventAdded: over });
};

async function later(): Promise<void> {
  for (let round = 0; round < 5; round += 1) await Promise.resolve();
}

it('LOG-009: an answer to an earlier filter is dropped when a later one has arrived', async () => {
  feed.start();
  feed.setFilter({ ...DEFAULT_LOG_FILTER, since: '1h' });
  hub.pending[1]?.answer(page([event('new', 1)]));
  await later();
  hub.pending[0]?.answer(page([event('old', 1)]));
  await later();
  expect(ids()).toEqual(['new']);
});

it('LOG-009: an older page that arrives after a filter change is dropped', async () => {
  feed.start();
  hub.pending[0]?.answer(page([event('a', 1)], 'c1'));
  await later();
  const older = feed.loadOlder();
  feed.setFilter({ ...DEFAULT_LOG_FILTER, since: '1h' });
  hub.pending[2]?.answer(page([event('b', 1)]));
  await later();
  hub.pending[1]?.answer(page([event('stale', 2)]));
  await older;
  await later();
  expect(ids()).toEqual(['b']);
});

it('LOG-010: an answer that comes after stop() shows nothing', async () => {
  feed.start();
  feed.stop();
  hub.pending[0]?.answer(page([event('a', 1)]));
  await later();
  expect(feed.log).toBeNull();
  expect(hub.listeners('EventAdded')).toBe(0);
});

it('LOG-010: a live event that comes while the page loads joins the page when it arrives', async () => {
  feed.start();
  push(event('live', 0));
  hub.pending[0]?.answer(page([event('a', 1)]));
  await later();
  expect(ids()).toEqual(['live', 'a']);
});

it('LOG-010: a live event held during a filter change is judged by the new filter', async () => {
  feed.start();
  hub.pending[0]?.answer(page([event('a', 1)]));
  await later();
  feed.setFilter({ ...DEFAULT_LOG_FILTER, deviceId: 'd2' });
  push(event('match', 0, { deviceId: 'd2' }));
  push(event('miss', 0, { deviceId: 'd1' }));
  hub.pending[1]?.answer(page([event('b', 1, { deviceId: 'd2' })]));
  await later();
  expect(ids()).toEqual(['match', 'b']);
});

it('LOG-010: a second load does not replay the live events held during the first', async () => {
  feed.start();
  push(event('live', 0));
  hub.pending[0]?.answer(page([event('a', 1)]));
  await later();
  expect(ids()).toEqual(['live', 'a']);
  feed.setFilter({ ...DEFAULT_LOG_FILTER, since: '1h' });
  hub.pending[1]?.answer(page([event('b', 1)]));
  await later();
  expect(ids()).toEqual(['b']);
});

it('LOG-009: a filter change clears the old rows, and a failed reload leaves the error and no stale rows', async () => {
  feed.start();
  hub.pending[0]?.answer(page([event('a', 1)]));
  await later();
  feed.setFilter({ ...DEFAULT_LOG_FILTER, since: '1h' });
  expect(feed.log).toBeNull();
  hub.pending[1]?.answer({ ok: false, error: { code: 'unreachable', message: 'No hub.' } });
  await later();
  expect(feed.error?.message).toBe('No hub.');
  expect(feed.log).toBeNull();
});

it('LOG-011: away from the newest rows, live rows wait and do not move the list; following again puts them in', async () => {
  feed.start();
  hub.pending[0]?.answer(page([event('a', 3)]));
  await later();
  feed.follow(false);
  push(event('b', 2));
  push(event('c', 1));
  expect(ids()).toEqual(['a']);
  expect(feed.waiting.map((row) => row.id)).toEqual(['c', 'b']);
  feed.follow(true);
  expect(ids()).toEqual(['c', 'b', 'a']);
  expect(feed.waiting).toEqual([]);
  expect(feed.fresh).toBe('c');
});

it('LOG-011: a row the filter leaves out is not counted as waiting, and a reload forgets the waiting rows', async () => {
  feed.start();
  hub.pending[0]?.answer(page([event('a', 3)]));
  await later();
  feed.setFilter({ ...DEFAULT_LOG_FILTER, deviceId: 'd2' });
  hub.pending[1]?.answer(page([]));
  await later();
  feed.follow(false);
  push(event('miss', 1, { deviceId: 'd1' }));
  push(event('hit', 1, { deviceId: 'd2' }));
  expect(feed.waiting.map((row) => row.id)).toEqual(['hit']);
  void feed.retry();
  expect(feed.waiting).toEqual([]);
});

it('LOG-009: a late response cannot block or unlock pagination for another filter', async () => {
  feed.start();
  hub.pending[0]?.answer(page([event('old', 2)], 'a'));
  await later();
  const obsolete = feed.loadOlder();
  feed.setFilter({ ...DEFAULT_LOG_FILTER, since: '1h' });
  hub.pending[2]?.answer(page([event('new', 1)], 'b'));
  await later();
  expect(feed.loadingOlder).toBe(false);
  const current = feed.loadOlder();
  expect(hub.pending[3]?.variables['after']).toBe('b');
  hub.pending[1]?.answer({ ok: false, error: { code: 'unreachable', message: 'Old error' } });
  await obsolete;
  expect(feed.loadingOlder).toBe(true);
  expect(feed.olderError).toBeNull();
  await feed.loadOlder();
  expect(hub.pending).toHaveLength(4);
  hub.pending[3]?.answer(page([event('second', 3)]));
  await current;
  expect(ids()).toEqual(['new', 'second']);
  expect(feed.loadingOlder).toBe(false);
});

it('LOG-010: a new filter replaces the failed listener and its warning', async () => {
  feed.start();
  hub.fail('EventAdded', { code: 'unreachable', message: 'Subscription stopped.' });
  expect(feed.liveError).not.toBeNull();
  feed.setFilter({ ...DEFAULT_LOG_FILTER, since: '1h' });
  expect(feed.liveError).toBeNull();
  expect(hub.listeners('EventAdded')).toBe(1);
});

it('LOG-010: reconnecting once keeps the cursor and paused queue without reading the page again', async () => {
  feed.start();
  hub.pending[0]?.answer(page([event('first', 5)], 'remaining'));
  await later();
  feed.follow(false);
  push(event('before', 2));
  hub.fail('EventAdded', { code: 'unreachable', message: 'Lost connection.' });
  feed.retryLive();
  feed.retryLive();
  expect(hub.listeners('EventAdded')).toBe(1);
  expect(hub.subscriptions).toHaveLength(2);
  expect(feed.liveError).toBeNull();
  push(event('after', 1));
  expect(feed.waiting.map(row => row.id)).toEqual(['after', 'before']);
  expect(ids()).toEqual(['first']);
  expect(feed.log?.endCursor).toBe('remaining');
  expect(hub.pending).toHaveLength(1);
  feed.follow(true);
  expect(ids()).toEqual(['after', 'before', 'first']);
});

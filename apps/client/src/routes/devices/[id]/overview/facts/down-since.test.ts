// @vitest-environment jsdom
import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { HeartbeatPage } from '$lib/checks/api';
import type { DeviceStatus } from '$lib/devices/card/card';
import type { HubResult } from '$lib/hub/hub';
import { downRun, readDownSince } from './down-since';
import HealthBrief from './HealthBrief.svelte';

const beat = (minute: number, status: DeviceStatus) => ({ at: `2026-11-05T09:0${String(minute)}:00Z`, status });
const page = (...beats: ReturnType<typeof beat>[]): HubResult<HeartbeatPage> => ({ ok: true, value: { pageInfo: { hasNextPage: false, endCursor: null }, edges: beats.map((each) => ({ node: { ...each, responseTimeMs: null, message: null } })) } });
const FAILED = { ok: false, error: { code: 'unreachable', message: 'No answer.' } } as const;

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

it('a device is down since the first beat of its newest failure, not of an older one', () => {
  expect(downRun([beat(5, 'DOWN'), beat(4, 'DOWN'), beat(3, 'UP'), beat(2, 'DOWN')])).toEqual({ at: beat(4, 'DOWN').at, orEarlier: false });
  expect(downRun([beat(5, 'UP'), beat(4, 'DOWN')])).toBeNull();
  expect(downRun([])).toBeNull();
});

it('a failure that fills all the beats may be older than the first of them', () => {
  expect(downRun([beat(5, 'DOWN'), beat(4, 'DOWN')])).toEqual({ at: beat(4, 'DOWN').at, orEarlier: true });
});

it('with two checks down, the older failure counts', async () => {
  const pages = new Map([['ping', page(beat(5, 'DOWN'), beat(4, 'UP'))], ['web', page(beat(5, 'DOWN'), beat(3, 'DOWN'), beat(2, 'UP'))]]);
  const read = (id: string) => Promise.resolve(pages.get(id) ?? page());
  expect(await readDownSince(read, ['ping', 'web'])).toEqual({ ok: true, value: { at: beat(3, 'DOWN').at, orEarlier: false } });
});

it('a check that cannot be read makes the time unknown, not wrong', async () => {
  const read = (id: string) => Promise.resolve(id === 'web' ? FAILED : page(beat(5, 'DOWN'), beat(4, 'UP')));
  expect((await readDownSince(read, ['ping', 'web'])).ok).toBe(false);
});

async function brief(status: DeviceStatus, answer: Awaited<ReturnType<typeof readDownSince>>): Promise<{ text: string; read: ReturnType<typeof vi.fn> }> {
  const read = vi.fn(() => Promise.resolve(answer));
  app = mount(HealthBrief, {
    target: document.body,
    props: {
      status, day: 0.9, pending: false, unavailable: false, readDownSince: read, now: () => new Date('2026-11-05T09:09:00Z'),
      checks: [{ id: 'ping', status, name: 'Ping' }, { id: 'old', status: 'DOWN', name: 'Old', paused: true }],
      children: createRawSnippet(() => ({ render: () => '<p></p>' })),
    },
  });
  flushSync();
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
  return { text: document.querySelector('summary')?.textContent ?? '', read };
}

it('the Overview says since when a device is down, from the checks that are not paused', async () => {
  const { text, read } = await brief('DOWN', { ok: true, value: { at: beat(4, 'DOWN').at, orEarlier: false } });
  expect(text).toContain('Down since');
  expect(document.querySelector('time')?.getAttribute('datetime')).toBe(beat(4, 'DOWN').at);
  expect(read).toHaveBeenCalledExactlyOnceWith(['ping']);
});

it('the Overview says that the time is unknown when the hub does not answer', async () => {
  expect((await brief('DOWN', FAILED)).text).toContain('Start time unavailable');
});

it('a device that is up asks nothing', async () => {
  const { text, read } = await brief('UP', { ok: true, value: null });
  expect(text).not.toContain('Down since');
  expect(read).not.toHaveBeenCalled();
});

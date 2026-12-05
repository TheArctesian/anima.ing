// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { Hub } from '$lib/hub/hub';
import RunningWork from './RunningWork.svelte';
import { RUNNING_REFRESH_MS } from './running.svelte';

const NOW = new Date('2026-12-05T12:00:00Z');
const NONE = { nodes: [] };

const build = {
  id: 'j1',
  type: 'build',
  kind: 'native',
  projectId: 'p1',
  repository: 'owner/anima-site',
  state: 'RUNNING',
  deviceId: 'd1',
  createdAt: '2026-12-05T11:50:00Z',
  claimedAt: '2026-12-05T11:58:00Z',
  placement: '<b>studio</b>: has cargo',
};

let view: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (view !== undefined) await unmount(view);
  view = undefined;
  vi.useRealTimers();
  document.body.replaceChildren();
});

function hubAnswering(answers: unknown[]): { hub: Hub; asked: () => number } {
  let asked = 0;
  const hub = {
    request: () => {
      const value = answers[Math.min(asked, answers.length - 1)];
      asked += 1;
      return Promise.resolve({ ok: true, value });
    },
  } as unknown as Hub;
  return { hub, asked: () => asked };
}

const page = (running: unknown[]) => ({ queued: NONE, claimed: NONE, preparing: NONE, running: { nodes: running }, finishing: NONE });

async function show(hub: Hub): Promise<void> {
  view = mount(RunningWork, { target: document.body, props: { hub, now: NOW } });
  await tick();
  await Promise.resolve();
  flushSync();
}

it('PRO-026: a build that runs is a row of Running now that opens its machine', async () => {
  await show(hubAnswering([page([build])]).hub);
  const section = document.querySelector('section');
  expect(section?.getAttribute('aria-labelledby')).not.toBeNull();
  const link = document.querySelector('a');
  expect(link?.getAttribute('href')).toBe('/devices/d1');
  expect(link?.textContent).toContain('anima-site');
  expect(link?.textContent).toContain('Building · 2 min');
});

it('MCP-008: the placement line is the tooltip as plain text, never markup', async () => {
  await show(hubAnswering([page([build])]).hub);
  const link = document.querySelector('a');
  expect(link?.getAttribute('title')).toBe('<b>studio</b>: has cargo');
  expect(link?.querySelector('b')).toBeNull();
});

it('PRO-026: when nothing waits or runs, the area shows nothing', async () => {
  await show(hubAnswering([page([])]).hub);
  expect(document.body.textContent.trim()).toBe('');
  expect(document.querySelector('section')).toBeNull();
});

it('PRO-052: the list asks the hub again while the window shows, and an ended build leaves the area', async () => {
  vi.useFakeTimers();
  const { hub, asked } = hubAnswering([page([build]), page([])]);
  await show(hub);
  expect(document.querySelector('a')).not.toBeNull();
  await vi.advanceTimersByTimeAsync(RUNNING_REFRESH_MS);
  flushSync();
  expect(asked()).toBe(2);
  expect(document.querySelector('section')).toBeNull();
});

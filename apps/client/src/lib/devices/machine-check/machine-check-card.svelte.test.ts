// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { MachineCheck } from './api';
import MachineCheckCard from './MachineCheckCard.svelte';

let clock = new Date('2026-12-29T12:00:00Z');
let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.useRealTimers();
});

function report(outOfDate: boolean, ...states: readonly [string, string][]): HubResult<MachineCheck> {
  const checks = states.map(([title, state]) => ({ id: `os.${title}`, title, state, help: `https://www.anima.ing/support#os-${title}` }));
  return { ok: true, value: { checkedAt: '2026-12-29T11:55:00Z', outOfDate, checks } as MachineCheck };
}

const failure = (code: string) => ({ ok: false, error: { code, message: 'No answer.' } }) as unknown as HubResult<MachineCheck | null>;

async function open(...answers: HubResult<MachineCheck | null>[]): Promise<void> {
  const read = vi.fn(() => Promise.resolve(answers.length > 1 ? (answers.shift() as HubResult<MachineCheck | null>) : (answers[0] as HubResult<MachineCheck | null>)));
  app = mount(MachineCheckCard, { target: document.body, props: { read, deviceId: 'd1', now: () => clock } });
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
}

const rows = () => [...document.querySelectorAll('li')].map((row) => [...row.children].map((cell) => cell.textContent));

it('AOS-048: problems come first, each state has its words, and only a check that is not OK has a help link', async () => {
  await open(report(false, ['Disk', 'OK'], ['Clock', 'COULD_NOT_CHECK'], ['Docker', 'PROBLEM'], ['Later', 'A_LATER_STATE']));
  expect(rows()).toEqual([['Docker', 'Problem', 'Help'], ['Clock', 'Could not check', 'Help'], ['Later', 'Unknown', 'Help'], ['Disk', 'OK']]);
  expect(document.querySelector('a')?.href).toBe('https://www.anima.ing/support#os-Docker');
});

it('AOS-048: an old report says that it is out of date', async () => {
  await open(report(true, ['Disk', 'OUT_OF_DATE']));
  expect(document.body.textContent).toContain('Out of date. Last checked');
  expect(rows()).toEqual([['Disk', 'Out of date', 'Help']]);
});

it('AOS-048: a read that fails later takes the old OK away', async () => {
  await open(report(false, ['Disk', 'OK']), failure('network'));
  expect(rows()).toEqual([['Disk', 'OK']]);
  await vi.advanceTimersByTimeAsync(60_000);
  flushSync();
  expect(rows()).toEqual([]);
  expect(document.querySelector('[role="status"]')?.textContent).toContain('could not be read');
});

it('AOS-048: an app that returns after hours shows no old OK while it reads again', async () => {
  await open(report(false, ['Disk', 'OK']));
  clock = new Date('2026-12-29T15:00:00Z');
  document.dispatchEvent(new Event('visibilitychange'));
  flushSync();
  expect(rows()).toEqual([]);
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
  expect(rows()).toEqual([['Disk', 'OK']]);
});

it('AOS-048: an older hub draws no card, and a device with no checks says so', async () => {
  await open(failure('unserved'));
  expect(document.querySelector('section')).toBeNull();
  if (app !== undefined) await unmount(app);
  await open({ ok: true, value: null });
  expect(document.body.textContent).toContain('has sent no checks');
});

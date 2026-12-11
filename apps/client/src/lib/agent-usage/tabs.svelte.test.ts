// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { agentUsageApi } from './api';
import { ANSWER, DEVICES, fakeUsageHub, type FakeUsageHub } from './agent-usage.fixture';
import AgentUsageScreen from './AgentUsageScreen.svelte';
import { DEFAULT_QUERY, usageRequest, type UsageQuery } from './query';
import { UsageStore } from './store.svelte';

vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;
let hub: FakeUsageHub;
let changes: UsageQuery[];
const NOW = new Date('2026-11-17T10:00:00Z');

beforeEach(() => {
  installAnimations();
  hub = fakeUsageHub();
  changes = [];
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function open(query: UsageQuery = DEFAULT_QUERY, hostedLine?: string, charges?: { of: (id: string) => ReadonlyMap<string, number> | undefined }): Promise<UsageStore> {
  const store = new UsageStore(agentUsageApi(hub).read);
  const reading = store.load(usageRequest(query, NOW));
  app = mount(AgentUsageScreen, {
    target: document.body,
    props: { store, query, hostedLine, charges, now: () => NOW, onQueryChange: (next: UsageQuery) => changes.push(next), onRetry: () => void store.load(usageRequest(query, NOW)) },
  });
  flushSync();
  await reading;
  flushSync();
  return store;
}

const text = () => document.body.textContent;
const table = (label: string) => [...document.querySelectorAll('table')].find((each) => each.querySelector('caption')?.textContent === label);
const lines = (label: string) => [...(table(label)?.querySelectorAll('tbody tr') ?? [])];
const cells = (line: Element | undefined) => [...(line?.querySelectorAll('td') ?? [])].map((cell) => cell.textContent.trim());
const go = (label: string) => {
  [...document.querySelectorAll<HTMLElement>('[role="tab"]')].find((each) => each.textContent.trim().startsWith(label))?.click();
  flushSync();
};

it('UI-015: a device line has the logo of its system, named for a screen reader', async () => {
  await open();
  go('Device');
  const [box, mac] = lines('By device');
  expect(box?.querySelector('.os')?.getAttribute('aria-label')).toMatch(/Ubuntu/);
  expect(mac?.querySelector('.os')?.getAttribute('aria-label')).toBe('macOS');
});

it('AIS-024: each device that reports has a line; one whose daemon sends no counts has its state and no number', async () => {
  await open();
  go('Device');
  const [box, mac, nas] = lines('By device');
  expect(box?.querySelector('th')?.textContent).toContain("gpu-box");
  expect(box?.querySelector('th')?.textContent).toContain("Turned off in the daemon's settings");
  expect(cells(box)).toEqual([]);
  expect(mac?.querySelector('th')?.textContent).toContain('Reads sessions');
  expect(cells(mac)).toEqual(['17', '169', '19.3k', '$12.40']);
  expect(nas?.querySelector('th')?.textContent).toContain("Runs as a system unit: it cannot see a user's sessions");
});

it('MET-032: a device row with a battery shows its charge and its low warning; a row with none shows nothing new', async () => {
  const laptop = { state: 'READING' as const, device: { id: 'd-mac', name: 'mac-mini', os: 'MACOS' as const, distribution: null, batteries: [{ name: 'InternalBattery-0', state: 'DISCHARGING' as const }] } };
  hub = fakeUsageHub({ ...ANSWER, states: DEVICES.map((each) => (each.device.id === laptop.device.id ? laptop : each)) });
  await open(DEFAULT_QUERY, undefined, { of: (id) => (id === laptop.device.id ? new Map([['InternalBattery-0', 9]]) : undefined) });
  go('Device');
  const [box, mac] = lines('By device');
  const battery = mac?.querySelector('[role="meter"]');
  expect(battery?.textContent).toContain('9 %');
  expect(battery?.getAttribute('aria-valuetext')).toBe('9 %, very low, on battery');
  expect(battery?.classList.contains('low')).toBe(true);
  expect(box?.querySelector('.battery')).toBeNull();
});

it('AU-14: the repositories are a tab, newest use first with their last use, and a line limits the page to its repository', async () => {
  await open();
  go('Repository');
  const names = lines('By repository').map((line) => [line.querySelector('.name')?.textContent, line.querySelector('.detail')?.textContent]);
  expect(names).toEqual([
    ['All repositories', '30 days'],
    ['acme/anima', 'last use today'],
    ['acme/blog', 'last use 3 days ago'],
    ['No repository', 'last use today'],
  ]);
  const buttons = [...document.querySelectorAll<HTMLButtonElement>('tbody th button')];
  expect(buttons).toHaveLength(3);
  expect(lines('By repository')[0]?.getAttribute('aria-selected')).toBe('true');
  buttons[2]?.click();
  expect(changes.at(-1)).toEqual({ ...DEFAULT_QUERY, repository: 'github.com/acme/blog' });
});

it('the list of repositories stays whole when one is chosen: it is read with no repository in the filter', async () => {
  await open({ ...DEFAULT_QUERY, repository: 'github.com/acme/blog' });
  go('Repository');
  const asked = hub.asked[0] as { filter: Record<string, string>; everything: Record<string, string> };
  expect(asked.filter['repository']).toBe('github.com/acme/blog');
  expect(asked.everything['repository']).toBeUndefined();
  const chosen = lines('By repository').find((line) => line.getAttribute('aria-selected') === 'true')?.querySelector('.name');
  expect(chosen?.textContent).toBe('acme/blog');
  expect(chosen?.getAttribute('title')).toBe('github.com/acme/blog');
});

it('the repositories that the hub left out are counted, only when there are some', async () => {
  await open();
  go('Repository');
  expect(text()).not.toContain('not shown');
  if (app !== undefined) await unmount(app);
  hub.answer = { ...ANSWER, repositoriesLeftOut: 40 };
  await open();
  go('Repository');
  expect(text()).toContain('40 more groups are not shown. The totals count them.');
});

it('AIS-025, AIS-026: a line gives its sessions in a tip, newest use first, a recent one marked, and never says one runs now', async () => {
  await open();
  go('Device');
  lines('By device')[1]?.querySelector<HTMLButtonElement>('button.count')?.click();
  flushSync();
  const tip = document.querySelector('[data-row-sessions]');
  const items = [...(tip?.querySelectorAll('li') ?? [])];
  expect(items).toHaveLength(2);
  expect(items[0]?.textContent).toContain('acme/anima');
  expect(items[0]?.textContent).toContain('12 minutes ago');
  expect(items[0]?.querySelector('.recent')?.textContent).toBe('Recent');
  expect(items[1]?.querySelector('.recent')).toBeNull();
  expect(items[1]?.textContent).toContain('No price');
  expect(tip?.textContent).not.toMatch(/running|runs now/i);
});

it('AIS-025: sessions the hub did not send are counted in the tip', async () => {
  hub.answer = { ...ANSWER, sessionsLeftOut: 3 };
  await open();
  lines('By model')[0]?.querySelector<HTMLButtonElement>('button.count')?.click();
  flushSync();
  expect(document.querySelector('[data-row-sessions]')?.textContent).toContain('3 older sessions are left out');
});

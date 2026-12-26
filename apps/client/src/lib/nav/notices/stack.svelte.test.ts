// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { hostingSetup, settleHostingSetup } from '$lib/desktop/applications/setup.svelte';
import { daemonInstalledNow } from '$lib/desktop/daemon/state.svelte';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubStatus } from '$lib/hub/hub';
import { fromStore, writable } from 'svelte/store';
import { runs } from '$lib/motion/engine.fixture';
import ToastStack from './ToastStack.svelte';

vi.mock('$lib/hub/context', () => ({
  useHub: () => ({ status, address: { origin: 'https://hub.invalid' } }),
}));
vi.mock('$lib/updates/UpdateNotices.svelte', () => ({ default: () => undefined }));
vi.mock('motion', async (original) => ({
  ...(await original<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const now = new Date('2026-12-20T11:00:00Z');
const connected: HubStatus = { connection: 'connected', lastContactAt: now };
const unreachable: HubStatus = { connection: 'unreachable', lastContactAt: now };
const connection = writable(connected);
const status = fromStore(connection);
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  daemonInstalledNow.shown = false;
  settleHostingSetup();
  document.body.replaceChildren();
  delete document.documentElement.dataset['motion'];
  runs.length = 0;
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

function show() {
  installAnimations();
  connection.set(connected);
  daemonInstalledNow.shown = true;
  app = mount(ToastStack, { target: document.body, props: { now } });
  flushSync();
  // The network notice stays last, whatever notices stand between the two.
  const regions = [...document.querySelectorAll<HTMLElement>('[role="status"]')];
  const installed = regions[0];
  const warning = regions.at(-1);
  if (!installed || !warning) throw new Error('Missing announcement regions');
  return { installed, warning };
}

it('dismisses just this outage and reuses its atomic live region after recovery (NET-004)', async () => {
  const { installed, warning } = show();
  expect(warning.getAttribute('aria-atomic')).toBe('true');
  expect(warning.textContent?.trim()).toBe('');
  connection.set({ ...unreachable });
  flushSync();
  expect(warning.textContent).toContain('We can’t reach your hub');
  warning.querySelector('button')?.click();
  await vi.waitFor(() => expect(warning.textContent?.trim()).toBe(''));
  connection.set({ ...unreachable });
  flushSync();
  expect(warning.textContent?.trim()).toBe('');
  expect(installed.textContent).toContain('Your daemon is installed');
  connection.set(connected);
  flushSync();
  connection.set({ ...unreachable });
  flushSync();
  expect(warning.isConnected).toBe(true);
  expect(warning.textContent).toContain('We can’t reach your hub');
});

it.each(['full', 'reduce'])('keeps the network warning visible through resize with %s motion (MOT-040)', (choice) => {
  document.documentElement.dataset['motion'] = choice;
  let resize: () => void = vi.fn();
  vi.stubGlobal('ResizeObserver', class {
    constructor(layout: () => void) { resize = layout; }
    observe = vi.fn();
    disconnect = vi.fn();
  });
  const { installed, warning } = show();
  const cards = installed.parentElement;
  const limit = document.querySelector('.limit');
  if (!cards || !limit) throw new Error('Missing toast viewport');
  let room = 100;
  Object.defineProperty(limit, 'offsetHeight', { get: () => room });
  cards.style.rowGap = '8px';
  for (const row of [installed, warning]) {
    vi.spyOn(row, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 200, 60));
  }
  connection.set({ ...unreachable });
  flushSync();
  resize();
  flushSync();
  expect(runs.length).toBe(choice === 'full' ? 1 : 0);
  expect(installed.hasAttribute('data-folded')).toBe(true);
  expect(warning.hasAttribute('data-folded')).toBe(false);
  const toggle = document.querySelector<HTMLButtonElement>('button[aria-controls]');
  if (!toggle) throw new Error('Missing expansion control');
  expect(document.getElementById(toggle.getAttribute('aria-controls') ?? '')?.contains(installed)).toBe(true);
  expect(toggle.getAttribute('aria-expanded')).toBe('false');
  expect(toggle.textContent).toContain('Show 1 more');
  toggle.click();
  flushSync();
  expect(toggle.getAttribute('aria-expanded')).toBe('true');
  expect(toggle.textContent).toContain('Show fewer');
  room = 128;
  resize();
  flushSync();
  expect(toggle.isConnected).toBe(false);
  expect(installed.hasAttribute('data-folded')).toBe(false);
  room = 50;
  resize();
  flushSync();
  expect(cards.hasAttribute('data-scroll')).toBe(true);
  expect(document.querySelector('button[aria-controls]')?.getAttribute('aria-expanded')).toBe('false');
});

it('keeps installation and outage announcements when hosting setup is dismissed (DS-02)', async () => {
  hostingSetup.problem = 'The setup stopped before it finished.';
  const { installed, warning } = show();
  connection.set({ ...unreachable });
  flushSync();
  const setup = [...document.querySelectorAll('[role="status"]')].find(region =>
    region.textContent?.includes('This computer does not host applications yet'));
  expect(setup?.textContent).toContain('Set up hosting');
  const close = setup?.querySelector<HTMLButtonElement>('button[aria-label="Close"]');
  if (!close) throw new Error('Missing hosting setup dismissal');
  close.click();
  await vi.waitFor(() => expect(setup?.textContent?.trim()).toBe(''));
  expect(hostingSetup.problem).toBeNull();
  expect(installed.textContent).toContain('Your daemon is installed');
  expect(warning.textContent).toContain('We can’t reach your hub');
});

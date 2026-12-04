// @vitest-environment jsdom
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { endTransitionsAtOnce } from '$lib/devices/transitions.fixture';
import NightlyRow from './NightlyRow.svelte';

vi.mock('$lib/platform/platform', () => ({ capabilities: () => ({ webViewTabs: true }) }));

const MAC = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)';
const LINUX = 'Mozilla/5.0 (X11; Linux x86_64)';

endTransitionsAtOnce();
let app: ReturnType<typeof mount> | undefined;
const invoke = vi.fn<(command: string, args?: unknown) => unknown>();

beforeEach(() => {
  vi.stubEnv('DEV', false);
  vi.stubEnv('VITE_ANIMA_LOCAL_BUILD', undefined);
  vi.stubGlobal('isTauri', true);
  invoke.mockReset();
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  clearMocks();
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
});

async function show(userAgent: string, installed: string): Promise<void> {
  vi.stubGlobal('navigator', { userAgent });
  invoke.mockImplementation((command) => {
    if (command === 'plugin:app|identifier') return installed;
    if (command === 'system_browser_open') return null;
    throw new Error('Unexpected shell command');
  });
  mockIPC(invoke);
  app = mount(NightlyRow, { target: document.body });
  flushSync();
  await Promise.resolve();
  flushSync();
}

const toggle = () => document.querySelector<HTMLButtonElement>('button[role="switch"][aria-label="Nightly updates"]');
const button = (label: string) => [...document.querySelectorAll('button')].find((node) => node.textContent.trim() === label);

it.each([
  [MAC, 'ing.anima.desktop', { checked: false, target: 'Nightly' }, 'https://nightly-releases.anima.ing/Anima.dmg'],
  [MAC, 'ing.anima.desktop.nightly', { checked: true, target: 'Stable' }, 'https://releases.anima.ing/Anima.dmg'],
  [LINUX, 'ing.anima.desktop', { checked: false, target: 'Nightly' }, 'https://nightly-releases.anima.ing/Anima-x86_64.AppImage'],
  [LINUX, 'ing.anima.desktop.nightly', { checked: true, target: 'Stable' }, 'https://releases.anima.ing/Anima-x86_64.AppImage'],
] as const)('B8p: %s with %s guides the switch through a separate installer', async (agent, installed, { checked, target }, url) => {
  await show(agent, installed);
  await vi.waitFor(() => {
    flushSync();
    expect(toggle()?.getAttribute('aria-checked')).toBe(String(checked));
  });
  toggle()?.click();
  flushSync();
  expect(toggle()?.getAttribute('aria-checked')).toBe(String(checked));
  expect(button(`Download ${target}`)).toBeDefined();
  expect(invoke.mock.calls.slice(1)).toEqual([]);
  button(`Download ${target}`)?.click();
  await vi.waitFor(() => expect(invoke.mock.calls.slice(1)).toEqual([['system_browser_open', { url }]]));
  expect(toggle()?.getAttribute('aria-checked')).toBe(String(checked));
});

it('B8p: unsupported Linux builds offer no switch or installer', async () => {
  await show('Mozilla/5.0 (X11; Linux aarch64)', 'ing.anima.desktop');
  expect(toggle()).toBeNull();
});

it('B8p: trial bundles offer no switch or installer', async () => {
  vi.stubEnv('VITE_ANIMA_LOCAL_BUILD', '1');
  await show(MAC, 'ing.anima.desktop');
  expect(toggle()).toBeNull();
});

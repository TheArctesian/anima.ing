// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import { markHosted } from '$lib/hosted/mark';
import OpenPages from './OpenPages.svelte';

const origin = 'https://hub.invalid';
const off = { projects: false, library: false, vpnOn: false, builds: false, publishing: false, exit: false };
const flags = $state({ ...off });
vi.mock('../store.svelte', () => ({
  useExtensions: () => ({
    isOn: (key: 'projects' | 'library') => flags[key],
    get vpnOn() { return flags.vpnOn; },
  }),
}));
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ address: { origin } }) }));
vi.mock('$lib/builds/publishing.svelte', () => ({ usePublishing: () => ({ get on() { return flags.publishing; } }) }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => ({ builds: flags.builds }) }));
vi.mock('$lib/desktop/link/exit', () => ({ supportsExit: () => flags.exit }));

const show = useScreen();
beforeEach(() => {
  const storage = new Map<string, string>();
  vi.stubGlobal('localStorage', {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => storage.set(key, value),
  });
  Object.assign(flags, off);
});

function links() {
  flushSync();
  return [...document.querySelectorAll('section li a')].map(link => [link.textContent.trim(), link.getAttribute('href')]);
}

it('MOB-010: a hosted phone opens enabled extensions and removes the section when both are off', () => {
  markHosted(localStorage, origin);
  flags.publishing = true;
  flags.vpnOn = true;
  show(OpenPages, {});
  expect(document.querySelector('section')).toBeNull();
  flags.library = true;
  expect(links()).toEqual([['Library', '/library']]);
  expect(document.querySelector('section[aria-labelledby="open-pages"] h2#open-pages')?.textContent).toBe('Open');
  flags.projects = true;
  expect(links()).toEqual([['Projects', '/projects'], ['Library', '/library']]);
  flags.library = false;
  flags.projects = false;
  flushSync();
  expect(document.querySelector('section')).toBeNull();
});

it('R-222: a mark for another hub cannot hide the current hub VPN settings link', () => {
  markHosted(localStorage, 'https://other.invalid');
  show(OpenPages, {});
  expect(links()).toEqual([['Hub VPN', '/settings#settings-vpn']]);
  flags.vpnOn = true;
  expect(links()).toEqual([['Hub VPN', '/settings#settings-vpn']]);
  flags.exit = true;
  expect(links()).toEqual([['System VPN', '/vpn'], ['Hub VPN', '/settings#settings-vpn']]);
});

it('BLD-080: a narrow desktop loses its Builds link when publishing becomes unavailable', () => {
  markHosted(localStorage, origin);
  flags.builds = true;
  show(OpenPages, {});
  expect(links()).toEqual([]);
  flags.publishing = true;
  expect(links()).toEqual([['Builds', '/builds']]);
  flags.publishing = false;
  expect(links()).toEqual([]);
  expect(document.querySelector('section')).toBeNull();
});

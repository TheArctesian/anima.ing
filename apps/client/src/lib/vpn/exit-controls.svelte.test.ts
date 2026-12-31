// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { LinkDevice } from '$lib/link/api';
import { latency, write } from './runtime/preferences';
import { rentals, update } from './runtime/rentals';
import { settings } from './runtime/settings';
import CloudExit from './exits/CloudExit.svelte';
import Profiles from './exits/Profiles.svelte';
import Protection from './exits/Protection.svelte';
import Traffic from './exits/Traffic.svelte';

const fixture = vi.hoisted(() => ({
  origin: 'https://vpn-controls.invalid',
  cloud: vi.fn(), changeExit: vi.fn(), readLink: vi.fn(), requestExit: vi.fn(),
}));
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ address: { origin: fixture.origin } }) }));
vi.mock('$lib/desktop/link/exit', () => ({ cloud: fixture.cloud, changeExit: fixture.changeExit }));
vi.mock('$lib/desktop/link/shell', () => ({ readLink: fixture.readLink }));
vi.mock('$lib/link/api', () => ({ requestExit: fixture.requestExit }));

let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  localStorage.clear();
  vi.resetAllMocks();
});

function button(name: string) {
  const found = [...document.querySelectorAll('button')].find(item => item.textContent.trim() === name);
  if (!found) throw new Error('Missing action: ' + name);
  return found;
}

it('LINK-EXIT-CLOUD dismisses only the unconfirmed reminder and keeps the key needed by another rental', () => {
  const { origin } = fixture;
  write(origin, '.vault', 'yes');
  const row = { start: Date.now(), expiry: 0, onDisconnect: true, monthly: 7, label: 'example', name: 'Workshop', id: 'active' };
  update(origin, row.id, row);
  update(origin, 'pending:desk', { ...row, id: 'pending:desk', label: 'desk', name: 'Desk', failed: true });
  const enroll = vi.fn(), created = vi.fn();
  app = mount(CloudExit, { target: document.body, props: { selected: undefined, canRent: false, ordering: false, enroll, created } });
  flushSync();
  expect(document.body.textContent).toContain('Unconfirmed purchase');
  expect(document.body.textContent).toContain('cleanup failed');
  button('Dismiss unconfirmed order').click();
  flushSync();
  expect(rentals(origin)).toEqual([row]);
  expect(document.body.textContent).toContain('Workshop');
  expect(document.body.textContent).not.toContain('Unconfirmed purchase');
  const forget = button('Forget saved key');
  expect(forget.getAttribute('aria-disabled')).toBe('true');
  forget.click();
  expect(fixture.cloud).not.toHaveBeenCalled();
  expect(enroll).not.toHaveBeenCalled();
  expect(created).not.toHaveBeenCalled();
});

function showProfiles() {
  const nodes: LinkDevice[] = ['Desk', 'Studio'].map(name => ({
    name, key: name, fingerprint: 'id-' + name, path: 'DIRECT', address: 'fd00::1', relay: null, expiresAt: null, streams: 0,
  }));
  const save = vi.fn();
  app = mount(Profiles, { target: document.body, props: {
    inventory: new Map<string, string>(), nodes, locations: [], profiles: { quick: 'away', 'trust.Desk': 'on' }, locked: false, save,
  } });
  flushSync();
  const quick = document.querySelector<HTMLSelectElement>('[aria-label="Quick Connect preference"]');
  expect(quick?.selectedOptions[0]?.textContent).toBe('Saved node offline');
  return save;
}

it('LINK-EXIT discards the failed peer’s previous time and selects a fresh measurement without connecting', async () => {
  write(fixture.origin, '.rtt.Desk', Date.now() + '/1');
  expect(latency(fixture.origin, 'Desk')).toBe(1);
  fixture.readLink.mockResolvedValue({ ok: true, value: { publicKey: 'local' } });
  fixture.requestExit.mockRejectedValueOnce(new Error('offline')).mockResolvedValueOnce('sample-offer');
  fixture.changeExit.mockResolvedValue({ traffic: { latency: 42 } });
  const save = showProfiles();
  button('Measure and select fastest').click();
  await vi.waitFor(() => expect(document.querySelector('[role="status"]')?.textContent).toBe('Studio · 42 ms'));
  expect(fixture.requestExit.mock.calls.map(call => call.slice(1))).toEqual([['Desk', 'local'], ['Studio', 'local']]);
  expect(fixture.changeExit).toHaveBeenCalledExactlyOnceWith('measure', 'sample-offer');
  expect(latency(fixture.origin, 'Desk')).toBe(0);
  expect(save).toHaveBeenCalledExactlyOnceWith({ quick: 'fastest', 'trust.Desk': 'on' });
});

it('LINK-EXIT keeps the saved preference when the local Link key is missing', async () => {
  fixture.readLink.mockResolvedValue({ ok: false });
  const save = showProfiles();
  button('Measure and select fastest').click();
  await vi.waitFor(() => expect(document.querySelector('[role="status"]')?.textContent).toBe('Connect this computer to Link first.'));
  expect(save).not.toHaveBeenCalled();
  expect(fixture.requestExit).not.toHaveBeenCalled();
  expect(fixture.changeExit).not.toHaveBeenCalled();
});

it('LINK-EXIT preserves DNS and application exceptions when editing bypass destinations and opting into IP lookup', () => {
  const profiles = { dns: '192.0.2.1', apps: 'Editor, Notes', killSwitch: 'on' };
  const save = vi.fn();
  const props = $state({ profiles: { ...profiles } as Record<string, string>, locked: false, save });
  save.mockImplementation((value: Record<string, string>) => { props.profiles = value; });
  app = mount(Protection, { target: document.body, props });
  flushSync();
  const field = document.querySelector<HTMLInputElement>('[aria-label="Bypass destinations"]');
  const lookup = [...document.querySelectorAll('input[type="checkbox"]')].find(item => item.closest('label')?.textContent.includes('Show public IP'));
  if (!field || !(lookup instanceof HTMLInputElement)) throw new Error('Missing VPN settings');
  expect(lookup.checked).toBe(false);
  field.value = '192.0.2.0/24, 198.51.100.5';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect(save).toHaveBeenCalledExactlyOnceWith({ ...profiles, bypass: field.value });
  lookup.click();
  flushSync();
  expect(save).toHaveBeenLastCalledWith({ ...profiles, bypass: field.value, publicIp: 'on' });
  expect(settings(props.profiles)).toEqual({
    killSwitch: true, autoReconnect: true, publicIp: true, dns: profiles.dns, apps: ['Editor', 'Notes'],
    bypass: ['192.0.2.0/24', '198.51.100.5'],
  });
  expect(fixture.changeExit).not.toHaveBeenCalled();
});

it('LINK-EXIT bounds the address check, hides the address after opt-out and ignores duplicate chart samples', () => {
  const props = $state({ sample: { seconds: 10, download: 400, upload: 800, address: '' }, lookup: true });
  app = mount(Traffic, { target: document.body, props });
  flushSync();
  expect(document.body.textContent).toContain('Checking…');
  props.sample = { seconds: 11, download: 600, upload: 900, address: '' };
  flushSync();
  expect(document.body.textContent).toContain('Unavailable');
  expect(document.body.textContent).toContain('200 B/s');
  const chart = document.querySelector('[aria-label="Recent download and upload rates"]');
  const channels = () => [...document.querySelectorAll('polyline')].map(line =>
    line.getAttribute('points')?.split(' ').map(pair => Number(pair.split(',')[1])) ?? [],
  );
  expect(chart?.getAttribute('role')).toBe('img');
  const rates = channels();
  expect(rates.map(series => series.length)).toEqual([2, 2]);
  expect(rates[0][1]).toBeLessThan(rates[1][1]);
  expect(rates[1][1]).toBeLessThan(rates[1][0]);
  props.sample = { ...props.sample, address: '192.0.2.2' };
  flushSync();
  expect(document.body.textContent).toContain('192.0.2.2');
  expect(channels()).toEqual(rates);
  props.lookup = false;
  props.sample = { ...props.sample, seconds: 12, download: 0, upload: 0 };
  flushSync();
  expect(document.body.textContent).toContain('Connected time');
  expect(document.body.textContent).not.toContain('192.0.2.2');
  expect(document.body.textContent).toContain('↓ 0 B/s');
  expect(document.body.textContent).toContain('↑ 0 B/s');
  expect(channels()).toEqual(rates.map(series => [...series, series[0]]));
});

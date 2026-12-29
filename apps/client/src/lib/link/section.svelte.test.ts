// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubResult } from '$lib/hub/hub';
import type { LinkApi, LinkDevice, LinkRelay } from './api';
import { timeText } from './devices';
import InviteCode from './InviteCode.svelte';
import LinkDevicesSection from './LinkDevicesSection.svelte';

vi.mock('$lib/hub/context', () => ({ useHub: () => ({ request: vi.fn().mockResolvedValue({ ok: true, value: { updates: { hubVersion: '0.8.1' } } }), address: { origin: 'http://127.0.0.1:4000' } }) }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const SECTION = { id: 'settings-link-devices', title: 'Devices on the link', icon: 'carbon:remote-connection' as const, description: 'The devices.' };
const LAPTOP: LinkDevice = { key: 'key-laptop', fingerprint: 'ab12-cd34', name: 'laptop', address: '100.64.0.2', path: 'RELAYED', relay: 'fra', expiresAt: null, streams: 1 };
const PHONE: LinkDevice = { ...LAPTOP, key: 'key-phone', fingerprint: 'ef56-7890', name: 'phone', path: 'DIRECT', relay: null };
const INVITE = 'anima-invite.1.aW52aXRl';
const NOW = new Date('2026-11-15T10:00:00Z');

let app: ReturnType<typeof mount> | undefined;

const SHARED = { name: 'fra', nodes: ['derp1.example', 'derp2.example:8443'], kind: 'SHARED' } as const;
const OWN = { name: 'relay-a.example.net', nodes: ['relay-a.example.net'], kind: 'OWN' } as const;
const ON_SHARED: LinkRelay = { relay: { ...SHARED, nodes: [...SHARED.nodes] }, next: null, moveStartedAt: null };

function fakeApi(devices: HubResult<readonly LinkDevice[]>[], relay: HubResult<LinkRelay> = { ok: true, value: ON_SHARED }) {
  const api = {
    relay: vi.fn<LinkApi['relay']>(() => Promise.resolve(relay)),
    devices: vi.fn<LinkApi['devices']>(),
    invite: vi.fn<LinkApi['invite']>(() => Promise.resolve({ ok: true, value: { invite: INVITE, expiresAt: '2026-11-15T10:15:00Z' } })),
    revoke: vi.fn<LinkApi['revoke']>(() => Promise.resolve({ ok: true, value: 1 })),
  };
  for (const answer of devices) api.devices.mockResolvedValueOnce(answer);
  api.devices.mockResolvedValue(devices.at(-1) ?? { ok: true, value: [] });
  return api;
}

async function settle(): Promise<void> {
  for (let round = 0; round < 3; round += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
    flushSync();
  }
}

async function open(api: ReturnType<typeof fakeApi>, hosted = false): Promise<HTMLElement> {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(LinkDevicesSection, { target, props: { section: SECTION, api, clock: { current: NOW }, hosted } });
  await settle();
  return target;
}

function click(label: string): void {
  const found = [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === label || button.getAttribute('aria-label') === label);
  if (found === undefined) throw new Error(`no button ${label}`);
  found.click();
  flushSync();
}

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

it('FRN-009, LNK-006: the section lists each device with its key, path and expiry', async () => {
  const target = await open(fakeApi([{ ok: true, value: [LAPTOP, PHONE] }]));
  expect(target.querySelector('h2')?.textContent).toBe('Devices on the link');
  const rows = [...target.querySelectorAll('li[aria-label]')].map((row) => [row.getAttribute('aria-label'), row.querySelector('.mono')?.textContent, row.querySelectorAll('dd')[1]?.textContent]);
  expect(rows).toEqual([
    ['laptop', 'ab12-cd34', 'Relayed through fra'],
    ['phone', 'ef56-7890', 'Direct'],
  ]);
});

it('LNK-019: the row of a device shows its bytes; a hub that does not count them shows no row for them', async () => {
  const counted: LinkDevice = { ...LAPTOP, sentBytes: 3_145_728, receivedBytes: 2048 };
  const target = await open(fakeApi([{ ok: true, value: [counted, PHONE] }]));
  const traffic = [...target.querySelectorAll('li[aria-label]')].map((row) => {
    const term = [...row.querySelectorAll('dt')].find((dt) => dt.textContent === 'Traffic');
    return term?.nextElementSibling?.textContent ?? null;
  });
  expect(traffic).toEqual(['3.0 MiB sent, 2.0 KiB received', null]);
});

it('FRN-009: a hub with no link (UNAVAILABLE) shows no section at all', async () => {
  const target = await open(fakeApi([{ ok: false, error: { code: 'UNAVAILABLE', message: 'The link is off.' } }]));
  expect(target.querySelector('section')).toBeNull();
});

it('FRN-009, LNK-003: Invite a device asks for a name, then shows the QR code, the text and a 15-minute countdown', async () => {
  const api = fakeApi([{ ok: true, value: [] }]);
  await open(api);
  click('Invite device');
  const name = document.querySelector<HTMLInputElement>('[role="dialog"] input');
  if (name === null) throw new Error('no name field');
  name.value = 'laptop';
  name.dispatchEvent(new Event('input', { bubbles: true }));
  click('Make invite');
  await settle();
  expect(api.invite).toHaveBeenCalledWith('laptop');
  const dialog = document.querySelector('[role="dialog"]');
  expect(dialog?.querySelector('svg[role="img"]')?.getAttribute('aria-label')).toBe('Invite for laptop');
  expect(dialog?.querySelector('code.text')?.textContent).toBe(INVITE);
  expect(dialog?.querySelector('time')?.textContent).toBe('15:00');
  expect(dialog?.querySelector('[role="status"]')?.textContent.trim()).toBe('');
});

it('FRN-009, LNK-003: an expired invite shows neither its QR code nor its text', () => {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(InviteCode, { target, props: { invite: { invite: INVITE, expiresAt: '2026-11-15T09:59:59Z' }, name: 'laptop', now: NOW } });
  flushSync();
  expect(target.querySelector('svg')).toBeNull();
  expect(target.textContent).not.toContain(INVITE);
  expect(target.textContent).toContain('Expired. Make another.');
});

it('FRN-009, LNK-004: Revoke asks first, then revokes by key and loads the list again', async () => {
  const api = fakeApi([{ ok: true, value: [LAPTOP, PHONE] }, { ok: true, value: [PHONE] }]);
  const target = await open(api);
  click('Revoke laptop');
  expect(document.querySelector('[role="dialog"] h2')?.textContent).toBe('Revoke laptop?');
  expect(api.revoke).not.toHaveBeenCalled();
  [...document.querySelectorAll<HTMLButtonElement>('[role="dialog"] button')].find((button) => button.textContent.trim() === 'Revoke laptop')?.click();
  await settle();
  expect(api.revoke).toHaveBeenCalledWith('key-laptop');
  expect([...target.querySelectorAll('li[aria-label]')].map((row) => row.getAttribute('aria-label'))).toEqual(['phone']);
});

function relayText(target: HTMLElement): string {
  return target.querySelector('[data-relay]')?.textContent.replace(/\s+/gu, ' ').trim() ?? '';
}

const PUBLIC = 'A public relay that Anima.ing does not run carries the relayed traffic, encrypted.';

it.each([
  { name: 'a shared relay', place: SHARED, hosted: false, title: 'Shared public relay', isPublic: true },
  { name: 'a shared relay of a hosted hub', place: SHARED, hosted: true, title: 'Shared public relay', isPublic: true },
  { name: 'the Anima.ing relay of a hosted hub', place: OWN, hosted: true, title: 'Anima.ing relay', isPublic: false },
  { name: "the operator's own relay", place: OWN, hosted: false, title: 'Your own relay', isPublic: false },
])('HMD-087: the relay rows name $name, its nodes and no control', async ({ place, hosted, title, isPublic }) => {
  const relay = { relay: { ...place, nodes: [...place.nodes] }, next: null, moveStartedAt: null };
  const target = await open(fakeApi([{ ok: true, value: [LAPTOP, PHONE] }], { ok: true, value: relay }), hosted);
  const said = relayText(target);
  expect(said).toContain(title);
  expect(said.includes(PUBLIC)).toBe(isPublic);
  expect(said).toContain('1 direct, 1 relayed');
  expect([...target.querySelectorAll('[data-relay] li')].map((node) => node.textContent)).toEqual(place.nodes);
  expect(said).not.toContain('Next relay');
  expect(target.querySelector('[data-relay] :is(button, input, select, a)')).toBeNull();
});

it('HMD-079, HMD-083: a move says where it goes and when it started; an announcement by hand does not say that it moves', async () => {
  const waiting: LinkRelay = { ...ON_SHARED, next: { ...OWN, nodes: [...OWN.nodes] }, moveStartedAt: '2026-11-15T09:00:00Z' };
  let target = await open(fakeApi([{ ok: true, value: [] }], { ok: true, value: waiting }), true);
  expect(relayText(target)).toContain('Moving to the Anima.ing relay');
  expect(relayText(target)).toContain(`Started ${timeText('2026-11-15T09:00:00Z')}.`);
  expect(relayText(target)).toContain('relay-a.example.net');
  if (app !== undefined) await unmount(app);
  document.body.innerHTML = '';

  target = await open(fakeApi([{ ok: true, value: [] }], { ok: true, value: { ...waiting, moveStartedAt: null } }));
  expect(relayText(target)).toContain('Announced: Your own relay');
  expect(relayText(target)).not.toContain('Moving');
});

it('HMD-083: a hub older than the read shows its devices and no relay; another failure offers a retry', async () => {
  let target = await open(fakeApi([{ ok: true, value: [LAPTOP] }], { ok: false, error: { code: 'unserved', message: 'This hub is older.' } }));
  expect(target.querySelector('[data-relay]')).toBeNull();
  expect(target.querySelector('[role="alert"]')).toBeNull();
  expect(target.querySelector('li[aria-label="laptop"]')).not.toBeNull();
  if (app !== undefined) await unmount(app);
  document.body.innerHTML = '';

  const api = fakeApi([{ ok: true, value: [] }], { ok: false, error: { code: 'INTERNAL', message: 'x' } });
  target = await open(api);
  expect(target.querySelector('[role="alert"]')?.textContent).toBe("Can't load the link's relay.");
  click('Retry');
  expect(api.relay).toHaveBeenCalledTimes(2);
});

it('distinguishes an unsupported device list from a lost connection and clears the guidance on retry', async () => {
  const target = await open(fakeApi([{ ok: false, error: { code: 'unserved', message: 'Older hub' } }, { ok: true, value: [] }]));
  expect(target.textContent).toContain('The hub answered');
  expect(target.textContent).toContain('Hub 0.8.1');
  expect(target.textContent).toContain('Ask the hub owner');
  click('Retry');
  await settle();
  expect(target.textContent).toContain('No devices yet.');
  expect(target.textContent).not.toContain('Hub 0.8.1');
});

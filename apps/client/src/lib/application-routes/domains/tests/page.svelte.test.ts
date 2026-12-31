// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeAdd } from '../../adding/tests/adding.fixture';
import RoutesSection from '../../RoutesSection.svelte';
import { RoutesStore } from '../../store.svelte';
import { NOW, fakeCalls, route, type FakeCalls } from '../../tests/routes.fixture';
import type { DnsChange } from '../api';
import { DomainsStore } from '../store.svelte';
import { CHANGE, HOME, WRITTEN, fakeDns, record, type FakeDns } from './dns.fixture';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const TOKEN = 'synthetic-token-value';
const NEEDS_CODE = { code: 'VALIDATION', message: 'Check the values.', fields: [{ field: 'totpCode', message: 'Give a new code of your authenticator app.' }] } as const;
const CLOSED = { code: 'CONFLICT', message: 'Five wrong codes were given. Approve the change in a browser, or try again in an hour.' } as const;

let app: ReturnType<typeof mount> | undefined;
let calls: FakeCalls;
let provider: FakeDns;

beforeEach(() => {
  installAnimations();
  calls = fakeCalls();
  provider = fakeDns();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let turn = 0; turn < 12; turn += 1) await Promise.resolve();
  flushSync();
}

const text = () => document.body.textContent;
const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]');
const button = (label: string, within: ParentNode = document) =>
  [...within.querySelectorAll<HTMLButtonElement>('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent.trim()) === label);
const row = (name: string) => [...document.querySelectorAll('tbody tr')].find((each) => each.querySelector('.source')?.textContent === name);

async function press(label: string, within?: ParentNode): Promise<void> {
  const control = button(label, within);
  if (control === undefined) throw new Error(`no button ${label}`);
  control.click();
  await settle();
}

function type(label: string, value: string): void {
  const id = [...(dialog()?.querySelectorAll('label') ?? [])].find((each) => each.textContent.trim() === label)?.htmlFor ?? '';
  const field = document.getElementById(id) as HTMLInputElement | HTMLSelectElement | null;
  if (field === null) throw new Error(`no field ${label}`);
  field.value = value;
  field.dispatchEvent(new Event(field instanceof HTMLSelectElement ? 'change' : 'input', { bubbles: true }));
  flushSync();
}

async function open(view: 'hosts' | 'domains' = 'domains'): Promise<{ store: RoutesStore; dns: DomainsStore }> {
  const store = new RoutesStore(calls, false, () => NOW);
  const dns = new DomainsStore(provider);
  store.show(view);
  app = mount(RoutesSection, { target: document.body, props: { store, dns, origin: 'https://hub.example.test', adder: fakeAdd(), now: () => NOW } });
  await settle();
  return { store, dns };
}

it('HOST-076: connecting the provider shows every domain, and the token stays nowhere', async () => {
  provider.accountList = [];
  const { dns } = await open('hosts');
  await press('Connect');
  expect(dialog()?.querySelector('a')?.getAttribute('href')).toBe('https://dash.cloudflare.com/profile/api-tokens');
  type('Paste the token', TOKEN);
  provider.accountList = [HOME];
  await press('Show my domains');
  expect(provider.sent).toEqual([{ provider: 'cloudflare', token: TOKEN, replaces: null }]);
  expect(dialog()).toBeNull();
  expect(row('example.com')?.textContent).toContain('Active');
  expect(row('harbour.example')?.textContent).toContain('Waits for its name servers');
  expect(document.documentElement.outerHTML).not.toContain(TOKEN);
  expect([...document.querySelectorAll('input')].some((input) => input.value === TOKEN)).toBe(false);
  const { providers, accounts, domains, records, changes, dialog: shown, note, problem } = dns;
  expect(JSON.stringify({ providers, accounts, domains, records, changes, shown, note, problem })).not.toContain(TOKEN);
});

it('HOST-076: a refused token stays in the dialog as a reason, with an empty field', async () => {
  provider.accountList = [];
  provider.fails.connect = { code: 'CONFLICT', message: 'Cloudflare refused this token.' };
  await open();
  await press('Connect Cloudflare');
  type('Paste the token', TOKEN);
  await press('Show my domains');
  expect(dialog()?.textContent).toContain('Cloudflare refused this token.');
  expect(dialog()?.querySelector<HTMLInputElement>('input[type="password"]')?.value).toBe('');
});

it('HOST-076: a domain opens to its records, and only a record of Anima has actions', async () => {
  await open();
  row('example.com')?.querySelector<HTMLButtonElement>('.source')?.click();
  await settle();
  expect(row('vault.example.com')?.textContent).toContain('203.0.113.20');
  expect(row('vault.example.com')?.querySelector('[aria-haspopup="menu"]')).not.toBeNull();
  expect(row('example.com')?.textContent).toContain('Not Anima');
  expect(row('example.com')?.querySelector('[aria-haspopup="menu"]')).toBeNull();
  await press('Domains');
  expect(row('harbour.example')).toBeDefined();
});

it('OD-HOST-87: Add a name is off and says why', async () => {
  await open();
  const add = button('Add a name');
  expect(add?.getAttribute('aria-disabled')).toBe('true');
  expect(document.getElementById(add?.getAttribute('aria-describedby') ?? '')?.textContent).toContain('cannot open an app at its own name yet');
});

it('HOST-076: a change is written only after the person approves exactly what the review shows', async () => {
  await open('hosts');
  expect(document.querySelector('[aria-label="DNS changes that wait for you"]')?.textContent).toContain('You have 24 minutes to decide.');
  await press('Review');
  expect(dialog()?.textContent).toContain('paperless.example.com');
  expect(dialog()?.textContent).toContain('203.0.113.20');
  expect(dialog()?.textContent).toContain('A program');
  expect(provider.asked).not.toContain('approve');
  await press('Add this record');
  expect(provider.sent).toEqual([{ id: CHANGE.id, totpCode: null }]);
  expect(dialog()).toBeNull();
  expect(text()).toContain('Added the DNS record of paperless.example.com.');
  expect(document.querySelector('[aria-label="DNS changes that wait for you"]')).toBeNull();
});

it('HOST-076: the app asks for a code only when the hub does, and never sends one twice', async () => {
  provider.fails.approve = NEEDS_CODE;
  await open('hosts');
  await press('Review');
  expect(dialog()?.textContent).not.toContain('Authenticator code');
  await press('Add this record');
  type('Authenticator code', '123456');
  await press('Add this record');
  expect(dialog()?.textContent).toContain('Give a new code');
  await press('Add this record');
  expect(provider.sent).toEqual([{ id: CHANGE.id, totpCode: null }, { id: CHANGE.id, totpCode: '123456' }]);
});

it('HOST-076: when wrong codes closed the approval, the review leads to the browser', async () => {
  provider.fails.approve = CLOSED;
  await open('hosts');
  await press('Review');
  await press('Add this record');
  expect(dialog()?.textContent).toContain('Five wrong codes were given.');
  expect(dialog()?.querySelector('a')?.getAttribute('href')).toBe('https://hub.example.test/hosting/routes?change=change-1');
});

it('HOST-076: a link opens one change for review and approves nothing', async () => {
  const { dns } = await open('hosts');
  await dns.openChange(CHANGE.id);
  flushSync();
  expect(dialog()?.textContent).toContain('Add this DNS record?');
  expect(provider.sent).toEqual([]);
});

it('HOST-076: a lost answer never shows as done', async () => {
  provider.approve = () => Promise.resolve({ ok: true, value: { ...CHANGE, state: 'UNKNOWN' } });
  await open('hosts');
  await press('Review');
  await press('Add this record');
  expect(dialog()?.textContent).toContain('did not say whether the change arrived');
  expect(button('Add this record', dialog() ?? undefined)).toBeUndefined();
  provider.change = () => Promise.resolve({ ok: true, value: { ...CHANGE, state: 'DONE' } });
  await press('Look again');
  expect(text()).toContain('Added the DNS record of paperless.example.com.');
});

it('HOST-076: a new route goes on to the record that it needs, with the address of a proven route', async () => {
  calls.routes = [route({ proofRecordName: null, proofRecordValue: null })];
  const { store, dns } = await open('hosts');
  const wiki = route({ id: 'route-new', name: 'wiki.example.com', proof: 'WAITING', waitsFor: 'PROOF', proofRecordName: null, proofRecordValue: null });
  await dns.propose(wiki, store.routes);
  flushSync();
  expect(provider.sent).toEqual([{ account: HOME.id, domain: 'zone-com', action: 'CREATE', kind: 'A', name: 'wiki.example.com', value: '203.0.113.20' }]);
  expect(dialog()?.textContent).toContain('Add this DNS record?');
});

it('HOST-076: with no address to go by, the person types it', async () => {
  provider.recordList = [record('MX', 'example.com', '10 mail.example.org')];
  calls.routes = [route({ proof: 'WAITING', waitsFor: 'PROOF', proofRecordName: null, proofRecordValue: null })];
  await open('hosts');
  document.querySelector<HTMLButtonElement>('button[data-route-id]')?.click();
  await settle();
  await press('Add the record');
  await press('Review', dialog() ?? undefined);
  expect(dialog()?.textContent).toContain('Type a value.');
  type('Value', '203.0.113.9');
  await press('Review', dialog() ?? undefined);
  expect(provider.sent).toEqual([{ account: HOME.id, domain: 'zone-com', action: 'CREATE', kind: 'A', name: 'vault.example.com', value: '203.0.113.9' }]);
});

it('HOST-076: a token that stopped keeps the routes and offers to connect again', async () => {
  provider.fails.domains = { code: 'CONFLICT', message: 'Cloudflare refused the token.' };
  const { store } = await open();
  expect(text()).toContain('Cloudflare refused the token. Your routes keep working.');
  await press('Connect again');
  type('Paste the token', TOKEN);
  await press('Show my domains');
  expect(provider.sent).toEqual([{ provider: 'cloudflare', token: TOKEN, replaces: HOME.id }]);
  store.show('hosts');
  flushSync();
  expect(row('vault.example.com')).toBeDefined();
});

const PROXIED = { ...WRITTEN, ttl: 60, proxied: true };
const replacing = (after: DnsChange['after']): DnsChange => ({ ...CHANGE, action: 'REPLACE', before: PROXIED, after });

it.each([
  ['the proxy alone', { ...PROXIED, proxied: false }, 'What visitors see', 'Visitors see this value.'],
  ['the TTL alone', { ...PROXIED, ttl: 86_400 }, 'The TTL', 'TTL 86400 s.'],
] as const)('HOST-076: a change of %s shows on both sides of the review', async (_part, after, changes, shown) => {
  provider.changes = () => Promise.resolve({ ok: true, value: [replacing(after)] });
  await open('hosts');
  await press('Review');
  const sides = [...(dialog()?.querySelectorAll('.diff > div') ?? [])].map((side) => side.textContent);
  expect(sides[0]).toContain('TTL 60 s. Visitors see an address of Cloudflare.');
  expect(sides[1]).toContain(shown);
  expect(dialog()?.querySelector('dl')?.textContent).toContain(`Changes${changes}`);
});

it('HOST-076: only a change that this page prepared is called yours', async () => {
  provider.changes = () => Promise.resolve({ ok: true, value: [{ ...CHANGE, byPerson: true }] });
  const { dns } = await open('hosts');
  expect(text()).toContain('A request to add a DNS record waits');
  await press('Review');
  expect(dialog()?.textContent).toContain('A sign-in: you, or a program that uses it');
  expect(dialog()?.textContent).toContain('Approve it only if you asked for it.');
  await press('Cancel');
  const [domain] = dns.domains;
  const [made] = provider.recordList;
  if (domain === undefined || made === undefined) throw new Error('A synthetic record is required.');
  await dns.remove(domain, made);
  flushSync();
  expect(dialog()?.textContent).toContain('You, on this page');
  expect(text()).toContain('Your request to add a DNS record waits');
});

it('HOST-076: a new record says that nothing is replaced, not that the name has no record', async () => {
  await open('hosts');
  await press('Review');
  expect(dialog()?.textContent).toContain('No record is replaced');
});

it('HOST-076: a late answer never takes the place of an open review', async () => {
  const { dns } = await open('hosts');
  let arrive: (answer: Awaited<ReturnType<FakeDns['change']>>) => void = () => undefined;
  provider.change = () => new Promise((resolve) => { arrive = resolve; });
  const late = dns.openChange('change-late');
  await press('Review');
  arrive({ ok: true, value: { ...CHANGE, id: 'change-late', after: { ...WRITTEN, name: 'other.example.com' } } });
  await late;
  flushSync();
  expect(dialog()?.textContent).toContain('paperless.example.com');
  expect(dialog()?.textContent).not.toContain('other.example.com');
});

it('HOST-076: a result that comes after the review is closed shows on the page', async () => {
  const { dns } = await open('hosts');
  let arrive: (answer: Awaited<ReturnType<FakeDns['approve']>>) => void = () => undefined;
  provider.approve = () => new Promise((resolve) => { arrive = resolve; });
  await press('Review');
  await press('Add this record');
  dns.dialog = { kind: 'choose' };
  flushSync();
  arrive({ ok: true, value: { ...CHANGE, state: 'FAILED', fault: 'The records of this name changed.' } });
  await settle();
  expect(text()).toContain('paperless.example.com: Nothing changed at the provider. The records of this name changed.');
  expect(dialog()?.textContent).toContain('Another DNS provider');
});

it('HOST-076: after a lost answer the page asks what became of the change', async () => {
  provider.fails.approve = { code: 'unreachable', message: 'The hub did not answer.' };
  provider.fails.change = { code: 'unreachable', message: 'The hub did not answer.' };
  await open('hosts');
  await press('Review');
  await press('Add this record');
  expect(dialog()?.textContent).toContain('The change can be done: look again.');
  expect(button('Add this record', dialog() ?? undefined)).toBeUndefined();
  delete provider.fails.change;
  provider.change = () => Promise.resolve({ ok: true, value: { ...CHANGE, state: 'DONE' } });
  await press('Look again');
  expect(text()).toContain('Added the DNS record of paperless.example.com.');
  expect(provider.sent).toHaveLength(1);
});

it('HOST-076: a change that ended before the click shows its end', async () => {
  provider.fails.approve = { code: 'CONFLICT', message: 'This change does not wait for an approval any more. Prepare it again.' };
  provider.change = () => Promise.resolve({ ok: true, value: { ...CHANGE, state: 'EXPIRED' } });
  await open('hosts');
  await press('Review');
  await press('Add this record');
  expect(dialog()?.textContent).toContain('The time to approve this change has ended. Nothing changed.');
  expect(button('Add this record', dialog() ?? undefined)).toBeUndefined();
});

it('HOST-076: with two accounts the review names the one that it writes to', async () => {
  provider.accountList = [HOME, { ...HOME, id: 'account-work', label: 'Work' }];
  await open('hosts');
  await press('Review');
  expect(dialog()?.textContent).toContain('example.com at Cloudflare, Home');
});

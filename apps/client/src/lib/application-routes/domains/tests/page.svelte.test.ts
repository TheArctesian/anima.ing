// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { route } from '../../tests/routes.fixture';
import { HOME, record } from './dns.fixture';
import { button, calls, dialog, open, press, provider, row, settle, text, type } from './page.fixture';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));
const TOKEN = 'synthetic-token-value';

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

it('HOST-076: two domains of one name show their owners, and the active one takes a new record', async () => {
  provider.domains = () => Promise.resolve({ ok: true, value: [
    { id: 'zone-old', name: 'example.com', state: 'PENDING', owner: 'Old' },
    { id: 'zone-com', name: 'example.com', state: 'ACTIVE', owner: 'Home' },
  ] });
  const { dns } = await open();
  expect([...document.querySelectorAll('tbody .to')].map((cell) => cell.textContent)).toEqual(['Cloudflare, Old', 'Cloudflare, Home']);
  expect(dns.holder('wiki.example.com')?.id).toBe('zone-com');
  await press('Review');
  expect(dialog()?.textContent).toContain('example.com at Cloudflare, Home');
});

it('HOST-076: disconnect closes the dialog, says so, and takes the domains away', async () => {
  await open();
  await press('Cloudflare');
  await press('Disconnect');
  await press('Disconnect', [...document.querySelectorAll('[role="alertdialog"], [role="dialog"]')].at(-1));
  await settle();
  expect(text()).toContain('Cloudflare is disconnected.');
  expect(row('example.com')).toBeUndefined();
  expect(text()).not.toContain('Replace the token');
});

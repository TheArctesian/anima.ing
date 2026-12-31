// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import type { DnsChange } from '../api';
import type { DnsDialog, DomainsStore } from '../store.svelte';
import { CHANGE, HOME, WRITTEN, type FakeDns } from './dns.fixture';
import { button, dialog, open, press, provider, settle, text, type } from './page.fixture';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));
const NEEDS_CODE = { code: 'VALIDATION', message: 'Check the values.', fields: [{ field: 'totpCode', message: 'Give a new code of your authenticator app.' }] } as const;
const CLOSED = { code: 'CONFLICT', message: 'Five wrong codes were given. Approve the change in a browser, or try again in an hour.' } as const;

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
  expect(dialog()?.textContent).toContain('Your approval can still arrive: look again.');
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

/** Approves the first waiting change, and leaves its review before the hub answers. */
async function approveAndLeave(dns: DomainsStore, next: DnsDialog | null): Promise<(answer: Awaited<ReturnType<FakeDns['approve']>>) => Promise<void>> {
  let arrive: (answer: Awaited<ReturnType<FakeDns['approve']>>) => void = () => undefined;
  provider.approve = () => new Promise((resolve) => { arrive = resolve; });
  await press('Review');
  await press('Add this record');
  dns.dialog = null;
  flushSync();
  dns.dialog = next;
  flushSync();
  return async (answer) => {
    arrive(answer);
    await settle();
  };
}

const OTHER: DnsChange = { ...CHANGE, id: 'change-other', after: { ...WRITTEN, name: 'other.example.com' } };

it.each([
  ['a failure', { ok: true, value: { ...CHANGE, state: 'FAILED', fault: null } }, 'paperless.example.com: Nothing changed at the provider.'],
  ['a success', { ok: true, value: { ...CHANGE, state: 'DONE' } }, 'Added the DNS record of paperless.example.com.'],
  ['a question for a code', { ok: false, error: NEEDS_CODE }, 'paperless.example.com: The hub asks for a code. Open the change again.'],
  ['a refusal', { ok: false, error: { code: 'FORBIDDEN', message: 'Only a person decides.' } }, 'paperless.example.com: Only a person decides.'],
] as const)('HOST-076: %s that comes while a different review is open shows on the page and leaves that review open', async (_what, answer, said) => {
  const { dns } = await open('hosts');
  const arrive = await approveAndLeave(dns, { kind: 'review', change: OTHER });
  await arrive(answer);
  expect(text()).toContain(said);
  expect(dialog()?.textContent).toContain('other.example.com');
});

it('HOST-076: the same review opened again does not hide a failure', async () => {
  const { dns } = await open('hosts');
  const arrive = await approveAndLeave(dns, { kind: 'review', change: CHANGE });
  await arrive({ ok: true, value: { ...CHANGE, state: 'FAILED' } });
  expect(text()).toContain('paperless.example.com: Nothing changed at the provider.');
});

it('HOST-076: of two requests the last one opens its review', async () => {
  const { dns } = await open('hosts');
  const arrivals = new Map<string, () => void>();
  provider.change = (id) => new Promise((resolve) => {
    arrivals.set(id, () => { resolve({ ok: true, value: { ...CHANGE, id, after: { ...WRITTEN, name: `${id}.example.com` } } }); });
  });
  const both = [dns.openChange('first'), dns.openChange('second')];
  arrivals.get('first')?.();
  arrivals.get('second')?.();
  await Promise.all(both);
  flushSync();
  expect(dialog()?.textContent).toContain('second.example.com');
});

it('HOST-076: nobody approves before the page knows which account a link writes to', async () => {
  let arrive: () => void = () => undefined;
  provider.accountList = [HOME, { ...HOME, id: 'account-work', label: 'Work' }];
  provider.domains = () => new Promise((resolve) => { arrive = () => { resolve({ ok: true, value: [] }); }; });
  const { dns } = await open('hosts');
  await dns.openChange(CHANGE.id);
  flushSync();
  expect(dialog()?.textContent).toContain('example.com at Cloudflare, Home');
  dialog()?.querySelector('form')?.requestSubmit();
  await settle();
  expect(provider.sent).toEqual([]);
  arrive();
});

it('HOST-076: after a lost answer a change that waits is not called waiting, and can be approved again only after a look', async () => {
  provider.fails.approve = { code: 'unreachable', message: 'The hub did not answer.' };
  await open('hosts');
  await press('Review');
  await press('Add this record');
  expect(dialog()?.textContent).toContain('Your approval can still arrive: look again.');
  expect(button('Add this record', dialog() ?? undefined)).toBeUndefined();
  await press('Look again');
  expect(dialog()?.textContent).not.toContain('look again');
  expect(button('Add this record', dialog() ?? undefined)).toBeDefined();
});

it('HOST-076: nobody approves a change of an account that the page could not read', async () => {
  provider.fails.accounts = { code: 'UNAVAILABLE', message: 'The hub is busy.' };
  const { dns } = await open('hosts');
  await dns.openChange(CHANGE.id);
  flushSync();
  expect(button('Add this record', dialog() ?? undefined)).toBeUndefined();
  dialog()?.querySelector('form')?.requestSubmit();
  await settle();
  expect(provider.sent).toEqual([]);
  delete provider.fails.accounts;
  await press('Read again', dialog() ?? undefined);
  await press('Add this record');
  expect(provider.sent).toEqual([{ id: CHANGE.id, totpCode: null }]);
});

import { expect, it } from 'vitest';
import { route } from '../../tests/routes.fixture';
import { domainOf, grouped, holderOf, hostOf } from '../grouping';
import { hostStatus } from '../status';
import { DomainsStore } from '../store.svelte';
import { CHANGE, DOMAINS, HOME, fakeDns, record } from './dns.fixture';

const lab = domainOf(HOME, { id: 'zone-lab', name: 'lab.example.com', state: 'ACTIVE', owner: 'Home' });
const domains = [...DOMAINS.map((domain) => domainOf(HOME, domain)), lab];

it('HOST-076: a name belongs to the longest domain that holds it, and never to one that only ends the same', () => {
  expect(holderOf('a.lab.example.com', domains)?.name).toBe('lab.example.com');
  expect(holderOf('Example.com', domains)?.name).toBe('example.com');
  expect(holderOf('notexample.com', domains)).toBeUndefined();
  expect(hostOf('vault.example.com', 'example.com')).toBe('vault');
  expect(hostOf('example.com', 'example.com')).toBe('');
});

it('HOST-076: every route is shown one time, and a domain with no route is still shown', () => {
  const routes = [route({ id: 'one' }), route({ id: 'two', name: 'home.attic.example' })];
  const { used, unused, others } = grouped(routes, domains);
  expect(used.map(({ domain, routes }) => [domain.name, routes.map((each) => each.id)])).toEqual([['example.com', ['one']]]);
  expect(unused.map((domain) => domain.name)).toEqual(['harbour.example', 'lab.example.com']);
  expect(others.map((each) => each.id)).toEqual(['two']);
});

it('HOST-076: a row is online only when the hub serves the name, and says what it waits for when not', () => {
  const lost = route({ proof: 'LOST', waitsFor: 'PROOF', proofRecordName: null, proofRecordValue: null });
  expect(hostStatus(route({ waitsFor: null }))).toEqual({ label: 'Online', tone: 'up', reason: '' });
  expect(hostStatus(route({ waitsFor: 'MACHINE_CONSENT' }))).toEqual({ label: 'Waiting', tone: 'degraded', reason: 'Waits for consent at the machine' });
  expect(hostStatus(lost)).toEqual({ label: 'Offline', tone: 'down', reason: 'Name lost' });
  expect(hostStatus(lost, [record('A', 'vault.example.com', '198.51.100.7')]).reason).toBe('DNS says 198.51.100.7');
  expect(hostStatus({ ...lost, proof: 'WAITING' }, [])).toEqual({ label: 'Waiting', tone: 'degraded', reason: 'No DNS record yet' });
});

it('HOST-076: on a hosted hub the address of a name is not called the cause, since a TXT record proves the name', () => {
  const lost = route({ proof: 'LOST', waitsFor: 'PROOF' });
  const address = record('A', 'vault.example.com', '198.51.100.7');
  expect(hostStatus(lost, [address]).reason).toBe('No TXT record yet');
  expect(hostStatus(lost, [address, record('TXT', '_anima.vault.example.com', 'old')]).reason).toBe('Name lost');
});

it('HOST-076: one account that the provider refuses keeps its reason and does not hide the changes', async () => {
  const calls = fakeDns();
  calls.fails = { domains: { code: 'UNAVAILABLE', message: 'Cloudflare refused the token.' } };
  const store = new DomainsStore(calls);
  await store.load();
  expect(store.status).toBe('ready');
  expect(store.faults).toEqual({ [HOME.id]: 'Cloudflare refused the token.' });
  expect(store.changes).toEqual([CHANGE]);
});

it('HOST-076: an older hub has no DNS accounts, and that is not an error to retry', async () => {
  const calls = fakeDns();
  calls.fails = { accounts: { code: 'unserved', message: 'This hub is older.' } };
  const store = new DomainsStore(calls);
  await store.load();
  expect(store.olderHub).toBe(true);
});

it('HOST-076: the records of a domain are read one time, and again after an approved change', async () => {
  const calls = fakeDns();
  const store = new DomainsStore(calls);
  await store.load();
  const domain = store.domains[0];
  if (domain === undefined) throw new Error('The fixture has a domain.');
  await Promise.all([store.readRecords(domain), store.readRecords(domain)]);
  await store.readRecords(domain);
  expect(calls.asked.filter((call) => call === 'records')).toHaveLength(1);
  calls.recordList = [record('A', 'paperless.example.com', '203.0.113.20', true)];
  await store.approve(CHANGE, null);
  expect(store.changes).toEqual([]);
  expect(store.recordsOf(domain)?.map((each) => each.content.name)).toEqual(['paperless.example.com']);
});

it('HOST-076: a refused approval keeps the change, and the store never keeps the token', async () => {
  const calls = fakeDns();
  const store = new DomainsStore(calls);
  await store.load();
  calls.fails = { approve: { code: 'VALIDATION', message: 'Give a new code.', fields: [{ field: 'totpCode', message: 'Give a new code.' }] } };
  expect((await store.approve(CHANGE, null)).ok).toBe(false);
  expect(store.changes).toEqual([CHANGE]);
  await store.connect({ provider: 'cloudflare', token: 'not-a-real-token', replaces: null });
  const { providers, accounts, domains, faults, records, changes, problem } = store;
  expect(JSON.stringify({ providers, accounts, domains, faults, records, changes, problem })).not.toContain('not-a-real-token');
});

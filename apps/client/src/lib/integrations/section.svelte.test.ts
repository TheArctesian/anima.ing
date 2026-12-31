// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import type { HubResult } from '$lib/hub/hub';
import { account } from '$lib/sources/sources.fixture';
import IntegrationsSection from './IntegrationsSection.svelte';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown, on: [] as string[] }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('$lib/extensions/store.svelte', () => ({ useExtensions: () => ({ isOn: (key: string) => mocks.on.includes(key) }) }));
vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
const HETZNER = { key: 'hetzner', name: 'Hetzner Cloud', fields: [{ key: 'token', label: 'API token', secret: true, file: false, required: true, help: 'A token.', link: null, choices: [] }] };
const VULTR = { ...HETZNER, key: 'vultr', name: 'Vultr' };
const WORK = { id: 'a1', label: 'Work', state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: null, monthlyCost: 0, unpricedServers: 0, provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false } };

const ANSWERS: Readonly<Record<string, unknown>> = {
  Sources: { sources: [{ key: 'github', name: 'GitHub', accounts: [account('g', 'Personal')] }, { key: 'dawarich', name: 'Dawarich', accounts: [] }] },
  GithubConnect: { githubConnect: null },
  GithubBrowserFlow: { sources: [{ key: 'github', connectPageUrl: 'https://hub.example/connect/github' }] },
  CloudProviders: { cloudProviders: [HETZNER, VULTR] },
  CloudAccounts: { cloudAccounts: [WORK] },
  CloudServers: { cloudServers: [] },
  CodeHubSignIns: { hubAgentSignIns: [] },
  CodeSignInSources: { agentSignInSources: [] },
  ConnectDawarich: { connectDawarich: account('d', 'Home', { sourceKey: 'dawarich' }) },
};

interface Shown extends Record<string, unknown> { asked?: string | null; active?: boolean; onopen?: (id: string | null) => void }

async function open(props: Shown = {}, answers: Readonly<Record<string, unknown>> = {}, on: string[] = []) {
  mocks.on = on;
  const sent: { operation: string; variables: unknown }[] = [];
  mocks.hub = {
    request: (document: { definitions: { name?: { value: string } }[] }, variables: unknown): Promise<HubResult<unknown>> => {
      const operation = document.definitions[0]?.name?.value ?? '';
      sent.push({ operation, variables });
      const value = { ...ANSWERS, ...answers }[operation];
      return Promise.resolve(value === undefined ? { ok: false, error: { code: 'INTERNAL', message: `No ${operation}.` } } : { ok: true, value });
    },
    subscribe: () => () => undefined,
  };
  showScreen(IntegrationsSection, props);
  await vi.waitFor(() => expect(names()).toContain('GitHub'));
  await settled();
  return sent;
}

async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

const names = () => [...document.querySelectorAll('.list .name')].map((each) => each.textContent);
const detail = () => document.querySelector('.detail') ?? expect.fail('no detail');

async function choose(name: string): Promise<void> {
  const row = [...document.querySelectorAll<HTMLElement>('.list button')].find((each) => each.querySelector('.name')?.textContent === name);
  (row ?? expect.fail(`no row ${name}`)).click();
  await settled();
  await settled();
}

function fill(label: string, value: string): void {
  const field = [...detail().querySelectorAll('label')].find((each) => each.textContent.trim() === label) ?? expect.fail(`no ${label}`);
  const input = document.getElementById(field.htmlFor) as HTMLInputElement;
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

it('ITG-001: the list has the agents, the sources and each cloud of the hub, and a row opens its detail', async () => {
  await open();
  expect(names()).toEqual(['Claude Code', 'Codex', 'GitHub', 'Hetzner Cloud', 'Vultr', 'Dawarich']);
  await choose('GitHub');
  expect(detail().textContent).toContain('Personal');
  expect(detail().textContent).toContain('Disconnect');
  await choose('Hetzner Cloud');
  expect(detail().textContent).toContain('Work');
  expect(detail().textContent).toContain('New server');
  expect(document.querySelector('.integrations')?.classList.contains('opened')).toBe(true);
});

it('ITG-011: a cloud with no account shows its own form at once, and sends its own key', async () => {
  const sent = await open({ asked: 'cloud-vultr' }, { ConnectCloudAccount: { connectCloudAccount: { id: 'a2' } } });
  await vi.waitFor(() => expect(detail().textContent).toContain('API token'));
  expect(detail().textContent).not.toContain('Work');
  fill('API token', 'fake-token');
  [...detail().querySelectorAll('button')].find((each) => each.textContent.trim() === 'Connect')?.click();
  await settled();
  expect(sent.find((each) => each.operation === 'ConnectCloudAccount')?.variables).toMatchObject({ input: { provider: 'vultr', credentials: [{ key: 'token', value: 'fake-token' }] } });
});

it('R-261: Dawarich connects from its form, and the key leaves the page when it is sent', async () => {
  const sent = await open({ asked: 'source-dawarich' });
  fill('Address', 'https://dawarich.example.com/');
  fill('API key', 'fake-key');
  [...detail().querySelectorAll('button')].find((each) => each.textContent.trim() === 'Connect')?.click();
  await settled();
  expect(sent.find((each) => each.operation === 'ConnectDawarich')?.variables).toEqual({ input: { label: 'Dawarich', baseUrl: 'https://dawarich.example.com', apiKey: 'fake-key' } });
  await vi.waitFor(() => expect(detail().textContent).toContain('Home'));
  expect(detail().querySelector<HTMLInputElement>('input[type="password"]')?.value).toBe('');
});

it('ITG-009: a key that the person types stays when the search changes, also in a detail that opened by itself', async () => {
  await open();
  const search = document.querySelector<HTMLInputElement>('input[type="search"]') ?? expect.fail('no search');
  const find = (words: string) => {
    search.value = words;
    search.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
  };
  find('vultr');
  detail().querySelector('input')?.dispatchEvent(new FocusEvent('focusin', { bubbles: true }));
  fill('API token', 'fake-token');
  find('');
  expect(detail().querySelector('h3')?.textContent).toBe('Vultr');
  expect(detail().querySelector<HTMLInputElement>('input[type="password"]')?.value).toBe('fake-token');
});

it('ITG-010: the page hears which integration is open, so the same link opens it a second time', async () => {
  const props: Shown = $state({ asked: 'agent-codex', onopen: (id) => { props.asked = id; } });
  await open(props);
  expect(detail().querySelector('h3')?.textContent).toBe('Codex');
  await choose('GitHub');
  expect(props.asked).toBe('source-github');
  flushSync(() => { props.asked = 'agent-codex'; });
  expect(detail().querySelector('h3')?.textContent).toBe('Codex');
  [...detail().querySelectorAll('button')].find((each) => each.textContent.trim() === 'Back')?.click();
  expect(props.asked).toBeNull();
});

it('ITG-001: each return to the page reads the hub again', async () => {
  const props: Shown = $state({ active: true });
  const sent = await open(props);
  const reads = () => sent.filter((each) => each.operation === 'CloudAccounts').length;
  const before = reads();
  flushSync(() => { props.active = false; });
  await settled();
  expect(reads()).toBe(before);
  flushSync(() => { props.active = true; });
  await settled();
  expect(reads()).toBe(before + 1);
});

it('ITG-013: when only the bots cannot be read, the page names the coding agents', async () => {
  await open();
  expect(document.querySelector('.unread')?.textContent).toMatch(/^\s*Could not read the coding agents: No \w+\./);
});

it('ITG-013: a part that fails is named and the other rows stay', async () => {
  await open({}, { CloudProviders: undefined, CodeHubSignIns: undefined });
  const alert = document.querySelector('.unread') ?? expect.fail('no words');
  expect(alert.textContent).toContain('Could not read the clouds: No CloudProviders.');
  expect(alert.textContent).toContain('Could not read the coding agents');
  expect(alert.textContent).not.toContain('sources');
  expect(names()).toContain('GitHub');
});

it('ITG-014: with Library on, the reading services are rows, and one that needs the person says so', async () => {
  const goodreads = { id: 'r1', provider: 'Goodreads', label: 'Shelf', state: 'expired', checked: null, nextRun: '' };
  const sent = await open({}, { LibraryConnections: { libraryConnections: [goodreads] } }, ['library']);
  expect(names().slice(-5)).toEqual(['Audible', 'Goodreads', 'Hardcover', 'Letterboxd', 'Dawarich']);
  expect(sent.filter((each) => each.operation === 'LibraryConnections')).toHaveLength(1);
  await choose('Goodreads');
  expect(detail().textContent).toContain('Needs attention');
  expect(detail().textContent).toContain('The approval ended.');
});

it('ITG-014: with Library off, the page asks for no reading account', async () => {
  const sent = await open();
  expect(names()).not.toContain('Goodreads');
  expect(sent.map((each) => each.operation)).not.toContain('LibraryConnections');
});

it('ITG-013: the page names the reading accounts when only they cannot be read', async () => {
  await open({}, {}, ['library']);
  expect(document.querySelector('.unread')?.textContent).toContain('Could not read the reading accounts: No LibraryConnections.');
});

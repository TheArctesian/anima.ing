// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import type { HubResult } from '$lib/hub/hub';
import { account } from '$lib/sources/sources.fixture';
import { anAccount } from './agents/accounts.fixture';
import IntegrationsSection from './IntegrationsSection.svelte';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown, on: [] as string[], live: null as unknown }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('$lib/agent-threads/watch.svelte', () => ({ threadsStore: () => ({ live: mocks.live }) }));
vi.mock('$lib/extensions/store.svelte', () => ({ useExtensions: () => ({ isOn: (key: string) => mocks.on.includes(key) }) }));
vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
const HETZNER = { key: 'hetzner', name: 'Hetzner Cloud', fields: [{ key: 'token', label: 'API token', secret: true, file: false, required: true, help: 'A token.', link: null, choices: [] }] };
const VULTR = { ...HETZNER, key: 'vultr', name: 'Vultr' };
const WORK = { id: 'a1', label: 'Work', state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: null, monthlyCost: 0, unpricedServers: 0, provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false } };

/** The answer of a hub that is older than the operation. */
const OLDER = Symbol('older');

const ANSWERS: Readonly<Record<string, unknown>> = {
  Sources: { sources: [{ key: 'github', name: 'GitHub', accounts: [account('g', 'Personal')] }, { key: 'dawarich', name: 'Dawarich', accounts: [] }] },
  GithubConnect: { githubConnect: null },
  GithubBrowserFlow: { sources: [{ key: 'github', connectPageUrl: 'https://hub.example/connect/github' }] },
  CloudProviders: { cloudProviders: [HETZNER, VULTR] },
  CloudAccounts: { cloudAccounts: [WORK] },
  CloudServers: { cloudServers: [] },
  CodeHubAccounts: { hubAgentAccounts: [] },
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
      if (value === OLDER) return Promise.resolve({ ok: false, error: { code: 'unserved', message: 'This hub is older than this application.' } });
      return Promise.resolve(value === undefined ? { ok: false, error: { code: 'INTERNAL', message: `No ${operation}.` } } : { ok: true, value });
    },
    subscribe: () => () => undefined,
  };
  // A plain spread would lose the state of the test.
  showScreen(IntegrationsSection, Object.assign(props, { id: 'settings-integrations', title: 'Integrations' }));
  await vi.waitFor(() => expect(document.querySelector('[aria-busy="true"]')).toBeNull());
  await settled();
  return sent;
}

async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

const names = () => [...document.querySelectorAll('.list li .name')].map((each) => each.textContent);
const detail = () => document.querySelector('.detail') ?? expect.fail('no detail');

async function choose(name: string): Promise<void> {
  const row = [...document.querySelectorAll<HTMLElement>('.list button')].find((each) => each.querySelector('.name')?.textContent === name);
  (row ?? expect.fail(`no row ${name}`)).click();
  await settled();
  await settled();
}

function show(filter: string): void {
  [...document.querySelectorAll<HTMLElement>('[role="radio"]')].find((each) => each.textContent.includes(filter))?.click();
  flushSync();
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
  expect(names(), 'what is connected comes first').toEqual(['GitHub', 'Hetzner Cloud']);
  show('All');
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
  expect(detail().querySelector('input'), 'the form is closed').toBeNull();
  expect(detail().querySelector('.next')?.textContent).toContain('Dawarich is connected');
});

it('ITG-009: a key that the person types stays when the search changes, also in a detail that opened by itself', async () => {
  await open();
  const search = document.querySelector<HTMLInputElement>('input[type="search"]') ?? expect.fail('no search');
  const find = (words: string) => {
    search.value = words;
    search.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
  };
  show('All');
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
  await open({}, { CloudProviders: undefined, CodeHubAccounts: undefined });
  const alert = document.querySelector('.unread') ?? expect.fail('no words');
  expect(alert.textContent).toContain('Could not read the clouds: No CloudProviders.');
  expect(alert.textContent).toContain('Could not read the coding agents');
  expect(alert.textContent).not.toContain('sources');
  expect(names()).toContain('GitHub');
});

it('ITG-017: when the runner of this computer gives no answer, the page names it, keeps the rows and can try again', async () => {
  let words: string | null = 'The runner does not answer.';
  mocks.live = { call: () => Promise.resolve(words === null ? { ok: true, outcome: { outcome: 'models', models: {}, statuses: {} } } : { ok: false, words }) };
  try {
    await open();
    const alert = document.querySelector('.unread') ?? expect.fail('no words');
    expect(alert.textContent).toContain('Could not read the agents of this computer: The runner does not answer.');
    expect(names()).toContain('GitHub');
    words = null;
    alert.querySelector('button')?.click();
    await settled();
    expect(document.body.textContent).not.toContain('Could not read the agents of this computer');
  } finally {
    mocks.live = null;
  }
});

it('ITG-014: with Library on, the reading services are rows, and one that needs the person says so', async () => {
  const goodreads = { id: 'r1', provider: 'Goodreads', label: 'Shelf', state: 'expired', checked: null, nextRun: '' };
  const sent = await open({}, { LibraryConnections: { libraryConnections: [goodreads] } }, ['library']);
  expect(names()).toContain('Goodreads');
  show('All');
  expect(names().slice(-5)).toEqual(['Audible', 'Goodreads', 'Hardcover', 'Letterboxd', 'Dawarich']);
  expect(sent.filter((each) => each.operation === 'LibraryConnections')).toHaveLength(1);
  await choose('Goodreads');
  expect(detail().textContent).toContain('Needs attention');
  expect(detail().textContent).toContain('The approval ended.');
});

it('ITG-014: with Library off, the page asks for no reading account', async () => {
  const sent = await open();
  show('All');
  expect(names()).not.toContain('Goodreads');
  expect(sent.map((each) => each.operation)).not.toContain('LibraryConnections');
});

it('ITG-013: the page names the reading accounts when only they cannot be read', async () => {
  await open({}, {}, ['library']);
  expect(document.querySelector('.unread')?.textContent).toContain('Could not read the reading accounts: No LibraryConnections.');
});

const NOTHING = { Sources: { sources: [{ key: 'github', name: 'GitHub', accounts: [] }, { key: 'dawarich', name: 'Dawarich', accounts: [] }] }, CloudAccounts: { cloudAccounts: [] } };
const tile = (id: string) => document.querySelector<HTMLElement>(`[data-service="${id}"]`) ?? expect.fail(`no tile ${id}`);
const dialog = () => document.querySelector('[role="dialog"]');

it('ITG-001: with nothing connected, each service is a tile, and a press opens its own form', async () => {
  await open({}, NOTHING);
  expect([...document.querySelectorAll('[data-service]')].map((each) => each.getAttribute('data-service'))).toEqual(['agent-claude_code', 'agent-codex', 'source-github', 'cloud-hetzner', 'cloud-vultr', 'source-dawarich']);
  expect(document.querySelector('.list')).toBeNull();
  tile('cloud-vultr').click();
  await settled();
  expect(dialog()?.textContent).toContain('Connect Vultr');
  expect(dialog()?.textContent).toContain('API token');
});

it('ITG-012: a press on the tile of an agent starts its sign-in, and its end leads to the next thing', async () => {
  const signedIn = { hubAgentAccounts: [] as object[] };
  await open({}, { ...NOTHING, CodeHubAccounts: signedIn, CodeBots: { bots: [], devices: { edges: [] } } });
  const steps: { next: (value: unknown) => void }[] = [];
  (mocks.hub as { subscribe: unknown }).subscribe = (_: unknown, variables: { program?: string }, sink: { next: (value: unknown) => void }) => {
    if (variables.program === 'claude_code') steps.push(sink);
    return () => undefined;
  };
  const visited: string[] = [];
  const tab = { opener: {}, closed: false, close: () => undefined, location: { set href(url: string) { visited.push(url); } } };
  vi.stubGlobal('open', () => tab);
  tile('agent-claude_code').click();
  await settled();
  const [sink] = steps;
  const url = 'https://claude.com/cai/oauth/authorize?redirect_uri=https%3A%2F%2Fplatform.claude.com%2Foauth%2Fcode%2Fcallback';
  sink?.next({ hubAgentSignIn: { session: 's', state: 'CHALLENGE', url, code: null, expiresAt: null } });
  await settled();
  expect(visited, 'with no second press').toEqual([url]);
  signedIn.hubAgentAccounts = [anAccount({ program: 'claude_code' })];
  sink?.next({ hubAgentSignIn: { session: 's', state: 'SUCCEEDED', url: null, code: null, expiresAt: null } });
  await vi.waitFor(() => { flushSync(); expect(document.querySelector('.next')?.textContent).toContain('The hub is signed in to Claude Code'); });
  expect([...document.querySelectorAll('.next a')].map((each) => [each.textContent, each.getAttribute('href')])).toEqual([['Start a session', '/code?new'], ['Make a bot', '/code?bot=new']]);
  expect(names()).toEqual(['Claude Code']);
});

it('ITG-009: Add shows the kinds, and its search looks through all of them', async () => {
  await open();
  [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Add')?.click();
  await settled();
  const field = dialog()?.querySelector<HTMLInputElement>('input[type="search"]') ?? expect.fail('no search');
  field.value = 'dawa';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect([...(dialog()?.querySelectorAll('[data-service]') ?? [])].map((each) => each.getAttribute('data-service'))).toEqual(['source-dawarich']);
});

it('IT-10: a hub before accounts keeps one sign-in for each agent, and gets no request of an account', async () => {
  const sent = await open({}, { CodeBots: { bots: [], devices: { edges: [] } }, CodeHubAccounts: OLDER, CodeHubSignIns: { hubAgentSignIns: [{ program: 'codex', deviceId: null, copiedAt: '2026-12-31T10:00:00Z' }] } });
  expect(document.querySelector('[role="alert"]'), 'an older hub is no fault').toBeNull();
  await choose('Codex');
  expect(detail().textContent).toContain('Signed in on the hub');
  expect(detail().textContent).toContain('Remove the sign-in');
  expect(detail().textContent).not.toMatch(/Test|Add account|API key/);
  expect(sent.map(({ operation }) => operation).filter((name) => name.startsWith('CodeHubAccount'))).toEqual(['CodeHubAccounts']);
});

it('THR-341: Add account signs in to a second account with a name of its own', async () => {
  const held = { hubAgentAccounts: [anAccount()] };
  const sent = await open({}, { CodeHubAccounts: held });
  const started: unknown[] = [];
  let sink: { next: (value: unknown) => void } | undefined;
  (mocks.hub as { subscribe: unknown }).subscribe = (_: unknown, variables: { program?: string }, to: { next: (value: unknown) => void }) => {
    if (variables.program !== undefined) { started.push(variables); sink = to; }
    return () => undefined;
  };
  vi.stubGlobal('open', () => null);
  await choose('Codex');
  expect(sent.some(({ operation }) => operation === 'CodeHubSignIns'), 'the old read is for an older hub').toBe(false);
  [...detail().querySelectorAll('button')].find((each) => each.textContent.trim() === 'Add account')?.click();
  await settled();
  expect(started).toEqual([{ program: 'codex', label: 'Account 2' }]);
  held.hubAgentAccounts = [anAccount(), anAccount({ id: 'a2', label: 'Account 2', isDefault: false })];
  sink?.next({ hubAgentSignIn: { session: 's', state: 'SUCCEEDED', url: null, code: null, expiresAt: null } });
  await vi.waitFor(() => { flushSync(); expect(detail().textContent).toContain('Account 2'); });
  expect(dialog()).toBeNull();
});

it('THR-347: Test asks the hub for that account and reads the list until the hub has the result', async () => {
  const held = { hubAgentAccounts: [anAccount({ state: 'NOT_USED', lastWorkedAt: null })] };
  const sent = await open({ asked: 'agent-codex' }, { CodeHubAccounts: held, CodeHubAccountTest: { testHubAgentAccount: { id: 'a1' } } });
  vi.useFakeTimers();
  try {
    [...detail().querySelectorAll('button')].find((each) => each.textContent.trim() === 'Test')?.click();
    await vi.advanceTimersByTimeAsync(0);
    flushSync();
    expect(detail().textContent).toContain('Testing now');
    held.hubAgentAccounts = [anAccount({ lastWorkedAt: new Date().toISOString() })];
    await vi.advanceTimersByTimeAsync(2000);
    flushSync();
  } finally {
    vi.useRealTimers();
  }
  expect(detail().textContent).toContain('Working. Last worked');
  expect(sent.find(({ operation }) => operation === 'CodeHubAccountTest')?.variables).toEqual({ id: 'a1' });
});

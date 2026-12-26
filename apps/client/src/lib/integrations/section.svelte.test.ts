// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import type { HubResult } from '$lib/hub/hub';
import { account } from '$lib/sources/sources.fixture';
import IntegrationsSection from './IntegrationsSection.svelte';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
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

async function open(props: { asked?: string } = {}, answers: Readonly<Record<string, unknown>> = {}) {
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
  showScreen(IntegrationsSection, { ...props });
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

it('ITG-013: a part that fails is named and the other rows stay', async () => {
  await open({}, { CloudProviders: undefined, CodeHubSignIns: undefined });
  const alert = document.querySelector('.unread') ?? expect.fail('no words');
  expect(alert.textContent).toContain('Could not read the clouds: No CloudProviders.');
  expect(alert.textContent).toContain('Could not read the coding agents');
  expect(alert.textContent).not.toContain('sources');
  expect(names()).toContain('GitHub');
});

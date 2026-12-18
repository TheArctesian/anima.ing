// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import MobileCode from '../MobileCode.svelte';
import { button, fill, select } from '../remote/write.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
beforeEach(installAnimations);

const DEVICE = 'device-a';
const TARGET = { device: DEVICE, project: 'project-a', folder: '/work/project', program: 'codex', expiresAt: '2099-01-01T00:00:00Z' };
let url: URL;
let hub: Hub;
let app: ReturnType<typeof mount> | undefined;
vi.mock('$app/state', () => ({ page: { get url() { return url; } } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));

function open(answers: Record<string, unknown>, search = '', endpoint = 'https://hub.test/graphql', openNode?: () => void) {
  url = new URL(`https://hub.test/code${search}`);
  answers['MobileRemoteOperator'] ??= { me: { id: 'operator-a' } };
  const mock = fakeHub(answers);
  hub = { ...mock.hub, address: { ...mock.hub.address, http: endpoint } };
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body, props: openNode ? { openNode } : {} });
  return mock.requests;
}


async function leave(): Promise<void> {
  if (app !== undefined) await unmount(app);
  app = undefined;
}

afterEach(async () => {
  await leave();
  localStorage.clear();
  vi.restoreAllMocks();
});

it('filters projects across computers and clears elevated access when switching targets', async () => {
  open({ MobileRemoteTargets: { agentThreadStartTargets: [TARGET, { ...TARGET, device: 'studio', folder: '/other/site' }] } }, '?new');
  await vi.waitFor(() => { button('Choose project'); });
  button('Choose project').click();
  await vi.waitFor(() => { expect(document.querySelectorAll('.targets button')).toHaveLength(2); });
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  select(0, 3);
  flushSync();
  expect(document.body.textContent).toContain('without asking');
  const search = document.querySelector<HTMLInputElement>('.setup-fields input');
  if (!search) throw new Error('Missing project search');
  search.value = 'studio site codex';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect(document.querySelectorAll('.targets button')).toHaveLength(1);
  expect(document.querySelector('.targets + [role="status"]')?.textContent).toContain(TARGET.folder);
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  expect(document.querySelector('select')?.value).toBe('');
  expect(button('Done').disabled).toBe(true);
});

it.each(['/Users/person/Anima-Workspaces', '/Users/Shared/Anima-Workspaces-501', '/Users/person/My Projects'])('starts a new project from the phone on the selected computer in %s', async (folder) => {
  const other = { ...TARGET, folder: '/Users/other/Anima-Workspaces' };
  const chosen = { ...TARGET, folder, device: 'studio', project: 'studio-project' };
  const offers = { agentThreadStartTargets: [other, { ...chosen, expiresAt: '2020-01-01T00:00:00Z' }] };
  const requests = open({
    MobileRemoteTargets: offers,
    MobileRemoteStart: { code: 'unreachable', message: 'Lost response' },
  }, folder.endsWith('-501') ? '?new&project' : '?new');
  if (!folder.endsWith('-501')) {
    await vi.waitFor(() => { button('New project'); });
    button('New project').click();
  }
  await vi.waitFor(() => { expect(document.querySelector('input[aria-label="Project name"]')).not.toBeNull(); });
  fill('Build a timer');
  flushSync();
  const computer = document.querySelector<HTMLSelectElement>('select[aria-label="Run on"]');
  const name = document.querySelector<HTMLInputElement>('input[aria-label="Project name"]');
  if (!computer || !name) throw new Error('Missing project controls');
  computer.selectedIndex = 1;
  computer.dispatchEvent(new Event('change', { bubbles: true }));
  for (const value of ['../elsewhere', 'My timer']) {
    name.value = value;
    name.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    expect(button('Start thread').disabled).toBe(value !== 'My timer');
  }
  offers.agentThreadStartTargets = [chosen, other];
  button('Start thread').click();
  await vi.waitFor(() => {
    const calls = requests.filter((request) => request.operation === 'MobileRemoteStart');
    expect(calls).toHaveLength(1);
    expect(calls[0]?.variables['input']).toMatchObject({
      device: 'studio', project: 'studio-project', folder: folder + '/My timer', access: 'ask', program: 'codex',
      prompt: 'Build a timer',
    });
    expect(calls[0]?.variables['input']).toMatchObject({ prompt: expect.stringContaining('Build a timer') });
  });
});

it('prepares a supervised desktop clone for review without sending it automatically', async () => {
  const folder = '/Users/me/Anima-Workspaces';
  const requests = open({
    MobileRemoteTargets: { agentThreadStartTargets: [{ ...TARGET, folder }] },
    MobileRemoteStart: { code: 'unreachable', message: 'Lost response' },
  }, '?new');
  await vi.waitFor(() => { button('Choose project'); });
  button('Choose project').click();
  await vi.waitFor(() => { expect(document.querySelector('.targets button')).not.toBeNull(); });
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  const field = document.querySelector<HTMLInputElement>('input[placeholder="owner/repository"]');
  if (!field) throw new Error('Missing repository');
  for (const name of ['../bad', 'https://secret@github.com/a/b', 'owner/repo;cmd', 'owner/repo']) {
    field.value = name;
    field.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    expect(button('Review supervised prompt').disabled).toBe(name !== 'owner/repo');
  }
  button('Review supervised prompt').click();
  flushSync();
  expect(document.querySelector<HTMLInputElement>('input[aria-label="Project name"]')?.value).toBe('repo');
  expect(document.querySelector('textarea')?.value).toContain('https://github.com/owner/repo');
  expect(requests.some((item) => item.operation === 'MobileRemoteStart')).toBe(false);
  button('Start thread').click();
  await vi.waitFor(() => {
    expect(requests.find((item) => item.operation === 'MobileRemoteStart')?.variables['input'])
      .toMatchObject({ access: 'ask', device: DEVICE, folder: folder + '/repo', program: 'codex' });
  });
});

const signIn = { program: 'codex', deviceId: DEVICE, copiedAt: '2026-12-12T00:00:00Z' };
const runner = {
  state: 'READY', slots: 2, activeRuns: 1,
  programs: [{ program: 'codex', installed: true, version: '1.0' }, { program: 'claude_code', installed: false }],
};

async function openHub(extra: Record<string, unknown>, ready = true) {
  const requests = open({
    MobileRemoteTargets: { agentThreadStartTargets: [] },
    CodeHubRunner: { hubRunner: runner },
    CodeHubSignIns: { hubAgentSignIns: [signIn] },
    CodeSessionStartChoices: {
      agentThreadStartTargets: [], devices: { edges: [{ node: { id: DEVICE, name: 'studio' } }] },
      projects: { edges: [{ node: { repositories: [{ fullName: 'owner/site' }, { fullName: 'owner/web' }, { fullName: 'owner/old', archived: true }] } }] },
    },
    MobileHubStart: { code: 'unreachable', message: 'Lost response' },
    ...extra,
  }, '?new');
  await vi.waitFor(() => { button('Choose workspace'); });
  button('Choose workspace').click();
  flushSync();
  const summary = [...document.querySelectorAll('summary')].find((element) => element.textContent.includes('Run on the hub'));
  summary?.click();
  await vi.waitFor(() => { button(ready ? 'Use hub · Supervised' : 'Refresh hub'); });
  return requests;
}

it.each([false, true])('requires supervised hub consent with no desktops, supports saved workspaces: %s', async (supported) => {
  const requests = await openHub(supported ? { MobileHubWorkspaces: { hubRunner: { persistentWorkspaces: true } } } : {});
  expect(document.body.textContent).not.toContain('owner/old');
  select(0, 1);
  flushSync();
  expect(button('Use hub · Supervised').disabled).toBe(true);
  const checks = document.querySelectorAll<HTMLInputElement>('input[type=checkbox]');
  expect(checks).toHaveLength(supported ? 2 : 1);
  if (supported) {
    checks[0]?.click();
    flushSync();
    expect(document.body.textContent).toContain('The 512 MiB limit includes Git history. Push important changes.');
    select(0, 2);
    flushSync();
    expect(checks[0]?.checked).toBe(false);
    select(0, 1);
    flushSync();
    checks[0]?.click();
  }
  checks[supported ? 1 : 0]?.click();
  flushSync();
  button('Use hub · Supervised').click();
  flushSync();
  const prompt = document.querySelector('textarea');
  if (!prompt) throw new Error('Missing composer');
  prompt.value = 'Review site';
  prompt.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  button('Start thread').click();
  await vi.waitFor(() => {
    const input = requests.find((item) => item.operation === 'MobileHubStart')?.variables['input'];
    expect(input).toMatchObject({ device: null, project: 'github.com/owner/site', hubLoad: true, access: 'ask', prompt: 'Review site' });
    expect(input).not.toHaveProperty('folder');
    if (supported) expect(input).toHaveProperty('persistWorkspace', true);
    else expect(input).not.toHaveProperty('persistWorkspace');
  });
});

it('shows installed versions and blocks a full hub until refresh', async () => {
  const info = { hubRunner: { ...runner, activeRuns: 2 } };
  await openHub({ CodeHubRunner: info });
  expect(document.body.textContent).toContain('Busy · 0 of 2 slots free');
  expect(button('Codex').textContent).toContain('Installed · 1.0');
  expect(button('Claude Code').textContent).toContain('Installs on first run');
  select(0, 1);
  flushSync();
  document.querySelector<HTMLInputElement>('input[type=checkbox]')?.click();
  flushSync();
  expect(button('Use hub · Supervised').disabled).toBe(true);
  info.hubRunner = runner;
  button('Refresh hub').click();
  await vi.waitFor(() => { expect(button('Use hub · Supervised').disabled).toBe(false); });
});

it('requires confirmation before replacing or removing the selected program’s hub copy', async () => {
  const requests = await openHub({
    CodeSignInSources: { agentSignInSources: [
      { program: 'codex', deviceId: DEVICE, state: 'SIGNED_IN', copy: 'PERMITTED' },
      { program: 'codex', deviceId: 'offline', state: 'SIGNED_IN', copy: 'OFF' },
    ] },
    CodeHubSignInCopy: { copyAgentSignInToHub: signIn },
    CodeHubSignInRemove: { removeHubAgentSignIn: true },
  });
  document.querySelector<HTMLButtonElement>('.account')?.click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('sign-ins allow codex'); });
  document.querySelector<HTMLButtonElement>('.source button')?.click();
  flushSync();
  expect(document.body.textContent).toContain('Replace the hub’s copy');
  expect(requests.some((item) => item.operation === 'CodeHubSignInCopy')).toBe(false);
  button('Confirm copy').click();
  await vi.waitFor(() => { expect(requests.filter((item) => item.operation === 'CodeHubSignIns')).toHaveLength(2); });
  expect(requests.find((item) => item.operation === 'CodeHubSignInCopy')?.variables).toEqual({ program: 'codex', device: DEVICE });
  document.querySelector<HTMLButtonElement>('.account')?.click();
  flushSync();
  button('Remove from hub').click();
  flushSync();
  expect(requests.some((item) => item.operation === 'CodeHubSignInRemove')).toBe(false);
  button('Remove sign-in').click();
  await vi.waitFor(() => { expect(requests.find((item) => item.operation === 'CodeHubSignInRemove')?.variables).toEqual({ program: 'codex' }); });
});

it('keeps sign-in changes unavailable if the hub refuses person-only access', async () => {
  const requests = await openHub({ CodeHubSignIns: { code: 'FORBIDDEN', message: 'Access denied' } });
  expect(document.body.textContent).toContain('Only you may do it');
  expect(document.querySelector('.account')).toBeNull();
  expect(button('Use hub · Supervised').disabled).toBe(true);
  expect(requests.some((item) => item.operation === 'CodeSignInSources')).toBe(false);
});

it('explains an incompatible runner and keeps sign-in management available', async () => {
  await openHub({
    CodeHubRunner: { hubRunner: { ...runner, state: 'VERSION_MISMATCH' } },
    CodeHubSignIns: { hubAgentSignIns: [] },
  }, false);
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Update both to the same version.'); });
  expect(document.body.textContent).toContain('No sign-in on the hub');
  expect(document.body.textContent).not.toContain('Use hub · Supervised');
});


it('offers managed nodes for a new project even without desktop folders', async () => {
  const requests = open({
    MobileRemoteTargets: { agentThreadStartTargets: [] },
    CodeInboxNodes: { devices: { pageInfo: { hasNextPage: false }, edges: [
      { node: { id: DEVICE, name: 'Node A', os: 'LINUX', status: 'UP' } },
      { node: { id: 'offline', name: 'Node B', os: 'LINUX', status: 'DOWN', metricsSource: 'DAEMON', macAddress: '02:00:00:00:00:01' } },
    ] } },
    CodeWorkspaceInventory: { managedNodeWorkspaces: { device: DEVICE, available: true, workspaces: [] } },
  }, '?new&project', undefined, vi.fn());
  await vi.waitFor(() => expect(document.querySelector('select[aria-label="Run on"]')?.textContent).toContain('Node A'));
  expect(document.querySelector('select[aria-label="Run on"]')?.textContent).not.toContain('Node B');
  expect(document.body.textContent).toContain('Wake Node B');
  expect(requests.some((item) => item.operation === 'WakeDevice')).toBe(false);
  expect(requests.some((item) => item.operation === 'CodeWorkspaceSubmit')).toBe(false);
});

it('selects a permitted live source without creating or replacing the hub copy', async () => {
  const source = 'framework';
  const requests = open({
    MobileRemoteTargets: { agentThreadStartTargets: [] },
    CodeInboxNodes: { devices: { pageInfo: { hasNextPage: false }, edges: [
      { node: { id: DEVICE, name: 'Node A', os: 'LINUX', status: 'UP' } },
    ] } },
    CodeWorkspaceInventory: { managedNodeWorkspaces: { device: DEVICE, available: true, workspaces: [] } },
    CodeHubSignIns: { hubAgentSignIns: [] },
    CodeSignInSources: { agentSignInSources: [
      { program: 'codex', deviceId: source, state: 'SIGNED_IN', copy: 'PERMITTED' },
      { program: 'codex', deviceId: 'off', state: 'SIGNED_IN', copy: 'OFF' },
    ] },
  }, '?new&project', undefined, vi.fn());
  await vi.waitFor(() => expect(document.querySelector<HTMLSelectElement>('[aria-label="Sign-in source"]')?.value).toBe(source));
  const name = document.querySelector<HTMLInputElement>('input[aria-label="Project name"]');
  if (!name) throw new Error('Missing name');
  name.value = 'Timer';
  name.dispatchEvent(new Event('input', { bubbles: true }));
  fill('Build a timer');
  flushSync();
  expect(button('Start thread').disabled).toBe(false);
  expect(requests.some((item) => item.operation === 'CodeHubSignInCopy')).toBe(false);
  expect(document.body.textContent).not.toContain('Use off');
  expect(requests.some((item) => item.operation === 'CodeHubSignIns')).toBe(false);
  expect(document.body.textContent).toContain('until the workspace stops');
});

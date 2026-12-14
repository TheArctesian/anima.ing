// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import MobileCode from '../MobileCode.svelte';
import { button, select } from '../remote/write.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
beforeEach(installAnimations);

const DEVICE = 'device-a';
const TARGET = { device: DEVICE, project: 'project-a', folder: '/work/project', program: 'codex', expiresAt: '2099-01-01T00:00:00Z' };
let url: URL;
let hub: Hub;
let app: ReturnType<typeof mount> | undefined;
vi.mock('$app/state', () => ({ page: { get url() { return url; } } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));

function open(answers: Record<string, unknown>, search = '', endpoint = 'https://hub.test/graphql') {
  url = new URL(`https://hub.test/code${search}`);
  answers['MobileRemoteOperator'] ??= { me: { id: 'operator-a' } };
  const mock = fakeHub(answers);
  hub = { ...mock.hub, address: { ...mock.hub.address, http: endpoint } };
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body });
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
  expect(document.querySelector('textarea')?.value).toContain('https://github.com/owner/repo');
  expect(requests.some((item) => item.operation === 'MobileRemoteStart')).toBe(false);
  button('Start thread').click();
  await vi.waitFor(() => {
    expect(requests.find((item) => item.operation === 'MobileRemoteStart')?.variables['input'])
      .toMatchObject({ access: 'ask', device: DEVICE, folder, program: 'codex' });
  });
});

it('offers supervised hub checkout with explicit load consent even with zero desktop targets', async () => {
  const requests = open({
    MobileRemoteTargets: { agentThreadStartTargets: [] },
    CodeHubRunner: { hubRunner: { state: 'READY', programs: [{ program: 'codex' }] } },
    CodeSessionStartChoices: {
      agentThreadStartTargets: [], devices: { edges: [] },
      projects: { edges: [{ node: { repositories: [{ fullName: 'owner/site' }, { fullName: 'owner/old', archived: true }] } }] },
    },
    MobileHubStart: { code: 'unreachable', message: 'Lost response' },
  }, '?new');
  await vi.waitFor(() => { button('Choose workspace'); });
  button('Choose workspace').click();
  flushSync();
  const summary = [...document.querySelectorAll('summary')].find((element) => element.textContent.includes('Run on the hub'));
  summary?.click();
  await vi.waitFor(() => { button('Use hub · Supervised'); });
  expect(document.body.textContent).not.toContain('owner/old');
  select(0, 1);
  flushSync();
  expect(button('Use hub · Supervised').disabled).toBe(true);
  document.querySelector<HTMLInputElement>('input[type=checkbox]')?.click();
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
  });
});

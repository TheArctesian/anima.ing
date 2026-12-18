// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import MobileCode from '../MobileCode.svelte';
import { button, fill } from '../remote/write.fixture';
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

it('navigates the advertised tree without making ancestors selectable', async () => {
  open({ MobileRemoteTargets: { agentThreadStartTargets: [TARGET] } }, '?new');
  await vi.waitFor(() => { button('Choose project').click(); });
  await vi.waitFor(() => { button('Browse folders').click(); });
  flushSync();
  button('work').click();
  flushSync();
  expect(document.querySelector('.targets small')).toBeNull();
  button('project').click();
  flushSync();
  expect(document.querySelector('.targets small')?.textContent).toContain('Codex');
  button('Up one folder').click();
  flushSync();
  expect(document.querySelector('.targets small')).toBeNull();
});

it('uses the selected native sign-in only on an explicitly supervised launch', async () => {
  const target = { ...TARGET, nativeProfile: true, folder: '/Users/person/Anima-Workspaces' };
  const source = { deviceId: 'framework', program: 'codex', state: 'SIGNED_IN', copy: 'PERMITTED' };
  const requests = open({
    MobileRemoteTargets: { agentThreadStartTargets: [target] },
    MobileRemoteStart: { code: 'unreachable', message: 'Lost response' },
    CodeSignInSources: { agentSignInSources: [source] },
  }, '?new&project');
  await vi.waitFor(() => { expect(document.querySelector('option[value="framework"]')).not.toBeNull(); });
  const picker = document.querySelector<HTMLSelectElement>('select[aria-label="Sign-in source"]');
  const name = document.querySelector<HTMLInputElement>('input[aria-label="Project name"]');
  if (!picker || !name) throw new Error('Missing provider controls');
  expect(picker.value).toBe('');
  picker.value = 'framework';
  picker.dispatchEvent(new Event('change', { bubbles: true }));
  name.value = 'Timer';
  name.dispatchEvent(new Event('input', { bubbles: true }));
  fill('Build a timer');
  flushSync();
  button('Start thread').click();
  await vi.waitFor(() => {
    expect(requests.find((item) => item.operation === 'MobileRemoteStart')?.variables['input'])
      .toMatchObject({ device: DEVICE, access: 'ask', sharedSource: 'framework', program: 'codex' });
  });
});

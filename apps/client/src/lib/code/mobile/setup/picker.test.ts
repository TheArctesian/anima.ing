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

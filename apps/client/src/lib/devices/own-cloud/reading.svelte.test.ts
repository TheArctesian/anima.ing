// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { CloudApi, Server } from './api';
import OwnCloud from './OwnCloud.svelte';
import { OwnCloudState } from './own-cloud.svelte';

const JOINING: Server = { id: 's1', name: 'web-1', providerId: '40', imported: false, location: 'fsn1', type: 'cx23', state: 'JOINING', fault: null, takesInstall: false, deleteAt: null, idleMinutes: null, endFault: null, device: null, account: { id: 'a1', label: 'Work', provider: { name: 'Hetzner Cloud' } } };
const POLL_MS = 10;
const servers = vi.fn<CloudApi['servers']>();
const accounts = vi.fn<CloudApi['accounts']>();
let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
  servers.mockReset().mockResolvedValue({ ok: true, value: [JOINING] });
  accounts.mockReset().mockResolvedValue({ ok: true, value: [] });
});

afterEach(() => {
  vi.useRealTimers();
  if (app !== undefined) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function after(polls: number): Promise<void> {
  vi.advanceTimersByTime(polls * POLL_MS);
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

async function open(props: { active: boolean }): Promise<void> {
  Object.assign(props, { cloud: new OwnCloudState({ servers, accounts } as Partial<CloudApi> as CloudApi), pollMs: POLL_MS });
  app = mount(OwnCloud, { target: document.body, props: props as { active: boolean; cloud: OwnCloudState } });
  await after(0);
}

it('CVM-035: an account that was read first makes no news of the servers that joined before', async () => {
  const cloud = new OwnCloudState({ servers, accounts } as Partial<CloudApi> as CloudApi);
  const joined: Server = { ...JOINING, state: 'JOINED' };
  await cloud.loadAccounts();
  servers.mockResolvedValue({ ok: true, value: [joined] });
  expect(await cloud.load()).toBe(false);
  servers.mockResolvedValue({ ok: true, value: [joined, { ...joined, id: 's2' }] });
  expect(await cloud.load()).toBe(true);
});

it('CVM-030: a server that joins is followed only while the page is in sight', async () => {
  const props = $state({ active: true });
  await open(props);
  await after(1);
  expect(servers).toHaveBeenCalledTimes(2);
  flushSync(() => { props.active = false; });
  await after(5);
  expect(servers).toHaveBeenCalledTimes(2);
  flushSync(() => { props.active = true; });
  await after(1);
  expect(servers).toHaveBeenCalledTimes(3);
});

it('ITG-013: an error of the accounts stays while the servers are followed, and Try again reads the accounts', async () => {
  accounts.mockResolvedValueOnce({ ok: false, error: { code: 'INTERNAL', message: 'The accounts did not come.' } });
  await open({ active: true });
  await after(3);
  expect(document.body.textContent).toContain('The accounts did not come.');
  [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Try again')?.click();
  await after(0);
  expect(document.body.textContent).not.toContain('The accounts did not come.');
});

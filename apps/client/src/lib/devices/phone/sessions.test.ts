// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '../hub.fixture';
import { device } from '../screen/screen.fixture.svelte';
import ThreadSessions from './ThreadSessions.svelte';

const current = vi.hoisted(() => ({ hub: undefined as unknown, openSession: vi.fn() }));
vi.mock('$lib/hub/context', () => ({ useHub: () => current.hub }));
vi.mock('$lib/sessions/sessions.svelte', () => ({ useSessions: () => current }));
let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (app) await unmount(app);
  current.openSession.mockClear();
});

async function show() {
  const target = document.createElement('div');
  const answer = {
    agentThread: { summary: { id: 'task', deviceId: 'one', onHub: false } },
    device: device('one', { name: 'Mini', rdp: { enabled: true } }),
  };
  current.hub = fakeHub({ PhoneThreadComputer: answer }).hub;
  app = mount(ThreadSessions, { target, props: { thread: 'task', device: 'one' } });
  await vi.waitFor(() => expect(target.querySelectorAll('button')).toHaveLength(2));
  return { target, answer };
}

it('M4-5: offers inspection separately from control and suppresses duplicate starts', async () => {
  const { target } = await show();
  const [view, control] = target.querySelectorAll('button');
  expect(view?.textContent).toBe('View RDP');
  view?.click();
  view?.click();
  await vi.waitFor(() => expect(current.openSession).toHaveBeenCalledTimes(1));
  expect(current.openSession).toHaveBeenCalledWith(expect.objectContaining({ deviceId: 'one', protocol: 'RDP', viewOnly: true }));
  control?.click();
  await vi.waitFor(() => expect(current.openSession).toHaveBeenCalledTimes(2));
  expect(current.openSession.mock.calls[1]?.[0]).not.toHaveProperty('viewOnly');
});

it('M4-5: refuses a stale thread target even when the device name matches', async () => {
  const { target, answer } = await show();
  answer.agentThread.summary.deviceId = 'two';
  target.querySelector('button')?.click();
  await vi.waitFor(() => expect(target.querySelector('[role="alert"]')).not.toBeNull());
  expect(current.openSession).not.toHaveBeenCalled();
});

it('M4-5: refuses a protocol that the hub disabled after the menu opened', async () => {
  const { target, answer } = await show();
  answer.device = device('one');
  target.querySelector('button')?.click();
  await vi.waitFor(() => expect(target.querySelector('[role="alert"]')).not.toBeNull());
  expect(current.openSession).not.toHaveBeenCalled();
});

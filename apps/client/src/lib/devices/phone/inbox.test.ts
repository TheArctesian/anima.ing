// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { fakeHub } from '../hub.fixture';
import DeviceScreen from '../screen/DeviceScreen.svelte';
import { CARDS, device, devicesAnswer } from '../screen/screen.fixture.svelte';
import { endTransitionsAtOnce } from '../transitions.fixture';

const current = vi.hoisted(() => ({ hub: undefined as unknown }));
vi.mock('$lib/hub/context', () => ({ useHub: () => current.hub }));
vi.mock('$lib/nav/phone/layout.svelte', () => ({ phoneLayout: () => true }));
endTransitionsAtOnce();

it('M2-18: refreshing after another client answers removes the count from the correct device', async () => {
  const nodes = [{ id: 'question', deviceId: 'a', program: 'codex', title: 'Review', activityAt: new Date().toISOString(), state: 'needs_you' }];
  const devices = [device('a', { name: 'Mini' }), device('b', { name: 'Mini' })];
  current.hub = fakeHub({
    Devices: devicesAnswer(devices),
    PhoneRequests: { agentThreads: { nodes, pageInfo: { hasNextPage: false, endCursor: null } } },
    PhoneProblems: devicesAnswer([]),
    PhoneMachines: devicesAnswer([]),
  }).hub;
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(DeviceScreen, {
    target,
    props: { query: CARDS, onQueryChange: vi.fn(), onAddDevice: vi.fn(), onConnect: vi.fn() },
  });
  try {
    await vi.waitFor(() => expect(target.querySelector('[aria-label="1 pending request"]')).not.toBeNull());
    expect(target.querySelector('[data-device-id="a"]')?.textContent).toContain('1 request');
    expect(target.querySelector('[data-device-id="b"]')?.textContent).not.toContain('1 request');
    target.querySelector<HTMLButtonElement>('[aria-label="1 pending request"]')?.click();
    await vi.waitFor(() => expect(document.querySelector('[role="dialog"] a')?.textContent).toContain('Review'));
    nodes.length = 0;
    window.dispatchEvent(new Event('online'));
    await vi.waitFor(() => expect(target.querySelector('[aria-label="1 pending request"]')).toBeNull());
    expect(target.textContent).not.toContain('1 request');
    expect(document.querySelector('[role="dialog"] a')).toBeNull();
    expect(document.querySelector('[role="dialog"] [role="status"]')?.textContent).toBe('No pending requests.');
    document.querySelector<HTMLButtonElement>('[role="dialog"] button[aria-label="Close"]')?.click();
    await vi.waitFor(() => expect(document.activeElement).toBe(target.querySelector('[aria-label="Add device"]')));
  } finally {
    await unmount(app);
    target.remove();
  }
});

// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import MobileInventory from './MobileInventory.svelte';

const NODE = 'selected-node';
const ELSEWHERE = 'another-node';

it('loads the selected node inventory only when requested, and distinguishes an absent report', async () => {
  let published = true;
  const report = {
    receivedAt: '2026-12-01T12:00:00Z',
    apple: {
      simulatorRuntimes: { state: 'READ', entries: [{ identifier: 'iOS-Synthetic-Test', version: '27.0', available: true }] },
      deviceTypes: { state: 'MISSING', entries: null },
    },
    android: { sdkPackages: { state: 'MISSING', entries: null }, emulator: { state: 'UNSUPPORTED', version: null } },
  };
  const fake = fakeHub({ get CodeMobileInventory() { return { capabilities: [
    { device: { id: ELSEWHERE }, mobileTools: { ...report, apple: {
      ...report.apple, simulatorRuntimes: { state: 'READ', entries: [{ identifier: 'iOS-Different-Node', version: '99.0', available: true }] },
    } } },
    { device: { id: NODE }, mobileTools: published ? report : null },
  ] }; } });
  const view = mount(MobileInventory, { target: document.body, props: { hub: fake.hub, device: NODE } });
  try {
    expect(fake.requests).toHaveLength(0);
    const disclosure = document.querySelector('details') ?? expect.fail('Missing device inventory disclosure');
    disclosure.open = true;
    disclosure.dispatchEvent(new Event('toggle'));
    await vi.waitFor(() => expect(disclosure.textContent).toContain('iOS-Synthetic-Test'));
    expect(disclosure.textContent).toContain('Tool missing');
    expect(disclosure.textContent).not.toContain('iOS-Different-Node');
    published = false;
    disclosure.querySelector('button')?.click();
    await vi.waitFor(() => expect(disclosure.textContent).toContain('This node has not reported mobile tools.'));
    expect(disclosure.textContent).not.toContain('iOS-Synthetic-Test');
  } finally {
    await unmount(view);
    document.body.replaceChildren();
  }
});

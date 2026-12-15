// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { BROWSER, DESKTOP_MAC } from '$lib/platform/answers.fixture';
import type { Hub } from '$lib/hub/hub';
import { fakeHub } from '$lib/devices/hub.fixture';
import { CARDS, device as cardDevice, devicesAnswer } from '$lib/devices/screen/screen.fixture.svelte';
import { forgetStandingDevices, standingDevices } from '$lib/devices/screen/standing.svelte';
import { browserClock } from '$lib/motion/loading/loading';
import { current, mountPage, settle, show } from '../harness/page.harness';
import { ID, OTHER_ID, answers, device, event, route } from '../page.fixture.svelte';

const hosting = vi.hoisted(() => ({ answers: undefined as unknown }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => hosting.answers }));
const panel = () => document.querySelector('[role="tabpanel"]');
const NO_EVENTS = { events: { pageInfo: { hasNextPage: false }, edges: [] } };
const DESKTOP_ONLY = /updates?\b|log folder|this mac|system settings|pop.?out|web view/i;

beforeEach(() => {
  hosting.answers = BROWSER;
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe('the device page with the browser answers (criterion 2, G-1)', () => {
  it('CLI-001, LOG-008: the logs panel renders this device\'s events', async () => {
    await show(answers({ Events: { events: { pageInfo: { hasNextPage: false }, edges: [{ node: event('e1', ID, 'Check failed') }] } } }), '?tab=logs');
    expect(panel()?.id).toBe('device-panel-logs');
    expect(panel()?.textContent).toContain('Check failed');
  });

  it('CLI-001, D-11: the status pill renders, and a live event of this device updates it', async () => {
    const fake = await show(answers({ Events: NO_EVENTS }));
    const pill = () => document.querySelector('header .status')?.textContent;
    expect(pill()).toContain('Up');
    fake.push('DeviceStatusChanged', { deviceStatusChanged: { deviceId: OTHER_ID, status: 'DOWN', at: '2026-11-04T10:01:00Z' } });
    await settle();
    expect(pill()).toContain('Up');
    fake.push('DeviceStatusChanged', { deviceStatusChanged: { deviceId: ID, status: 'DOWN', at: '2026-11-04T10:01:00Z' } });
    await settle();
    expect(pill()).toContain('Down');
  });

  it.each(['', '?tab=checks', '?tab=sessions', '?tab=logs', '?tab=settings'])(
    'CLI-001, UPD-001, D-5: with %j no control is named for a desktop feature',
    async (search) => {
      await show(
        answers({
          Events: NO_EVENTS,
          DeviceSessions: { sessions: { pageInfo: { hasNextPage: false }, edges: [] } },
        }),
        search,
      );
      const controls = [...document.querySelectorAll('button, a, [role="tab"], [role="menuitem"], label')].map(
        (each) => `${each.textContent} ${each.getAttribute('aria-label') ?? ''}`,
      );
      expect(controls.filter((text) => DESKTOP_ONLY.test(text))).toEqual([]);
      expect(panel()).not.toBeNull();
    },
  );

  it.each([
    { name: 'the browser answers', opens: 'a browser tab', platform: BROWSER, browserTabs: 1, webViewTabs: 0 },
    { name: 'the desktop answers', opens: 'a web view tab', platform: DESKTOP_MAC, browserTabs: 0, webViewTabs: 1 },
  ] as const)('CLI-001, WEB-011: with $name the Web button opens $opens', async ({ platform, browserTabs, webViewTabs }) => {
    hosting.answers = platform;
    const open = vi.spyOn(window, 'open').mockReturnValue(null);
    const web = { id: 'w1', deviceId: ID, label: 'Admin', url: 'http://nas.lan/', openIn: 'ANIMA_TAB' as const, pinnedFingerprintSha256: null, pinnedAt: null };
    await show(answers({ Device: { device: device({ webInterfaces: [web] }) } }));
    document.querySelector<HTMLButtonElement>('button[aria-label="Open Admin of nas"]')?.click();
    await settle();
    expect(open).toHaveBeenCalledTimes(browserTabs);
    expect(current.opened).toHaveLength(webViewTabs);
  });
});

describe('the device page while the device loads (D-9)', () => {
  it('D-9: the open tab has a busy panel under the tabs, which the device\'s panel replaces', async () => {
    const fake = fakeHub(answers());
    let release: () => void = () => undefined;
    const held = new Promise<void>((resolve) => {
      release = resolve;
    });
    current.hub = {
      ...fake.hub,
      request: async (document: Parameters<typeof fake.hub.request>[0], variables: Parameters<typeof fake.hub.request>[1]) => {
        if (document.definitions.some((each) => 'name' in each && each.name?.value === 'DeviceOpen')) await held;
        return fake.hub.request(document, variables);
      },
    };
    route.search = '?tab=sessions';
    await mountPage();
    expect(document.querySelector('[role="tablist"]')).not.toBeNull();
    expect(panel()?.getAttribute('aria-busy')).toBe('true');
    expect(panel()?.id).toBe('device-panel-sessions');
    release();
    await settle();
    expect(panel()?.id).toBe('device-panel-sessions');
  });

  it('D-9: a device of the held list draws its header from the row before the hub answers, and the answer then replaces it', async () => {
    const fake = fakeHub(answers({ Devices: devicesAnswer([cardDevice(ID, { name: 'listed nas' })]), Tags: { tags: [] }, Sites: { sites: [] } }));
    let release: () => void = () => undefined;
    const held = new Promise<void>((resolve) => {
      release = resolve;
    });
    const hub: Hub = {
      ...fake.hub,
      request: (async (document: Parameters<typeof fake.hub.request>[0], variables: Parameters<typeof fake.hub.request>[1]) => {
        if (document.definitions.some((each) => 'name' in each && each.name?.value === 'DeviceOpen')) await held;
        return fake.hub.request(document, variables);
      }) as Hub['request'],
    };
    current.hub = hub;
    await standingDevices(hub, browserClock).listing.load(CARDS);
    await mountPage();
    expect(document.querySelector('h1')?.textContent).toContain('listed nas');
    release();
    await settle();
    expect(document.querySelector('h1')?.textContent).toContain('nas');
    expect(document.querySelector('h1')?.textContent).not.toContain('listed');
    forgetStandingDevices(hub);
  });
});

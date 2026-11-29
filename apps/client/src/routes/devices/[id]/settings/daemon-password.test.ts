// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { endTransitionsAtOnce } from '$lib/devices/transitions.fixture';
import Page from '../+page.svelte';
import { parseDeviceId } from '../device-id';
import { ID, answers, device, route } from '../page.fixture.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const current = vi.hoisted(() => ({ hub: undefined as unknown, goto: [] as [string, unknown][], opened: [] as unknown[] }));
vi.mock('$lib/hub/context', () => ({ useHub: () => current.hub }));
vi.mock('$lib/sessions/sessions.svelte', () => ({
  useSessions: () => ({ openSession: (request: unknown) => current.opened.push(request) }),
}));
vi.mock('$app/navigation', () => ({
  goto: (href: string, options: unknown) => {
    current.goto.push([href, options]);
    return Promise.resolve();
  },
}));
vi.mock('$app/state', async () => {
  const { route: shown } = await import('../page.fixture.svelte');
  return {
    page: {
      get url() {
        return new URL(`/devices/${shown.param}${shown.search}`, 'http://localhost');
      },
      get params() {
        return { id: shown.param };
      },
      get state() {
        return shown.state;
      },
    },
  };
});

endTransitionsAtOnce();

let app: ReturnType<typeof mount> | undefined;

async function settle(): Promise<void> {
  for (let turn = 0; turn < 8; turn += 1) await tick();
  flushSync();
}

async function show(hubAnswers = answers(), search = ''): Promise<ReturnType<typeof fakeHub>> {
  route.search = search;
  const fake = fakeHub(hubAnswers);
  current.hub = fake.hub;
  app = mount(Page, { target: document.body, props: { data: { id: parseDeviceId(route.param) } } });
  await settle();
  return fake;
}

function button(label: string, within = 'body'): HTMLButtonElement {
  const found = [...document.querySelectorAll<HTMLButtonElement>(`${within} button`)].find(
    (candidate) => candidate.textContent.replace(/\p{Co}/gu, '').trim() === label || candidate.getAttribute('aria-label') === label,
  );
  if (!found) throw new Error(`no button ${label}`);
  return found;
}

beforeEach(() => {
  current.goto = [];
  current.opened = [];
  route.param = ID;
  route.state = {};
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function openRow(protocol: 'rdp' | 'vnc'): Promise<void> {
  const toggle = document.querySelector<HTMLButtonElement>(`[data-connection="${protocol}"] [aria-expanded]`);
  if (toggle === null) throw new Error(`no ${protocol} row`);
  if (toggle.getAttribute('aria-expanded') !== 'true') toggle.click();
  await settle();
}

const sent = (fake: ReturnType<typeof fakeHub>, operation: string) => fake.requests.filter((request) => request.operation === operation);

describe('settings VNC password set by the daemon (LVS-001, LVS-006)', () => {
  function daemonDevice() {
    const base = device({ metricsSource: 'DAEMON' });
    return device({ metricsSource: 'DAEMON', vnc: { ...base.vnc, enabled: true, credentialStored: true, credentialSource: 'DAEMON' } });
  }

  it('LVS-001: a Linux device whose daemon set the password has no field to type it, and says the computer manages it', async () => {
    await show(answers({ Device: { device: daemonDevice() } }), '?tab=settings&section=vnc');
    await openRow('vnc');
    const row = document.querySelector('[data-connection="vnc"]');
    expect(row?.textContent).toContain('The computer manages this password.');
    expect(document.getElementById('device-vnc-password')).toBeNull();
    expect([...(row?.querySelectorAll('button') ?? [])].some((each) => each.textContent.trim() === 'Add password' || each.textContent.trim() === 'Replace')).toBe(false);
  });

  it('LVS-006: Make a new password asks the hub, sends no password, and shows the answer', async () => {
    const fake = await show(
      answers({
        Device: { device: daemonDevice() },
        SetUpScreenSharing: { setUpScreenSharing: { state: 'SET', message: null } },
      }),
      '?tab=settings&section=vnc',
    );
    await openRow('vnc');
    button('Make a new password', '[data-connection="vnc"]').click();
    await settle();
    expect(sent(fake, 'SetUpScreenSharing')).toEqual([{ operation: 'SetUpScreenSharing', variables: { deviceId: ID } }]);
    expect(sent(fake, 'SetVncCredential')).toEqual([]);
    expect([...document.querySelectorAll('[data-connection="vnc"] [role="status"]')].map((each) => each.textContent)).toContain('The computer turned on screen sharing with a new VNC password.');
  });

  it('LVS-006: a Linux device with no daemon keeps the password field', async () => {
    const base = device();
    await show(answers({ Device: { device: device({ vnc: { ...base.vnc, enabled: true } }) } }), '?tab=settings&section=vnc');
    await openRow('vnc');
    expect(document.querySelector('[data-connection="vnc"]')?.textContent).not.toContain('Make a new password');
    button('Add password', '[data-connection="vnc"]');
  });
});

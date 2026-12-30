// @vitest-environment jsdom
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { thisComputerShell, type ThisComputerShell } from '$lib/desktop/daemon/shell';
import type { DaemonCalls } from '../install.svelte';
import { ThisComputerInstall } from '../this-computer.svelte';
import { fakeHub } from '$lib/devices/hub.fixture';
import { CODE, ENROLMENT, button, click, settle, setUp, show, tearDown, text } from './panel.fixture';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const tauri = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: vi.fn(() => true) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: tauri.invoke, isTauri: tauri.isTauri }));

/** ADR-005: the hub names its VPN login server. */
const desktopShell = () => thisComputerShell(fakeHub({ VpnLoginServer: { vpnLoginServer: 'https://hs.anima.ing' } }).hub);

const HERE = '100.64.0.9';
const MACHINE = { name: 'nas', user: 'ada', os: 'LINUX', vpnAddress: HERE, sshListening: true };
const INSTALLED = { DaemonStatus: { device: { id: 'd1', metricsSource: 'DAEMON', metricsStale: false } } };

function shellAnswers(install: () => Promise<unknown>, bundled = true): void {
  tauri.invoke.mockImplementation((command: string) => {
    if (command === 'this_machine_read') return Promise.resolve(MACHINE);
    if (command === 'daemon_bundled') return Promise.resolve(bundled);
    if (command === 'daemon_install') return install();
    return Promise.reject(new Error(`unexpected ${command}`));
  });
}

const offered = () => [...document.querySelectorAll('button')].some((each) => each.textContent.trim() === 'Install on this computer');
const installCalls = () => tauri.invoke.mock.calls.filter(([command]) => command === 'daemon_install');

beforeEach(() => {
  setUp();
  tauri.invoke.mockReset();
  tauri.isTauri.mockReturnValue(true);
});
afterEach(tearDown);

describe('Install daemon through Anima Link', () => {
  it('installs on the Mac identified by its active Link key', async () => {
    const origin = 'http://127.0.0.1:41001';
    const host = 'fd41:4e49:4d41::7';
    const { hub } = fakeHub({
      LinkDevices: { linkDevices: [{ key: 'other-key', address: 'fd41:4e49:4d41::8' }, { key: 'mac-key', address: host }] },
    });
    tauri.invoke.mockImplementation((command: string) => {
      if (command === 'link_status') return Promise.resolve({ joined: true, state: 'up', port: 41001, publicKey: 'mac-key' });
      if (command === 'daemon_bundled') return Promise.resolve(true);
      if (command === 'daemon_install') return Promise.resolve(null);
      return Promise.reject(new Error(`unexpected ${command}`));
    });
    const shell = thisComputerShell({ ...hub, address: { ...hub.address, origin } });
    await show({ ...ENROLMENT, ...INSTALLED }, { host: 'FD41:4E49:4D41:0:0:0:0:7', origin, shell });
    expect(offered()).toBe(true);
    await click('Install on this computer');
    expect(installCalls()).toEqual([['daemon_install', { code: CODE, origin }]]);
  });
});

describe('Install daemon on this computer, in the desktop app (MET-019, D-10 d)', () => {
  it('MET-019: the code goes from the hub to the shell with the origin, and is never shown or copied', async () => {
    shellAnswers(() => Promise.resolve(null));
    const { fake, copied } = await show({ ...ENROLMENT, ...INSTALLED }, { host: HERE, shell: desktopShell() });
    expect(offered()).toBe(true);
    await click('Install on this computer');
    expect(installCalls()).toEqual([['daemon_install', { code: CODE, origin: 'https://hub.test' }]]);
    expect(fake.requests.map((each) => each.operation)).toEqual(['EnrolDaemon', 'DaemonStatus']);
    expect(text()).not.toContain(CODE);
    expect(document.querySelector('pre')).toBeNull();
    expect(copied).toEqual([]);
    expect(text()).toContain('Waiting for the first readings…');
    fake.push('MetricsAdded', { metricsAdded: { deviceId: 'd1', at: '2026-11-09T10:00:10Z', samples: [], readings: null } });
    await settle();
    expect(text()).toContain('Sent every 10 seconds');
  });

  it('LOG-007: a shell error shows fixed text, never the shell message or the code, and the command stays as the way round', async () => {
    shellAnswers(() => Promise.reject({ code: 'untrusted', message: `raw ${CODE}` }));
    await show(ENROLMENT, { host: HERE, shell: desktopShell() });
    await click('Install on this computer');
    const alert = document.querySelector('[role="alert"]')?.textContent ?? '';
    expect(alert).toContain('Run `chmod g-w,o-w` on it, and `setfacl -b` for an ACL');
    expect(text()).not.toContain(CODE);
    expect(text()).not.toContain('raw');
    expect(button('Show install command')).toBeDefined();
  });

  it('WIN2: a Windows permission refusal gives Windows security steps without exposing the code', async () => {
    Object.defineProperty(navigator, 'userAgent', { configurable: true, value: 'Mozilla/5.0 (Windows NT 10.0)' });
    shellAnswers(() => Promise.reject({ code: 'untrusted', message: `raw ${CODE}` }));
    await show(ENROLMENT, { host: HERE, shell: desktopShell() });
    await click('Install on this computer');
    const alert = document.querySelector('[role="alert"]')?.textContent ?? '';
    expect(alert).toContain('Properties → Security');
    expect(alert).not.toContain('chmod');
    expect(text()).not.toContain(CODE);
    expect(text()).not.toContain('raw');
  });

  it('MET-019: a second press while the shell works does not make a second code', async () => {
    let finish: (value: unknown) => void = () => undefined;
    shellAnswers(() => new Promise((resolve) => { finish = resolve; }));
    const { fake } = await show({ ...ENROLMENT, ...INSTALLED }, { host: HERE, shell: desktopShell() });
    await click('Install on this computer');
    await click('Installing…');
    expect(fake.requests.filter((each) => each.operation === 'EnrolDaemon')).toHaveLength(1);
    finish(null);
  });

  it('MET-019: a hub refusal of the code stops before the shell is asked', async () => {
    shellAnswers(() => Promise.resolve(null));
    await show({ EnrolDaemon: { code: 'FORBIDDEN', message: 'Not allowed.' } }, { host: HERE, shell: desktopShell() });
    await click('Install on this computer');
    expect(installCalls()).toEqual([]);
    expect(document.querySelector('[role="alert"]')?.textContent).toContain('Not allowed.');
  });
});

describe('Install daemon: the command panel where the app cannot install (MET-019, D-10 b)', () => {
  it('R-060: another device gets only the command', async () => {
    shellAnswers(() => Promise.resolve(null));
    await show(ENROLMENT, { host: '100.64.0.10', shell: desktopShell() });
    expect(offered()).toBe(false);
    expect(button('Install daemon')).toBeDefined();
    expect(tauri.invoke.mock.calls.map(([command]) => command)).not.toContain('daemon_bundled');
  });

  it('D-10 d: an app that carries no daemon gets only the command', async () => {
    shellAnswers(() => Promise.resolve(null), false);
    await show(ENROLMENT, { host: HERE, shell: desktopShell() });
    expect(offered()).toBe(false);
    await click('Install daemon');
    expect(document.querySelector('pre')?.textContent).toContain('anima-daemon');
    expect(installCalls()).toEqual([]);
  });

  it('CLI-001: in a browser the shell is never asked', async () => {
    tauri.isTauri.mockReturnValue(false);
    await show(ENROLMENT, { host: HERE, shell: desktopShell() });
    expect(offered()).toBe(false);
    expect(tauri.invoke).not.toHaveBeenCalled();
  });
});

const DEVICE = { id: 'd1', host: HERE };
const CODE_MADE = { ok: true as const, value: { code: CODE, expiresAt: '2026-11-09T10:15:00Z' } };

function pending<T>(): { promise: Promise<T>; settle: (value: T) => void } {
  let settle: (value: T) => void = () => undefined;
  const promise = new Promise<T>((resolve) => { settle = resolve; });
  return { promise, settle };
}

function shellOf(overrides: Partial<ThisComputerShell>): ThisComputerShell {
  return {
    ownsHost: () => Promise.resolve(true),
    bundled: () => Promise.resolve(true),
    leftOlder: () => Promise.resolve(null),
    install: () => Promise.resolve({ ok: true }),
    ...overrides,
  };
}

async function offeredInstall(calls: Pick<DaemonCalls, 'enrolDaemon'>, shell: ThisComputerShell): Promise<ThisComputerInstall> {
  const here = new ThisComputerInstall(calls, shell, DEVICE, 'https://hub.test');
  await here.check();
  expect(here.offered).toBe(true);
  return here;
}

describe('Install daemon on this computer: nothing changes after the panel closes (MET-019, LOG-007)', () => {
  it('MET-019: closed while this computer is read: nothing is offered and the shell is asked no more', async () => {
    const machine = pending<boolean>();
    const bundled = vi.fn(() => Promise.resolve(true));
    const here = new ThisComputerInstall({ enrolDaemon: vi.fn() }, shellOf({ ownsHost: () => machine.promise, bundled }), DEVICE, 'https://hub.test');
    const checking = here.check();
    here.dispose();
    machine.settle(true);
    await checking;
    expect(here.offered).toBe(false);
    expect(bundled).not.toHaveBeenCalled();
  });

  it('MET-019: closed while the shell says whether it carries the daemon: nothing is offered', async () => {
    const bundled = pending<boolean>();
    const here = new ThisComputerInstall({ enrolDaemon: vi.fn() }, shellOf({ bundled: () => bundled.promise }), DEVICE, 'https://hub.test');
    const checking = here.check();
    await tick();
    here.dispose();
    bundled.settle(true);
    await checking;
    expect(here.offered).toBe(false);
  });

  it('LOG-007: closed while the code is made: the code never goes to the shell, and the state is unchanged', async () => {
    const made = pending<typeof CODE_MADE>();
    const install = vi.fn(() => Promise.resolve({ ok: true as const }));
    const here = await offeredInstall({ enrolDaemon: () => made.promise }, shellOf({ install }));
    const installing = here.install();
    here.dispose();
    made.settle(CODE_MADE);
    expect(await installing).toBe(false);
    expect(install).not.toHaveBeenCalled();
    expect([here.installed, here.error]).toEqual([false, null]);
  });

  it('MET-019: closed while the shell installs: neither success nor failure is shown, and the caller is told no', async () => {
    for (const answer of [{ ok: true as const }, { ok: false as const, problem: 'enrol' as const, message: 'refused' }]) {
      const done = pending<typeof answer>();
      const here = await offeredInstall({ enrolDaemon: () => Promise.resolve(CODE_MADE) }, shellOf({ install: () => done.promise }));
      const installing = here.install();
      await tick();
      here.dispose();
      done.settle(answer);
      expect(await installing).toBe(false);
      expect([here.installed, here.error]).toEqual([false, null]);
    }
  });

  it('MET-019: the panel closed during an install does not read the daemon state afterwards', async () => {
    let finish: (value: unknown) => void = () => undefined;
    shellAnswers(() => new Promise((resolve) => { finish = resolve; }));
    const { fake } = await show({ ...ENROLMENT, ...INSTALLED }, { host: HERE, shell: desktopShell() });
    await click('Install on this computer');
    await tearDown();
    finish(null);
    await tick();
    await tick();
    expect(fake.requests.map((each) => each.operation)).toEqual(['EnrolDaemon']);
  });
});

it.each([true, false])('requires a confirmed local identity before opting out and revoking (still local %s)', async (same) => {
  const origin = 'https://enrollment.test';
  const key = 'anima.enrollment.off:' + origin;
  const ownsHost = vi.fn().mockResolvedValueOnce(true).mockResolvedValue(same);
  const { fake } = await show({
    DaemonStatus: { device: { id: 'd1', metricsSource: 'DAEMON', metricsStale: false } },
    RevokeDaemonToken: { revokeDaemonToken: { id: 'd1', metricsSource: 'DAEMON', metricsStale: true } },
  }, { origin, source: 'DAEMON', shell: shellOf({ ownsHost }) });
  try {
    await click('Unenroll');
    expect(localStorage.getItem(key)).toBeNull();
    await click('Unenroll', '[role="dialog"]');
    expect(localStorage.getItem(key)).toBe(same ? '1' : null);
    expect(fake.requests.filter((request) => request.operation === 'RevokeDaemonToken')).toHaveLength(same ? 1 : 0);
    if (!same) expect(text()).toContain('The computer changed');
  } finally { localStorage.removeItem(key); }
});

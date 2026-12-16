import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { HubError, HubResult } from '$lib/hub/hub';
import { forgetDaemonHere, installDaemonHere, installDaemonOnThisComputer, type DaemonHereParts, type HubDevice } from './here';

const tauri = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: () => true }));
vi.mock('@tauri-apps/api/core', () => tauri);
vi.mock('@tauri-apps/plugin-log', () => ({ warn: () => Promise.resolve() }));

const ADDRESS = 'fd41:4e49:4d41::7';
const HUB_DEVICES: readonly HubDevice[] = [
  { id: 'hub', host: 'localhost', metricsSource: 'DAEMON' },
  { id: 'mac', host: 'FD41:4E49:4D41:0:0:0:0:7', metricsSource: 'NONE' },
  { id: 'linux', host: 'fd41:4e49:4d41::2', metricsSource: 'NONE' },
];
const CODE = 'anima_enrol_AbCdEfGhIjKlMnOpQrStUv';
const ORIGIN = 'http://127.0.0.1:41001';

const ok = <T>(value: T): HubResult<T> => ({ ok: true, value });
const denied: HubResult<never> = { ok: false, error: { code: 'FORBIDDEN', message: 'x' } satisfies HubError };

type Answers = { readonly [Part in Exclude<keyof DaemonHereParts, 'origin' | 'wait' | 'log' | 'keychainWaits' | 'add' | 'precedence' | 'recover'>]?: Awaited<ReturnType<DaemonHereParts[Part]>> };

function parts(answers: Answers = {}) {
  return {
    bundled: vi.fn(() => Promise.resolve(answers.bundled ?? true)),
    address: vi.fn(() => Promise.resolve(answers.address ?? { address: ADDRESS })),
    devices: vi.fn(() => Promise.resolve(answers.devices ?? ok(HUB_DEVICES))),
    enrol: vi.fn<DaemonHereParts['enrol']>(() => Promise.resolve(answers.enrol ?? ok({ code: CODE }))),
    install: vi.fn<DaemonHereParts['install']>(() => Promise.resolve(answers.install ?? { ok: true })),
    origin: ORIGIN,
    wait: vi.fn(() => Promise.resolve()),
    log: vi.fn<(line: string) => void>(),
  };
}

beforeEach(() => {
  forgetDaemonHere();
  tauri.invoke.mockReset();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const hostsAnswer = (devices: readonly HubDevice[]) => ({ devices: { edges: devices.map((node) => ({ node })), pageInfo: { hasNextPage: false } } });
const named = (requests: readonly { readonly operation: string }[], operation: string) => requests.filter((request) => request.operation === operation);
const LINK_KEY = 'this-mac-key';

/** A hub behind the link of this desktop; `shell` answers each command of the shell but the link's status. */
function linkHub(devices: readonly HubDevice[], shell: (command: string) => unknown = (command) => command === 'daemon_bundled') {
  const faked = fakeHub({
    LinkDevices: { linkDevices: [
      { key: 'other-key', name: 'same-name', address: 'fd41:4e49:4d41::2' },
      { key: LINK_KEY, name: 'same-name', address: ADDRESS },
    ] },
    DeviceHosts: hostsAnswer(devices),
    EnrolDaemon: { enrolDaemon: { code: CODE } },
  });
  tauri.invoke.mockImplementation((command: string) => {
    if (command === 'link_status') return Promise.resolve({ joined: true, state: 'up', port: 41001, publicKey: LINK_KEY });
    return Promise.resolve(shell(command));
  });
  return { ...faked, hub: { ...faked.hub, address: { ...faked.hub.address, origin: ORIGIN } } };
}

const reportingHere = HUB_DEVICES.map((device) => (device.id === 'mac' ? { ...device, metricsSource: 'DAEMON' as const } : device));

describe('daemon startup through Anima Link', () => {
  it('on startup, enrols the device with this desktop’s Link key even without a hosted-hub mark', async () => {
    const { hub, requests } = linkHub(HUB_DEVICES);
    const show = vi.fn();
    expect(await installDaemonOnThisComputer(hub, show)).toEqual({ kind: 'installed' });
    expect(requests.filter(({ operation }) => operation === 'EnrolDaemon')).toEqual([{ operation: 'EnrolDaemon', variables: { deviceId: 'mac' } }]);
    expect(tauri.invoke).toHaveBeenCalledWith('daemon_install', { code: CODE, origin: ORIGIN });
    expect(show.mock.calls).toEqual([['installing'], [{ kind: 'installed' }]]);
  });
});

describe('daemon startup while an app of a different channel runs (R-764)', () => {
  const shellSaying = (precedence: string) => (command: string) => (command === 'daemon_precedence' ? precedence : command === 'daemon_bundled');

  it('leaves the daemon to the app of a channel that comes first: it makes no code and installs nothing', async () => {
    const { hub, requests } = linkHub(HUB_DEVICES, shellSaying('leave'));
    expect(await installDaemonOnThisComputer(hub, vi.fn())).toEqual({ kind: 'present' });
    expect(named(requests, 'EnrolDaemon')).toEqual([]);
    expect(tauri.invoke).not.toHaveBeenCalledWith('daemon_install', expect.anything());
  });

  it('takes the daemon from the link of a different channel, also when its device reports already', async () => {
    const { hub, requests } = linkHub(reportingHere, shellSaying('take'));
    expect(await installDaemonOnThisComputer(hub, vi.fn())).toEqual({ kind: 'installed' });
    expect(named(requests, 'EnrolDaemon')).toEqual([{ operation: 'EnrolDaemon', variables: { deviceId: 'mac' } }]);
    expect(tauri.invoke).toHaveBeenCalledWith('daemon_install', { code: CODE, origin: ORIGIN });
  });
});

const VPN_ADDRESS = '100.64.0.7';
const LAPTOP = { name: 'laptop', user: 'me', os: 'MACOS', vpnAddress: VPN_ADDRESS, sshListening: false };

/** A hub of the person at its own https address, reached over the VPN; the device of this computer appears when the app adds it. */
function ownHub(devices: readonly HubDevice[] = []) {
  let added = false;
  const faked = fakeHub({
    VpnLoginServer: { vpnLoginServer: 'https://hs.example.net' },
    get DeviceHosts() {
      return hostsAnswer(added ? [...devices, { id: 'laptop', host: VPN_ADDRESS, metricsSource: 'NONE' }] : devices);
    },
    Sites: { sites: [{ id: 'vpn', name: 'VPN', subnet: '100.64.0.0/10' }] },
    get CreateDevice() {
      added = true;
      return { createDevice: { id: 'laptop' } };
    },
    EnrolDaemon: { enrolDaemon: { code: CODE } },
  });
  tauri.invoke.mockImplementation((command: string) => {
    if (command === 'this_machine_read') return Promise.resolve(LAPTOP);
    return Promise.resolve(command === 'daemon_bundled');
  });
  return faked;
}


describe('daemon startup on a hub of the person at its own address (R-382)', () => {
  it('adds this computer at its VPN address, enrols the new device, and installs the daemon for the https address of the hub, with one read of the VPN client (DEF-005)', async () => {
    const { hub, requests } = ownHub();
    const show = vi.fn();
    expect(await installDaemonOnThisComputer(hub, show)).toEqual({ kind: 'installed' });
    expect(named(requests, 'CreateDevice')).toEqual([{
      operation: 'CreateDevice',
      variables: { input: { siteId: 'vpn', name: 'laptop', host: VPN_ADDRESS, kind: 'workstation', os: 'MACOS', tags: [] } },
    }]);
    expect(named(requests, 'EnrolDaemon')).toEqual([{ operation: 'EnrolDaemon', variables: { deviceId: 'laptop' } }]);
    expect(tauri.invoke).toHaveBeenCalledWith('daemon_install', { code: CODE, origin: 'https://hub.test' });
    expect(tauri.invoke.mock.calls.filter(([command]) => command === 'this_machine_read')).toHaveLength(1);
    expect(show.mock.calls).toEqual([['installing'], [{ kind: 'installed' }]]);
  });

  it('adds nothing and makes no code when the daemon of this computer reports already', async () => {
    const { hub, requests } = ownHub([{ id: 'laptop', host: VPN_ADDRESS, metricsSource: 'DAEMON' }]);
    expect(await installDaemonOnThisComputer(hub, vi.fn())).toEqual({ kind: 'present' });
    expect(named(requests, 'CreateDevice')).toEqual([]);
    expect(named(requests, 'EnrolDaemon')).toEqual([]);
  });

  it('on a hosted hub leaves the add to the Devices page (HMD-044), and never runs the VPN client (R-222)', async () => {
    vi.stubGlobal('localStorage', { getItem: (key: string) => (key === 'anima.hostedHub' ? 'https://hub.test' : null) });
    vi.useFakeTimers();
    const { hub, requests } = ownHub();
    const done = installDaemonOnThisComputer(hub, vi.fn());
    await vi.runAllTimersAsync();
    expect(await done).toEqual({ kind: 'not-ready' });
    expect(named(requests, 'CreateDevice')).toEqual([]);
    expect(tauri.invoke).not.toHaveBeenCalledWith('this_machine_read', expect.anything());
  });
});

describe('installDaemonHere when the hub of the person does not list this computer yet (R-382)', () => {
  it('adds this computer first, then enrols the device it added', async () => {
    const hub = { ...parts(), add: vi.fn(() => Promise.resolve('added' as const)) };
    hub.devices.mockResolvedValueOnce(ok([HUB_DEVICES[0] as HubDevice]));
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    expect(hub.add).toHaveBeenCalledTimes(1);
    expect(hub.enrol).toHaveBeenCalledExactlyOnceWith('mac');
    expect(hub.log.mock.calls.map(([line]) => line)).toEqual([
      'the daemon of this computer: this computer is a device of the hub now',
      'the daemon of this computer: try 1 of 5: installed',
    ]);
  });

  it('asks the hub to add it once for each start: after a refusal it makes no code, and the log says why', async () => {
    const hub = { ...parts({ devices: ok([HUB_DEVICES[0] as HubDevice]) }), add: vi.fn(() => Promise.resolve('failed' as const)) };
    expect(await installDaemonHere(hub)).toEqual({ kind: 'not-ready' });
    expect(hub.add).toHaveBeenCalledTimes(1);
    expect(hub.enrol).not.toHaveBeenCalled();
    expect(hub.log.mock.calls.at(-1)).toEqual(['the daemon of this computer: try 5 of 5: not ready (device-not-added)']);
  });

  it('adds nothing when this computer is a device of the hub', async () => {
    const hub = { ...parts(), add: vi.fn(() => Promise.resolve('added' as const)) };
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    expect(hub.add).not.toHaveBeenCalled();
  });
});

describe('installDaemonHere (HMD-053, R-240)', () => {
  it('enrols the device of this computer, found by its link address, and has the shell install with the code', async () => {
    const hub = parts();
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    expect(hub.enrol).toHaveBeenCalledExactlyOnceWith('mac');
    expect(hub.install).toHaveBeenCalledExactlyOnceWith(CODE, ORIGIN);
  });

  it('does nothing when the daemon of this computer reports already', async () => {
    const hub = parts({ devices: ok(reportingHere) });
    expect(await installDaemonHere(hub)).toEqual({ kind: 'present' });
    expect(hub.enrol).not.toHaveBeenCalled();
    expect(hub.install).not.toHaveBeenCalled();
  });

  it.each<[string, Answers]>([
    ['a build that carries no daemon', { bundled: false }],
    ['a shell that cannot read this computer', { address: 'shell-does-not-read-this-computer' }],
    ['a computer that is not on the link', { address: 'not-on-the-link' }],
    ['a link list that cannot be read', { address: 'link-list-not-read' }],
    ['a computer that the VPN client does not show', { address: 'not-on-the-vpn' }],
    ['a computer that is not a device of the hub yet', { devices: ok([HUB_DEVICES[0] as HubDevice]) }],
    ['a device list that cannot be read', { devices: denied }],
    ['two device records for the same address', { devices: ok([...HUB_DEVICES, { id: 'duplicate', host: ADDRESS, metricsSource: 'NONE' }]) }],
  ])('makes no code for %s', async (_name, answers) => {
    const hub = parts(answers);
    expect(await installDaemonHere(hub)).toEqual({ kind: 'not-ready' });
    expect(hub.enrol).not.toHaveBeenCalled();
    expect(hub.install).not.toHaveBeenCalled();
  });

  it('waits for the sign-in and for the device of this computer: it looks again, and installs when the device is there', async () => {
    const hub = parts();
    hub.devices.mockResolvedValueOnce(denied).mockResolvedValueOnce(ok([HUB_DEVICES[0] as HubDevice]));
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    expect(hub.wait).toHaveBeenCalledTimes(2);
    expect(hub.enrol).toHaveBeenCalledExactlyOnceWith('mac');
  });

  it('names the step that failed: the code of the hub, or the problem of the shell', async () => {
    const refused = parts({ enrol: denied });
    expect(await installDaemonHere(refused)).toEqual({ kind: 'failed', step: 'enrol' });
    expect(refused.install).not.toHaveBeenCalled();

    forgetDaemonHere();
    const untrusted = parts({ install: { ok: false, problem: 'untrusted', message: 'x' } });
    expect(await installDaemonHere(untrusted)).toEqual({ kind: 'failed', step: 'untrusted' });
    expect(untrusted.install).toHaveBeenCalledTimes(1);
  });

  it('tries once for each start of the app, and two pages that open together make one code', async () => {
    const hub = parts({ install: { ok: false, problem: 'enrol', message: 'x' } });
    const [first, second] = await Promise.all([installDaemonHere(hub), installDaemonHere(hub)]);
    expect(first).toEqual({ kind: 'failed', step: 'enrol' });
    expect(second).toEqual(first);
    expect(await installDaemonHere(hub)).toEqual({ kind: 'not-ready' });
    expect(hub.enrol).toHaveBeenCalledTimes(1);
  });

  it('a part that throws is a failure, not an exception of the page', async () => {
    const hub = parts();
    hub.devices.mockRejectedValueOnce(new Error('x'));
    expect(await installDaemonHere(hub)).toEqual({ kind: 'failed', step: 'failed' });
  });
});

describe('installDaemonHere while the link has no socket yet (HMD-054)', () => {
  it('waits for the socket of the link: while the shell says origin it tries again, five times in all, each with a new code', async () => {
    const late = parts();
    late.install.mockResolvedValueOnce({ ok: false, problem: 'origin', message: 'x' }).mockResolvedValueOnce({ ok: false, problem: 'origin', message: 'x' });
    expect(await installDaemonHere(late)).toEqual({ kind: 'installed' });
    expect(late.enrol).toHaveBeenCalledTimes(3);
    expect(late.wait.mock.calls).toEqual([[30_000], [30_000]]);

    forgetDaemonHere();
    const never = parts({ install: { ok: false, problem: 'origin', message: 'x' } });
    expect(await installDaemonHere(never)).toEqual({ kind: 'failed', step: 'origin' });
    expect(never.install).toHaveBeenCalledTimes(5);
  });
});

describe('installDaemonHere writes each turn to the log of the app, with fixed words only', () => {
  it('says where a start that ended with no daemon stopped, and never the code, a name or an address', async () => {
    const hub = parts({ install: { ok: false, problem: 'origin', message: 'x' } });
    hub.devices.mockResolvedValueOnce(denied);
    await installDaemonHere(hub);
    const lines = hub.log.mock.calls.map(([line]) => line);
    expect(lines[0]).toBe('the daemon of this computer: try 1 of 5: not ready (device-list-not-read); it looks again in 30 s');
    expect(lines[1]).toBe('the daemon of this computer: try 2 of 5: the link has no socket for the daemon yet; it looks again in 30 s');
    expect(lines.at(-1)).toBe('the daemon of this computer: try 5 of 5: the link has no socket for the daemon yet');
    const all = lines.join(' ');
    for (const secret of [CODE, ADDRESS, ORIGIN]) expect(all).not.toContain(secret);
  });

  it('says installed, and says when the build carries no daemon', async () => {
    const hub = parts();
    await installDaemonHere(hub);
    expect(hub.log.mock.calls).toEqual([['the daemon of this computer: try 1 of 5: installed']]);
    forgetDaemonHere();
    const bare = parts({ bundled: false });
    await installDaemonHere(bare);
    expect(bare.log.mock.calls).toEqual([['the daemon of this computer: this build carries no daemon']]);
  });
});

describe('installDaemonHere when the daemon waits for the person in the Keychain (MET-013)', () => {
  it('a daemon installed now, or reporting already, that waits in the Keychain needs you, and the log says so', async () => {
    const waiting = { ...parts(), keychainWaits: vi.fn(() => Promise.resolve(true)) };
    expect(await installDaemonHere(waiting)).toEqual({ kind: 'needs-you' });
    expect(waiting.log.mock.calls.at(-1)).toEqual(['the daemon of this computer waits for you to allow it in the Keychain']);

    forgetDaemonHere();
    const present = { ...parts({ devices: ok(reportingHere) }), keychainWaits: vi.fn(() => Promise.resolve(true)) };
    expect(await installDaemonHere(present)).toEqual({ kind: 'needs-you' });
  });

  it('a daemon that does not wait is installed, and a failure is not asked about', async () => {
    const free = { ...parts(), keychainWaits: vi.fn(() => Promise.resolve(false)) };
    expect(await installDaemonHere(free)).toEqual({ kind: 'installed' });

    forgetDaemonHere();
    const failed = { ...parts({ install: { ok: false, problem: 'copy', message: 'x' } }), keychainWaits: vi.fn(() => Promise.resolve(true)) };
    expect(await installDaemonHere(failed)).toEqual({ kind: 'failed', step: 'copy' });
    expect(failed.keychainWaits).not.toHaveBeenCalled();
  });
});

it('recovers an expired enrollment only for the same local device without creating a new one', async () => {
  const hub = parts({ devices: ok(reportingHere) });
  const recover = vi.fn(async () => ({ code: CODE }));
  expect(await installDaemonHere({ ...hub, recover })).toEqual({ kind: 'installed' });
  expect(recover).toHaveBeenCalledWith('mac');
  expect(hub.enrol).not.toHaveBeenCalled();
  expect(hub.install).toHaveBeenCalledWith(CODE, ORIGIN);
});

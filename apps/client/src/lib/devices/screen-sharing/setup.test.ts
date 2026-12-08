import { describe, expect, it, vi } from 'vitest';
import { SystemSettingsError } from '$lib/desktop/system-settings';
import type { DeviceDetail } from '$lib/devices/api';
import { fakeCalls, answer, DESK, MAC, NAS, settle, STUDIO, UPDATED } from './calls.fixture';
import { SetupFlow } from './flow';
import { NO_DAEMON_ANSWER } from './daemon';
import { isThisComputer, liveText, NO_ANSWER_TEXT, offersScreenSharing, setupLabel, type SetupState } from './setup';

function run() {
  const fake = fakeCalls();
  const states: SetupState[] = [];
  const ready = vi.fn<(device: DeviceDetail) => void>();
  const flow = new SetupFlow(
    fake.calls,
    (state) => {
      states.push(state);
    },
    ready,
  );
  return { ...fake, flow, ready, states, last: () => states.at(-1) };
}

describe('offersScreenSharing (R-079)', () => {
  it.each([
    ['MACOS', false, true],
    ['LINUX', false, true],
    ['WINDOWS', false, false],
    ['OTHER', false, false],
    ['MACOS', true, false],
    ['LINUX', true, false],
  ] as const)('R-079: %s with VNC on=%s offers it: %s', (os, enabled, offered) => {
    expect(offersScreenSharing({ os, vnc: { enabled } })).toBe(offered);
  });
});

describe('isThisComputer (R-060)', () => {
  it('R-060: the device whose host is this computer VPN address is this computer', () => {
    expect(isThisComputer(STUDIO, MAC)).toBe(true);
    expect(isThisComputer({ host: ' 100.64.0.5 ' }, MAC)).toBe(true);
  });
  it('R-060: another host, or no desktop app, is not this computer', () => {
    expect(isThisComputer(NAS, MAC)).toBe(false);
    expect(isThisComputer(STUDIO, null)).toBe(false);
  });
});

describe('SetupFlow (R-079)', () => {
  it('R-079: a device that answers is tested on port 5900 with no credential, then VNC goes on with no password', async () => {
    const t = run();
    t.calls.test.mockResolvedValue(answer(true));
    await t.flow.start(NAS);
    expect(t.calls.test).toHaveBeenCalledWith({ host: '100.64.0.9', protocol: 'VNC', vnc: { enabled: true, port: 5900 } });
    expect(t.calls.update).toHaveBeenCalledWith('d2', { vnc: { enabled: true, port: 5900, username: null } });
    expect(t.ready).toHaveBeenCalledWith(UPDATED);
    expect(t.calls.openSharing).not.toHaveBeenCalled();
  });

  it('R-079: another Mac keeps its stored VNC username through the setup', async () => {
    const t = run();
    t.calls.test.mockResolvedValue(answer(true));
    await t.flow.start({ ...NAS, os: 'MACOS', vnc: { enabled: false, username: 'root' } });
    expect(t.calls.update).toHaveBeenCalledWith('d2', { vnc: { enabled: true, port: 5900, username: 'root' } });
  });

  it('LVS-001: a Linux device loses its stored VNC username, since a Linux VNC server uses none', async () => {
    const t = run();
    t.calls.test.mockResolvedValue(answer(true));
    await t.flow.start({ ...NAS, vnc: { enabled: false, username: 'root' } });
    expect(t.calls.update).toHaveBeenCalledWith('d2', { vnc: { enabled: true, port: 5900, username: null } });
  });

  it('GH-53: this computer on Linux has VNC turned on with no username, so a server that expects none accepts the sign-in', async () => {
    const t = run();
    t.calls.thisMachine.mockResolvedValue({ ...MAC, os: 'LINUX' });
    t.calls.test.mockResolvedValue(answer(true));
    await t.flow.start({ ...STUDIO, os: 'LINUX' });
    expect(t.calls.update).toHaveBeenCalledWith('d1', { vnc: { enabled: true, port: 5900, username: null } });
  });

  it('R-079: this computer, answering, has VNC turned on with its OS user as the username', async () => {
    const t = run();
    t.calls.test.mockResolvedValue(answer(true));
    await t.flow.start(STUDIO);
    expect(t.calls.update).toHaveBeenCalledWith('d1', { vnc: { enabled: true, port: 5900, username: 'ada' } });
  });

  it('R-079: this Mac not answering opens Sharing once, asks to turn on Screen Sharing and tests on the interval', async () => {
    const t = run();
    await t.flow.start(STUDIO);
    expect(t.calls.openSharing).toHaveBeenCalledTimes(1);
    expect(t.last()).toEqual({ kind: 'waiting', problem: null });
    expect(t.calls.test).toHaveBeenCalledTimes(1);
    t.clock.tick();
    await settle();
    t.clock.tick();
    await settle();
    expect(t.calls.test).toHaveBeenCalledTimes(3);
    expect(t.calls.openSharing).toHaveBeenCalledTimes(1);
    expect(t.calls.update).not.toHaveBeenCalled();
  });

  it('R-079: when this Mac answers at a later test, the flow carries on and hands the device over', async () => {
    const t = run();
    await t.flow.start(STUDIO);
    t.calls.test.mockResolvedValue(answer(true));
    t.clock.tick();
    await settle();
    expect(t.calls.update).toHaveBeenCalledWith('d1', { vnc: { enabled: true, port: 5900, username: 'ada' } });
    expect(t.ready).toHaveBeenCalledWith(UPDATED);
    expect(t.clock.waiting()).toBe(0);
  });

});

describe('SetupFlow cancelling (R-079)', () => {
  it('R-079: Cancel stops the repeats', async () => {
    const t = run();
    await t.flow.start(STUDIO);
    t.flow.cancel();
    expect(t.clock.waiting()).toBe(0);
    t.clock.tick();
    await settle();
    expect(t.calls.test).toHaveBeenCalledTimes(1);
    expect(t.last()).toEqual({ kind: 'idle' });
  });

  it('R-079: an answer that arrives after Cancel does nothing', async () => {
    const t = run();
    await t.flow.start(STUDIO);
    let finish: (value: ReturnType<typeof answer>) => void = () => undefined;
    t.calls.test.mockReturnValueOnce(new Promise((resolve) => { finish = resolve; }));
    t.clock.tick();
    t.flow.cancel();
    finish(answer(true));
    await settle();
    expect(t.calls.update).not.toHaveBeenCalled();
  });

  it('R-079: a System Settings answer that comes after a retest does not turn the state back to waiting', async () => {
    const t = run();
    let opened: () => void = () => undefined;
    t.calls.openSharing.mockReturnValue(new Promise<void>((resolve) => { opened = resolve; }));
    const started = t.flow.start(STUDIO);
    await settle();
    t.calls.test.mockResolvedValue(answer(true));
    t.clock.tick();
    await settle();
    expect(t.ready).toHaveBeenCalledTimes(1);
    opened();
    await started;
    expect(t.last()).toEqual({ kind: 'idle' });
  });

  it('R-079: disposing the flow, as unmount does, stops the repeats', async () => {
    const t = run();
    await t.flow.start(STUDIO);
    t.flow.dispose();
    expect(t.clock.waiting()).toBe(0);
  });

  it('R-079: if System Settings does not open, its fixed message shows and the flow keeps testing and can retry', async () => {
    const t = run();
    t.calls.openSharing.mockRejectedValueOnce(new SystemSettingsError('failed'));
    await t.flow.start(STUDIO);
    expect(t.last()).toEqual({ kind: 'waiting', problem: 'System Settings did not open.' });
    expect(t.clock.waiting()).toBe(1);
    await t.flow.reopenSharing();
    expect(t.calls.openSharing).toHaveBeenCalledTimes(2);
    expect(t.last()).toEqual({ kind: 'waiting', problem: null });
  });

});

describe('SetupFlow failures (R-079)', () => {
  it('R-079: another device that does not answer gets the port 5900 text and no update', async () => {
    const t = run();
    await t.flow.start(NAS);
    expect(t.last()).toEqual({ kind: 'failed', message: NO_ANSWER_TEXT });
    expect(NO_ANSWER_TEXT).toMatch(/port 5900/);
    expect(NO_ANSWER_TEXT).toMatch(/Screen Sharing \(or the VNC server\) is off/);
    expect(NO_ANSWER_TEXT).toMatch(/VPN rule blocks the port/);
    expect(t.calls.update).not.toHaveBeenCalled();
    expect(t.calls.openSharing).not.toHaveBeenCalled();
  });

  it('R-079: this computer outside the desktop app on a Mac gets the plain text and Sharing does not open', async () => {
    const t = run();
    t.calls.sharingAvailable.mockReturnValue(false);
    await t.flow.start(STUDIO);
    expect(t.last()).toEqual({ kind: 'failed', message: NO_ANSWER_TEXT });
    expect(t.calls.openSharing).not.toHaveBeenCalled();
  });

  it('R-079: a device that looks like this computer but is read as unknown is another device', async () => {
    const t = run();
    t.calls.thisMachine.mockResolvedValue(null);
    await t.flow.start(STUDIO);
    expect(t.last()).toEqual({ kind: 'failed', message: NO_ANSWER_TEXT });
  });

  it('R-079: a refused test shows the hub message and opens no session', async () => {
    const t = run();
    t.calls.test.mockResolvedValue({ ok: false, error: { code: 'VALIDATION', message: 'That host is not allowed.', fields: [] } });
    await t.flow.start(NAS);
    expect(t.last()).toEqual({ kind: 'failed', message: 'That host is not allowed.' });
    expect(t.calls.update).not.toHaveBeenCalled();
    expect(t.ready).not.toHaveBeenCalled();
  });

  it('R-079: a failed update shows its message and opens no session', async () => {
    const t = run();
    t.calls.test.mockResolvedValue(answer(true));
    t.calls.update.mockResolvedValue({ ok: false, error: { code: 'INTERNAL', message: 'The hub could not save.' } });
    await t.flow.start(NAS);
    expect(t.last()).toEqual({ kind: 'failed', message: 'The hub could not save.' });
    expect(t.ready).not.toHaveBeenCalled();
  });

  it('R-079: a hub error during a repeat ends the waiting with its message', async () => {
    const t = run();
    await t.flow.start(STUDIO);
    t.calls.test.mockResolvedValue({ ok: false, error: { code: 'unreachable', message: 'The hub did not answer. Check the VPN client.' } });
    t.clock.tick();
    await settle();
    expect(t.last()).toEqual({ kind: 'failed', message: 'The hub did not answer. Check the VPN client.' });
    expect(t.clock.waiting()).toBe(0);
  });
});

describe('SetupFlow with the daemon of a Linux device (LVS-001)', () => {
  it('LVS-001: the action is "Turn on screen sharing" only where a daemon sets the password', () => {
    expect(setupLabel(DESK)).toBe('Turn on screen sharing');
    expect(setupLabel(NAS)).toBe('Set up screen sharing');
    expect(setupLabel(STUDIO)).toBe('Set up screen sharing');
  });

  it('LVS-001: the hub asks the daemon, the flow shows PENDING, and SET hands over the stored device with no port test or update', async () => {
    const t = run();
    t.calls.setUp.mockResolvedValue({ ok: true, value: { state: 'PENDING', message: 'Waiting for desk.' } });
    void t.flow.start(DESK);
    await settle();
    expect(t.calls.setUp).toHaveBeenCalledWith('d3');
    expect(t.last()).toEqual({ kind: 'asking', text: 'Waiting for desk.' });
    expect(liveText({ kind: 'asking', text: 'Waiting for desk.' })).toBe('Waiting for desk.');
    t.clock.tick();
    await settle();
    expect(t.calls.setupOf).toHaveBeenCalledWith('d3');
    expect(t.calls.device).toHaveBeenCalledWith('d3');
    expect(t.ready).toHaveBeenCalledWith(UPDATED);
    expect(t.last()).toEqual({ kind: 'idle' });
    expect(t.calls.test).not.toHaveBeenCalled();
    expect(t.calls.update).not.toHaveBeenCalled();
    expect(t.calls.openSharing).not.toHaveBeenCalled();
  });

});

describe('SetupFlow failures with the daemon of a Linux device (LVS-001, LVS-002)', () => {
  it('LVS-002: NO_SERVER shows the hub sentence and opens no session', async () => {
    const t = run();
    t.calls.setupOf.mockResolvedValue({ ok: true, value: { state: 'NO_SERVER', message: 'Install the krfb package on desk.' } });
    void t.flow.start(DESK);
    await settle();
    t.clock.tick();
    await settle();
    expect(t.last()).toEqual({ kind: 'failed', message: 'Install the krfb package on desk.' });
    expect(t.ready).not.toHaveBeenCalled();
  });

  it('LVS-001: FAILED with no sentence of the hub gets a fixed text', async () => {
    const t = run();
    t.calls.setUp.mockResolvedValue({ ok: true, value: { state: 'FAILED', message: null } });
    void t.flow.start(DESK);
    await settle();
    expect(t.last()).toEqual({ kind: 'failed', message: 'The computer could not turn on screen sharing.' });
    expect(t.calls.setupOf).not.toHaveBeenCalled();
  });

  it('LVS-001: a refused request shows the hub message', async () => {
    const t = run();
    t.calls.setUp.mockResolvedValue({ ok: false, error: { code: 'VALIDATION', message: 'The device has no daemon.', fields: [] } });
    void t.flow.start(DESK);
    await settle();
    expect(t.last()).toEqual({ kind: 'failed', message: 'The device has no daemon.' });
  });

  it('LVS-001: a daemon that never answers ends the wait after 2 minutes', async () => {
    const t = run();
    t.calls.setupOf.mockResolvedValue({ ok: true, value: { state: 'PENDING', message: null } });
    void t.flow.start(DESK);
    await settle();
    for (let turn = 0; turn < 40; turn += 1) {
      t.clock.tick();
      await settle();
    }
    expect(t.last()).toEqual({ kind: 'failed', message: NO_DAEMON_ANSWER });
    expect(t.clock.waiting()).toBe(0);
  });

  it('LVS-001: Cancel while the daemon works drops its later answer', async () => {
    const t = run();
    void t.flow.start(DESK);
    await settle();
    t.flow.cancel();
    t.clock.tick();
    await settle();
    expect(t.last()).toEqual({ kind: 'idle' });
    expect(t.calls.setupOf).not.toHaveBeenCalled();
    expect(t.ready).not.toHaveBeenCalled();
  });
});

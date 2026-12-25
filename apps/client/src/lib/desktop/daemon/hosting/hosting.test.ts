import { beforeEach, describe, expect, it, vi } from 'vitest';
import { forgetDaemonHere, installDaemonHere } from '../here';
import { CODE, ok, parts, reportingHere } from './here.fixture';

beforeEach(forgetDaemonHere);

describe('a computer that is new to the hub is a hosting node', () => {
  it('turns Manage applications on after the install, and the install does not wait for the password or for Docker', async () => {
    let answer: (on: boolean) => void = () => undefined;
    const hub = { ...parts(), host: vi.fn(() => new Promise<boolean>((resolve) => (answer = resolve))) };
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    expect(hub.host).toHaveBeenCalledTimes(1);
    answer(true);
    await vi.waitFor(() => { expect(hub.log.mock.calls.at(-1)).toEqual(['the daemon of this computer: Manage applications is on']); });
  });

  it('a refused password keeps the daemon installed, and the log says that hosting is off', async () => {
    const hub = { ...parts(), host: vi.fn(() => Promise.reject(new Error('x'))) };
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    await vi.waitFor(() => { expect(hub.log.mock.calls.at(-1)).toEqual(['the daemon of this computer: Manage applications is still off']); });
  });

  it('asks nothing again on a computer that reported before, so a person who turned it off keeps it off', async () => {
    const host = vi.fn(() => Promise.resolve(true));
    await installDaemonHere({ ...parts({ devices: ok(reportingHere) }), host });
    forgetDaemonHere();
    await installDaemonHere({ ...parts({ devices: ok(reportingHere) }), host, recover: () => Promise.resolve({ code: CODE }) });
    forgetDaemonHere();
    await installDaemonHere({ ...parts({ devices: ok(reportingHere) }), host, precedence: () => Promise.resolve('take' as const) });
    forgetDaemonHere();
    await installDaemonHere({ ...parts({ install: { ok: false, problem: 'copy', message: 'x' } }), host });
    expect(host).not.toHaveBeenCalled();
  });
});

import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { ApplicationsTurn } from '$lib/desktop/applications/applications';
import { forgetDaemonHere, installDaemonHere } from '../here';
import { CODE, ok, parts, reportingHere } from './here.fixture';

beforeEach(forgetDaemonHere);

describe('a computer that is new to the hub is a hosting node', () => {
  it('turns Manage applications on after the install, and the install does not wait for the password or for Docker', async () => {
    let answer: (turned: ApplicationsTurn) => void = () => undefined;
    const hub = { ...parts(), host: vi.fn(() => new Promise<ApplicationsTurn>((resolve) => (answer = resolve))) };
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    expect(hub.host).toHaveBeenCalledTimes(1);
    answer({ ok: true, on: true });
    await vi.waitFor(() => { expect(hub.log.mock.calls.at(-1)).toEqual(['the daemon of this computer: Manage applications is on']); });
  });

  it.each<[string, () => Promise<ApplicationsTurn>, string]>([
    ['a closed password window', () => Promise.resolve({ ok: false, message: 'x', declined: true }), 'off: the password window was closed'],
    ['a failed setup', () => Promise.resolve({ ok: false, message: '/Users/ada' }), 'off: the setup failed'],
    ['a setup that throws', () => Promise.reject(new Error('x')), 'off: the setup failed'],
  ])('%s keeps the daemon installed, and the log has fixed words only', async (_name, answer, words) => {
    const hub = { ...parts(), host: vi.fn(answer) };
    expect(await installDaemonHere(hub)).toEqual({ kind: 'installed' });
    await vi.waitFor(() => { expect(hub.log.mock.calls.at(-1)).toEqual([`the daemon of this computer: Manage applications is ${words}`]); });
  });

  it('asks nothing again on a computer that reported before, so a person who turned it off keeps it off', async () => {
    const host = vi.fn(() => Promise.resolve<ApplicationsTurn>({ ok: true, on: true }));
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

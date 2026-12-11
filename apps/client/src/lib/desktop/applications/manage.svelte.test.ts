import { beforeEach, describe, expect, it, vi } from 'vitest';
import { ManageApplications, type ApplicationsCalls } from './manage.svelte';

const tauri = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: vi.fn(() => true) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: tauri.invoke, isTauri: tauri.isTauri }));

const HERE = '100.64.0.9';
/** This computer: its system and the address that it owns. */
interface Here {
  readonly os: string;
  readonly address: string;
}

const LINUX: Here = { os: 'LINUX', address: HERE };

function made(here: Here | null, calls: Partial<ApplicationsCalls> = {}, host = HERE): ManageApplications {
  const shell = { ownsHost: (asked: string) => Promise.resolve(here?.address === asked) };
  return new ManageApplications(shell, { host, os: here?.os ?? 'LINUX' }, {
    read: calls.read ?? (() => Promise.resolve('off')),
    turn: calls.turn ?? ((on) => Promise.resolve({ ok: true, on })),
  });
}

beforeEach(() => {
  tauri.invoke.mockReset();
  tauri.isTauri.mockReturnValue(true);
});

describe('Manage applications of this computer (task H32)', () => {
  it('shows the switch only for this computer on Linux or a Mac', async () => {
    for (const here of [made(LINUX), made({ ...LINUX, os: 'MACOS' })]) {
      await here.check();
      expect(here.state).toBe('off');
    }
    for (const other of [made({ ...LINUX, os: 'WINDOWS' }), made(LINUX, {}, '100.64.0.10'), made(null)]) {
      await other.check();
      expect(other.state).toBeNull();
    }
  });

  it('takes the state that the daemon answers, and keeps a refusal as its message', async () => {
    const turn = vi.fn<ApplicationsCalls['turn']>()
      .mockResolvedValueOnce({ ok: false, message: 'Leave the group docker.' })
      .mockResolvedValueOnce({ ok: true, on: true });
    const here = made(LINUX, { turn });
    await here.check();
    expect(await here.turn(true)).toBe(false);
    expect(here.state).toBe('off');
    expect(here.message).toBe('Leave the group docker.');
    expect(await here.turn(true)).toBe(true);
    expect(here.state).toBe('on');
    expect(here.message).toBeNull();
  });

  it('asks nothing while the daemon is missing or older than the app', async () => {
    const turn = vi.fn<ApplicationsCalls['turn']>();
    const here = made(LINUX, { read: () => Promise.resolve('old-daemon'), turn });
    await here.check();
    expect(await here.turn(true)).toBe(false);
    expect(turn).not.toHaveBeenCalled();
  });

  it('changes nothing with an answer that arrives after the section closed', async () => {
    let answer: (turned: { ok: true; on: boolean }) => void = () => undefined;
    const here = made(LINUX, { turn: () => new Promise((resolve) => { answer = resolve; }) });
    await here.check();
    const turning = here.turn(true);
    here.dispose();
    answer({ ok: true, on: true });
    expect(await turning).toBe(false);
    expect(here.state).toBe('off');
  });

  it('reads one fixed word from the shell and gives its own sentence', async () => {
    const { readManageApplications, turnManageApplications } = await import('./applications');
    tauri.invoke.mockResolvedValueOnce('/home/ada/.local/bin');
    expect(await readManageApplications()).toBeNull();
    tauri.invoke.mockResolvedValueOnce('already-on');
    expect(await turnManageApplications(true, 'LINUX')).toEqual({ ok: true, on: true });
    tauri.invoke.mockResolvedValueOnce('docker-right');
    const refused = await turnManageApplications(true, 'LINUX');
    expect(refused.ok).toBe(false);
    expect(!refused.ok && refused.message).toContain('group docker');
    tauri.invoke.mockResolvedValueOnce('something new');
    const unknown = await turnManageApplications(false, 'LINUX');
    expect(!unknown.ok && unknown.message).toContain('`anima-daemon applications on` or `off`');
    expect(tauri.invoke).toHaveBeenLastCalledWith('daemon_applications_turn', { on: false });
  });
});

describe('Manage applications of a Mac (task H32, R-NEW-odhost66)', () => {
  it('gives a Mac the steps of Docker Desktop (R-NEW-odhost66)', async () => {
    const { refusal } = await import('./applications');
    expect(refusal('no-engine', 'MACOS')).toContain('Docker Desktop');
    expect(refusal('no-engine', 'LINUX')).toContain('Docker Engine');
    expect(refusal('declined', 'MACOS')).toBe(refusal('declined', 'LINUX'));
    expect(refusal('something new', 'MACOS')).toContain('`anima-daemon applications on` or `off`');
  });

  it('asks the shell with the system of the device', async () => {
    const turn = vi.fn<ApplicationsCalls['turn']>().mockResolvedValue({ ok: true, on: true });
    const here = made({ ...LINUX, os: 'MACOS' }, { turn });
    await here.check();
    await here.turn(true);
    expect(turn).toHaveBeenCalledWith(true, 'MACOS');
  });
});

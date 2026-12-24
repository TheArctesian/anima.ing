import { beforeEach, describe, expect, it, vi } from 'vitest';
import { desktopUpdater, readShellFacts, shellFactsOf, UpdaterError } from './updater';

const plugins = vi.hoisted(() => ({
  check: vi.fn(),
  relaunch: vi.fn(),
  getVersion: vi.fn(),
  invoke: vi.fn(),
}));
vi.mock('@tauri-apps/api/core', () => ({ invoke: plugins.invoke, isTauri: () => true }));
vi.mock('@tauri-apps/plugin-updater', () => ({ check: plugins.check }));
vi.mock('@tauri-apps/plugin-process', () => ({ relaunch: plugins.relaunch }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: plugins.getVersion }));

const SECRET = 'https://user:pw@example.test/latest.json';

/** The plugin's handle: `rid` names it in the shell; the client never installs through it (UPD-003). */
function update() {
  return { version: '1.2.0', rid: 7, downloadAndInstall: vi.fn(), install: vi.fn(), close: vi.fn(() => Promise.resolve()) };
}

beforeEach(() => {
  Object.values(plugins).forEach((mock) => mock.mockReset());
});

describe('desktopUpdater', () => {
  it('UPD-001: check calls the plugin with no options, so allowDowngrades stays in the shell configuration', async () => {
    plugins.check.mockResolvedValue(null);
    await expect(desktopUpdater.check()).resolves.toBeNull();
    expect(plugins.check).toHaveBeenCalledWith();
  });

  it('UPD-003: an offered update is downloaded by the shell, which holds it for the exit; nothing installs now', async () => {
    const found = update();
    plugins.check.mockResolvedValue(found);
    plugins.invoke.mockResolvedValue(null);
    const offered = await desktopUpdater.check();
    expect(offered?.version).toBe('1.2.0');
    await offered?.download();
    expect(plugins.invoke).toHaveBeenCalledExactlyOnceWith('update_download', { rid: 7 });
    expect(found.downloadAndInstall).not.toHaveBeenCalled();
    expect(found.install).not.toHaveBeenCalled();
    expect(found.close).toHaveBeenCalledOnce();
  });

  it('UPD-002: a download that fails rejects with a fixed-text error and closes the update', async () => {
    const found = update();
    plugins.check.mockResolvedValue(found);
    plugins.invoke.mockRejectedValue({ code: 'failed', message: `could not fetch ${SECRET}` });
    const failure = await (await desktopUpdater.check())?.download().catch((reason: unknown) => reason);
    expect(failure).toBeInstanceOf(UpdaterError);
    expect(failure).toMatchObject({ step: 'download', reason: 'other', message: 'The update could not be downloaded.' });
    expect(JSON.stringify(failure)).not.toContain('pw');
    expect((failure as Error).cause).toBeUndefined();
    expect(found.close).toHaveBeenCalledOnce();
  });

  it('LOG-007: a failed check rejects with fixed text and no cause', async () => {
    plugins.check.mockRejectedValue(new Error(SECRET));
    const failure = await desktopUpdater.check().catch((reason: unknown) => reason);
    expect(failure).toMatchObject({ step: 'check', message: 'The update feed could not be checked.' });
    expect(JSON.stringify(failure)).not.toContain('pw');
    expect((failure as Error).cause).toBeUndefined();
  });
});

describe('desktopUpdater failure reasons', () => {
  it.each([
    [{ code: 'signature', message: 'the update signature did not verify' }, 'signature'],
    [{ code: 'gone', message: 'the update is no longer offered' }, 'other'],
    [{ code: 'caller', message: 'only the main window may download the update' }, 'other'],
    [{ code: 'failed', message: 'the update could not be downloaded' }, 'other'],
  ])('UPD-002: the shell refusing the download with %j carries the %s reason and keeps no cause', async (refusal, reason) => {
    plugins.check.mockResolvedValue(update());
    plugins.invoke.mockRejectedValue(refusal);
    const failure = await (await desktopUpdater.check())?.download().catch((error: unknown) => error);
    expect(failure).toMatchObject({ step: 'download', reason });
    expect((failure as Error).cause).toBeUndefined();
  });

  it.each([
    ['Could not fetch a valid release JSON from the remote', 'no-feed'],
    ['the platform `darwin-aarch64` was not found in the response `platforms` object', 'no-feed'],
    ['None of the fallback platforms `["darwin-aarch64-app", "darwin-aarch64"]` were found in the response `platforms` object', 'no-feed'],
    ['error sending request for url (https://releases.example.test/linux-x86_64/latest.json)', 'other'],
    [undefined, 'other'],
  ])('BLD-068: a failed check on %j carries the %s reason and keeps no cause', async (refusal, reason) => {
    plugins.check.mockRejectedValue(refusal);
    const failure = await desktopUpdater.check().catch((error: unknown) => error);
    expect(failure).toMatchObject({ step: 'check', reason });
    expect((failure as Error).cause).toBeUndefined();
  });

  it('UPD-003: restart calls relaunch; a failure is a typed error', async () => {
    plugins.relaunch.mockResolvedValue(undefined);
    await desktopUpdater.restart();
    expect(plugins.relaunch).toHaveBeenCalledOnce();
    plugins.relaunch.mockRejectedValue(new Error('x'));
    await expect(desktopUpdater.restart()).rejects.toMatchObject({ step: 'restart' });
  });

  it('UPD-006: currentVersion is the app version', async () => {
    plugins.getVersion.mockResolvedValue('1.0.0');
    await expect(desktopUpdater.currentVersion()).resolves.toBe('1.0.0');
  });
});

describe('the restart facts of the shell (UPD-003, UPD-013)', () => {
  it('UPD-013, R-896: the facts the shell gives are read as they are, with the hub on this computer', async () => {
    plugins.invoke.mockResolvedValue({
      hidden: true,
      stops: ['build-step', 'vpn-exit', 'shared-exit', 'daemon-install', 'remote-desktop'],
      hubHere: { state: 'runs', liveSessions: 2, builds: 0 },
    });
    await expect(readShellFacts()).resolves.toEqual({
      hidden: true,
      stops: ['build-step', 'vpn-exit', 'shared-exit', 'daemon-install', 'remote-desktop'],
      hubHere: { liveSessions: 2, builds: 0 },
    });
    expect(plugins.invoke).toHaveBeenCalledExactlyOnceWith('update_restart_facts');
  });

  it('UPD-003, R-896: no hub here is null, and a hub here that the shell could not read is unknown', () => {
    expect(shellFactsOf({ hidden: false, stops: [], hubHere: { state: 'absent' } })?.hubHere).toBeNull();
    for (const hubHere of [
      { state: 'unknown' },
      undefined,
      { state: 'runs' },
      { state: 'runs', liveSessions: -1, builds: 0 },
      { state: 'runs', liveSessions: 1.5, builds: 0 },
      { state: 'runs', liveSessions: '2', builds: 0 },
      { state: 'later' },
      'absent',
    ]) {
      expect(shellFactsOf({ hidden: false, stops: [], hubHere })?.hubHere, JSON.stringify(hubHere)).toBe('unknown');
    }
  });

  it('UPD-003: a shell that refuses gives no facts, so the app is not idle', async () => {
    plugins.invoke.mockRejectedValue({ code: 'caller', message: 'only the main window may download the update' });
    await expect(readShellFacts()).resolves.toBeNull();
  });

  it.each([null, 'yes', [], { hidden: 'no', stops: [] }, { hidden: true }, { hidden: true, stops: ['reboot'] }, { hidden: true, stops: [1] }])(
    'UPD-003: %j is not an answer, and a stop that the client does not know is not idle',
    (value) => {
      expect(shellFactsOf(value)).toBeNull();
    },
  );
});

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { desktopUpdater, UpdaterError } from './updater';

const plugins = vi.hoisted(() => ({
  check: vi.fn(),
  relaunch: vi.fn(),
  getVersion: vi.fn(),
}));
vi.mock('@tauri-apps/plugin-updater', () => ({ check: plugins.check }));
vi.mock('@tauri-apps/plugin-process', () => ({ relaunch: plugins.relaunch }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: plugins.getVersion }));

const SECRET = 'https://user:pw@example.test/latest.json';

function update(download: () => Promise<void> = () => Promise.resolve()) {
  return { version: '1.2.0', downloadAndInstall: vi.fn(download), close: vi.fn(() => Promise.resolve()) };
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

  it('UPD-003: an offered update carries its version and installs through downloadAndInstall, then closes', async () => {
    const found = update();
    plugins.check.mockResolvedValue(found);
    const offered = await desktopUpdater.check();
    expect(offered?.version).toBe('1.2.0');
    await offered?.install();
    expect(found.downloadAndInstall).toHaveBeenCalledOnce();
    expect(found.close).toHaveBeenCalledOnce();
  });

  it('UPD-002: a failed install (bad signature) rejects with a fixed-text error and closes the update', async () => {
    const found = update(() => Promise.reject(new Error(`signature failed for ${SECRET}`)));
    plugins.check.mockResolvedValue(found);
    const failure = await (await desktopUpdater.check())?.install().catch((reason: unknown) => reason);
    expect(failure).toBeInstanceOf(UpdaterError);
    expect(failure).toMatchObject({ step: 'install', message: 'The update could not be installed.' });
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
    'The signature verification failed',
    new Error('The update was signed for version 1.0.0 but the update endpoint announced version 2.0.0.'),
    'The signature was created with a different key than the one provided',
  ])('UPD-002: a failed install through the shell on %s carries the signature reason and still keeps no cause', async (refusal) => {
    plugins.check.mockResolvedValue(update(() => Promise.reject(refusal)));
    const failure = await (await desktopUpdater.check())?.install().catch((reason: unknown) => reason);
    expect(failure).toMatchObject({ step: 'install', reason: 'signature' });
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

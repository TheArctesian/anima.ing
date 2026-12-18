import { beforeEach, expect, it, vi } from 'vitest';
import { localAccess } from './access';

const shell = vi.hoisted(() => ({ invoke: vi.fn(), getIdentifier: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: shell.invoke, isTauri: () => true }));
vi.mock('@tauri-apps/api/app', () => ({ getIdentifier: shell.getIdentifier }));

beforeEach(() => {
  shell.invoke.mockReset().mockRejectedValueOnce({ code: 'folder', message: 'internal detail' });
  shell.getIdentifier.mockReset();
});

it('explains how to join in Nightly when its own device link is absent', async () => {
  shell.invoke.mockResolvedValueOnce({ joined: false, state: 'stopped' });
  shell.getIdentifier.mockResolvedValue('ing.anima.desktop.nightly');
  await expect(localAccess()).rejects.toThrow(/Anima.ing Nightly.*Join with an invite/);
  expect(shell.invoke.mock.calls).toEqual([['link_access', {}], ['link_status', undefined]]);
});

it('does not ask a joined device to enroll again on a folder failure', async () => {
  shell.invoke.mockResolvedValueOnce({ joined: true, state: 'down' });
  await expect(localAccess([])).rejects.toThrow('could not access the device link folder');
  expect(shell.getIdentifier).not.toHaveBeenCalled();
});

it('uses the safe link error if the status check itself fails', async () => {
  shell.invoke.mockRejectedValueOnce({ code: 'busy', message: 'internal detail' });
  await expect(localAccess()).rejects.toThrow('Another link change is running');
});

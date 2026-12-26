import { beforeEach, expect, it, vi } from 'vitest';
import { openSessionPort, sessionKey } from './session';

const shell = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: vi.fn(() => true) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: shell.invoke, isTauri: shell.isTauri }));

beforeEach(() => {
  shell.invoke.mockReset();
  shell.isTauri.mockReturnValue(true);
});

it('K4 15.1: the link gives a key, then a port for the address of that key', async () => {
  shell.invoke.mockResolvedValueOnce('nodekey:1a').mockResolvedValueOnce(41_000);
  expect(await sessionKey()).toBe('nodekey:1a');
  expect(await openSessionPort('nodekey:1a', 'address', 4000)).toBe(41_000);
  expect(shell.invoke.mock.calls).toEqual([['link_session_key'], ['link_session_open', { offered: { viewerKey: 'nodekey:1a', address: 'address', withinMs: 4000 } }]]);
});

it('DRS-011: a browser, an older app and a link with no direct path give no way, and no error', async () => {
  shell.isTauri.mockReturnValue(false);
  expect(await sessionKey()).toBeUndefined();
  expect(shell.invoke).not.toHaveBeenCalled();
  shell.isTauri.mockReturnValue(true);
  shell.invoke.mockRejectedValue(new Error('Command link_session_key not found'));
  expect(await sessionKey()).toBeUndefined();
  expect(await openSessionPort('k', 'a', 1)).toBeUndefined();
  for (const answer of [null, 0, 70_000, '80']) {
    shell.invoke.mockResolvedValue(answer);
    expect(await openSessionPort('k', 'a', 1)).toBeUndefined();
  }
});

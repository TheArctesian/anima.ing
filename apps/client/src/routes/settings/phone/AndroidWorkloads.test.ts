// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import AndroidWorkloads from './AndroidWorkloads.svelte';

const shell = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: shell.invoke }));

it('M6-3: only starts one workload and reports a rejected start', async () => {
  const origin = 'https://hub.example';
  const stopped = { state: 'stopped', name: '', completed: 0 };
  shell.invoke.mockReset()
    .mockResolvedValueOnce(stopped)
    .mockResolvedValueOnce({ state: 'starting', name: 'store', completed: 0 })
    .mockResolvedValueOnce(stopped)
    .mockRejectedValueOnce(new Error('offline'));
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(AndroidWorkloads, { target, props: { origin } });
  const button = (label: string) => {
    const match = [...target.querySelectorAll('button')].find((item) => item.textContent?.trim() === label);
    if (!match) throw new Error('Missing ' + label);
    return match;
  };
  try {
    flushSync();
    await vi.waitFor(() => expect(target.textContent).toContain('Stopped'));
    button('Start SQLite store').click();
    await vi.waitFor(() => expect(target.textContent).toContain('starting'));
    expect(shell.invoke).toHaveBeenLastCalledWith('android_workload', { origin, action: 'store' });
    expect(button('Start SHA-256 checksums').disabled).toBe(true);
    button('Stop').click();
    await vi.waitFor(() => expect(target.textContent).toContain('Stopped'));
    expect(shell.invoke).toHaveBeenLastCalledWith('android_workload', { origin, action: 'stop' });
    button('Start SHA-256 checksums').click();
    await vi.waitFor(() => expect(target.textContent).toContain('Could not start'));
  } finally {
    await unmount(app);
    target.remove();
  }
});

it.each([true, false])('M6-4: Linux start follows native availability (%s)', async (linuxAvailable) => {
  const origin = 'https://hub.example';
  shell.invoke.mockReset()
    .mockResolvedValueOnce({ state: 'stopped', name: '', completed: 0, linuxAvailable })
    .mockResolvedValueOnce({ state: 'running', name: 'linux', completed: 1, linuxAvailable });
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(AndroidWorkloads, { target, props: { origin } });
  try {
    flushSync();
    await vi.waitFor(() => expect(target.textContent).toContain('Stopped'));
    const linux = [...target.querySelectorAll('button')].find((item) => item.textContent?.includes('Alpine Linux'));
    expect(!!linux).toBe(linuxAvailable);
    if (linux) {
      linux.click();
      await vi.waitFor(() => expect(target.textContent).toContain('running · 1 completed'));
      expect(shell.invoke).toHaveBeenLastCalledWith('android_workload', { origin, action: 'linux' });
    }
  } finally {
    await unmount(app);
    target.remove();
  }
});

it.each(['remote', 'valkey'])('toggles Alpine without stopping services in %s mode', async (name) => {
  const origin = 'https://hub.example';
  const state = { state: 'running', name, running: ['valkey', 'caddy'], completed: 0, linuxAvailable: true, linuxEnabled: false, remoteAvailable: true };
  shell.invoke.mockReset().mockResolvedValueOnce(state).mockResolvedValueOnce({ ...state, linuxEnabled: true }).mockResolvedValueOnce(state);
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(AndroidWorkloads, { target, props: { origin } });
  const button = (label: string) => [...target.querySelectorAll('button')].find((item) => item.textContent?.trim() === label);
  try {
    await vi.waitFor(() => expect(button('Start Alpine Linux jobs')?.disabled).toBe(false));
    button('Start Alpine Linux jobs')?.click();
    await vi.waitFor(() => expect(target.textContent).toContain('valkey, caddy · Alpine jobs'));
    expect(button('Start SQLite store')?.disabled).toBe(true);
    button('Stop Alpine jobs')?.click();
    await vi.waitFor(() => expect(target.textContent).toContain('valkey, caddy · running'));
    expect(shell.invoke.mock.calls.map((call) => call[1].action)).toEqual(['status', 'linux', 'stop-linux']);
  } finally {
    await unmount(app);
    target.remove();
  }
});

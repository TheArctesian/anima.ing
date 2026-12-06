import { expect, it, vi } from 'vitest';
import { desktopRunnerShell } from '$lib/desktop/agent-threads/runner';
import { LiveThreads } from '../live.svelte';

const tauri = vi.hoisted(() => ({
  listeners: new Map<string, (event: { payload: unknown }) => void>(),
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true, invoke: tauri.invoke }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: (event: string, callback: (event: { payload: unknown }) => void) => {
    tauri.listeners.set(event, callback);
    return Promise.resolve(() => tauri.listeners.delete(event));
  },
}));

function link(payload: unknown): void {
  tauri.listeners.get('agent-runner:link')?.({ payload });
}

it('shows a newer startup reason for the same broken link and clears it when the runner returns', async () => {
  tauri.invoke.mockImplementation((command: string, args?: { action: { call: string } }) => {
    if (command === 'agent_runner_watch') return Promise.resolve(null);
    if (args?.action.call === 'list') return Promise.resolve({ outcome: 'threads', threads: [] });
    return Promise.resolve({ outcome: 'listings', listings: [] });
  });
  if (desktopRunnerShell === null) throw new Error('the synthetic desktop did not start');
  const live = new LiveThreads(desktopRunnerShell, () => ({ front: false, chosen: null }));
  live.daemonWords = () => Promise.resolve('Anima updated the daemon.');
  const stop = await live.begin();
  try {
    link('keychain_wait');
    expect(live.linked).toBe(false);
    expect(live.daemon).toContain('macOS Keychain');
    expect(live.daemon).toContain('Always Allow');
    link('holder_locked');
    expect(live.linked).toBe(false);
    expect(live.daemon).toContain('owns holder.lock');
    expect(live.daemon).toContain('Finish or save its active sessions');
    link({ private: 'unexpected text' });
    expect(live.daemon).toBe('Anima updated the daemon.');
    link('holder_locked');
    link(true);
    expect(live.linked).toBe(true);
    expect(live.daemon).toBe('Anima updated the daemon.');
  } finally {
    stop();
  }
});

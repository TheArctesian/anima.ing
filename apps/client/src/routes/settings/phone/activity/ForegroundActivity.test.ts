// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import ForegroundActivity from './ForegroundActivity.svelte';

const origin = 'http://127.0.0.1:41000';
const calls = vi.hoisted(() => ({ status: vi.fn(), jobs: vi.fn(), link: vi.fn() }));
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ address: { origin } }) }));
vi.mock('$lib/desktop/link/shell', () => ({ readLink: calls.link }));
vi.mock('$lib/desktop/runner/workload', () => ({ iosJobs: calls.status }));
vi.mock('$lib/hosting/remote/api', () => ({ remoteApps: () => ({ jobs: calls.jobs }) }));

it('M6-7 scopes activity to the paired hub and stops refreshing after consent expires', async () => {
  vi.useFakeTimers();
  calls.status.mockResolvedValueOnce(true).mockResolvedValueOnce(true).mockResolvedValue(false);
  const linked = { joined: true, state: 'up', publicKey: 'nodekey:test', port: 41000 };
  calls.link.mockResolvedValueOnce({ ok: true, value: { ...linked, port: 41001 } }).mockResolvedValue({ ok: true, value: linked });
  calls.jobs.mockResolvedValue([{ state: 'running' }, { state: 'completed', steps: ['sort'], output: 'private' }]);
  const target = document.createElement('div');
  const onstop = vi.fn();
  const app = mount(ForegroundActivity, { target, props: { origin, onstop } });
  try {
    flushSync();
    await vi.advanceTimersByTimeAsync(0);
    expect(calls.jobs).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(3000);
    expect(calls.jobs).toHaveBeenCalledWith('nodekey:test', 'jobs');
    expect(target.textContent).toContain('1 running · Last job completed · sort');
    expect(target.textContent).not.toContain('private');
    await vi.advanceTimersByTimeAsync(9000);
    expect(onstop).toHaveBeenCalledTimes(1);
    expect(calls.status).toHaveBeenCalledTimes(3);
  } finally {
    await unmount(app);
    vi.useRealTimers();
  }
});

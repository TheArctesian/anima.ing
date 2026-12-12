// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import RemoteApplications from './RemoteApplications.svelte';

it.each([true, false])('targets only the selected paired key (catalogue %s)', async (catalogue) => {
  const devices = ['first', 'second'].map((key) => ({
    key, name: 'Galaxy', fingerprint: key, address: 'fd00::1', path: 'DIRECT' as const, relay: null, expiresAt: null, streams: 0,
  }));
  const state = { active: '', installed: catalogue ? [] : ['caddy'], bundled: ['caddy'], paused: false };
  const api = {
    devices: async () => ({ ok: true as const, value: devices }),
    command: vi.fn().mockResolvedValueOnce(state).mockResolvedValueOnce({ ...state, active: 'caddy', installed: ['caddy'] }).mockResolvedValueOnce(undefined),
  };
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(RemoteApplications, { target, props: { api, catalogue } });
  const click = (label: string) => {
    const button = [...target.querySelectorAll('button')].find((el) => el.textContent?.trim() === label);
    expect(button).toBeDefined();
    button?.click();
    flushSync();
  };
  try {
    target.querySelector('summary')?.click();
    await vi.waitFor(() => expect(target.querySelector('select')).toBeTruthy());
    const select = target.querySelector('select');
    if (!select) throw new Error('Missing device list');
    select.value = 'second';
    select.dispatchEvent(new Event('change'));
    flushSync();
    click('Refresh status');
    await vi.waitFor(() => expect(target.textContent).toContain('Caddy'));
    if (catalogue) {
      click('Review install');
      expect(target.textContent).toContain('Galaxy (second)');
      click('Cancel');
      expect(api.command).toHaveBeenCalledTimes(1);
      click('Review install');
      click('Install and start');
    } else click('Start');
    expect(api.command).toHaveBeenLastCalledWith('second', catalogue ? 'deploy-caddy' : 'start-caddy');
    await vi.waitFor(() => expect(target.textContent).toContain('Stop'));
    click('Stop');
    await vi.waitFor(() => expect(target.textContent).toContain('No confirmed result'));
    expect(api.command).toHaveBeenLastCalledWith('second', 'stop-caddy');
  } finally {
    await unmount(app);
    target.remove();
  }
});

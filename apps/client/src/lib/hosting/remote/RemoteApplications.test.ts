// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import RemoteApplications from './RemoteApplications.svelte';

it.each([true, false])('targets only the selected paired key (catalogue %s)', async (catalogue) => {
  const devices = ['first', 'second'].map((key) => ({
    key, name: 'Galaxy', fingerprint: key, address: 'fd00::1', path: 'DIRECT' as const, relay: null, expiresAt: null, streams: 0,
  }));
  const state = { active: 'valkey', running: ['valkey'], installed: catalogue ? ['valkey'] : ['valkey', 'caddy'], bundled: ['valkey', 'caddy'], paused: false };
  const api = {
    devices: async () => ({ ok: true as const, value: devices }),
    command: vi.fn().mockResolvedValueOnce(state).mockResolvedValueOnce({ ...state, running: ['valkey', 'caddy'], installed: ['valkey', 'caddy'] }).mockResolvedValueOnce(undefined),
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
    await vi.waitFor(() => expect(target.textContent).toContain('valkey, caddy'));
    const stops = [...target.querySelectorAll('button')].filter((button) => button.textContent?.trim() === 'Stop');
    expect(stops).toHaveLength(2);
    stops[1]?.click();
    await vi.waitFor(() => expect(target.textContent).toContain('No confirmed result'));
    expect(api.command).toHaveBeenLastCalledWith('second', 'stop-caddy');
  } finally {
    await unmount(app);
    target.remove();
  }
});

it('starts and stops the bundled Alpine worker without installing an application', async () => {
  const device = { key: 'phone', name: 'Galaxy', fingerprint: 'abcd', address: 'fd00::1', path: 'DIRECT' as const, relay: null, expiresAt: null, streams: 0 };
  const state = { active: '', running: [], installed: [], bundled: [], paused: false, alpineEnabled: false };
  const api = {
    devices: async () => ({ ok: true as const, value: [device] }),
    command: vi.fn().mockResolvedValueOnce(state).mockResolvedValueOnce({ ...state, alpineEnabled: true }).mockResolvedValueOnce(state),
  };
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(RemoteApplications, { target, props: { api, catalogue: true } });
  const button = (text: string) => [...target.querySelectorAll('button')].find((item) => item.textContent?.trim() === text);
  try {
    target.querySelector('summary')?.click();
    await vi.waitFor(() => expect(target.querySelector('select')).toBeTruthy());
    const select = target.querySelector('select');
    if (!select) throw new Error('Missing device list');
    select.value = 'phone';
    select.dispatchEvent(new Event('change'));
    flushSync();
    button('Refresh status')?.click();
    await vi.waitFor(() => expect(button('Start Alpine jobs')?.disabled).toBe(false));
    button('Start Alpine jobs')?.click();
    await vi.waitFor(() => expect(button('Stop Alpine jobs')?.disabled).toBe(false));
    button('Stop Alpine jobs')?.click();
    await vi.waitFor(() => expect(button('Start Alpine jobs')?.disabled).toBe(false));
    expect(api.command.mock.calls).toEqual([['phone', 'status'], ['phone', 'start-alpine'], ['phone', 'stop-alpine']]);
  } finally {
    await unmount(app);
    target.remove();
  }
});

it('refreshes a populated list, clears stale targets and recovers from a rejected read', async () => {
  const device = { key: 'phone', name: 'Galaxy', fingerprint: 'abcd', address: 'fd00::1', path: 'DIRECT', relay: null, expiresAt: null, streams: 0 };
  const devices = vi.fn().mockResolvedValue({ ok: true, value: [device] });
  const command = vi.fn();
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(RemoteApplications, { target, props: { api: { devices, command }, catalogue: true } });
  const refresh = () => [...target.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Refresh devices')?.click();
  try {
    target.querySelector('summary')?.click();
    await vi.waitFor(() => expect(target.querySelector('select')).toBeTruthy());
    const select = target.querySelector('select');
    if (!select) throw new Error('Missing device list');
    select.value = 'phone';
    select.dispatchEvent(new Event('change'));
    flushSync();
    devices.mockRejectedValueOnce(new Error('private transport error'));
    refresh();
    await vi.waitFor(() => expect(target.textContent).toContain('Check Link in Settings'));
    expect(target.textContent).not.toContain('private transport error');
    expect(target.querySelector('select')).toBeNull();
    refresh();
    await vi.waitFor(() => expect(target.querySelector('select')?.value).toBe(''));
    expect(target.textContent).not.toContain('Check Link in Settings');
    expect(command).not.toHaveBeenCalled();
  } finally {
    await unmount(app);
    target.remove();
  }
});

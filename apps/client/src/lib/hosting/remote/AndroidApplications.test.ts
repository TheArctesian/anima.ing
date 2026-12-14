// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import AndroidApplications from './AndroidApplications.svelte';

const shell = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: shell.invoke }));

it.each([true, false])('M6-5 reviews local deployment or removal (catalogue %s)', async (catalogue) => {
  const origin = 'https://hub.example';
  const idle = { state: 'stopped', name: '', bundled: ['valkey', 'caddy'], installed: catalogue ? [] : ['valkey'] };
  shell.invoke.mockReset().mockResolvedValueOnce(idle).mockResolvedValueOnce({})
    .mockResolvedValueOnce(catalogue ? { ...idle, installed: ['valkey'], state: 'running', name: 'valkey', completed: 0 } : { ...idle, installed: [] });
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(AndroidApplications, { target, props: { origin, catalogue } });
  const click = (label: string) => {
    const button = [...target.querySelectorAll('button')].find((item) => item.textContent?.trim() === label);
    expect(button).toBeDefined();
    button?.click();
    flushSync();
  };
  try {
    await vi.waitFor(() => expect(target.textContent).toContain('Valkey'));
    const label = catalogue ? 'Review install' : 'Remove';
    click(label);
    click('Cancel');
    expect(shell.invoke).toHaveBeenCalledTimes(1);
    click(label);
    click(catalogue ? 'Install and start' : 'Delete app and data');
    expect(shell.invoke).toHaveBeenCalledWith('android_workload', { origin, action: catalogue ? 'deploy-valkey' : 'remove-valkey' });
    await vi.waitFor(() => expect(target.textContent).toContain(catalogue ? 'running' : 'Browse Android'));
    if (catalogue) expect(target.querySelectorAll('button:disabled')).toHaveLength(1);
  } finally {
    await unmount(app);
    target.remove();
  }
});

it('starts a sibling locally and stops only the selected recipe', async () => {
  const origin = 'https://hub.example';
  const one = { state: 'running', name: 'valkey', running: ['valkey'], installed: ['valkey', 'caddy'], bundled: ['valkey', 'caddy'] };
  shell.invoke.mockReset().mockResolvedValueOnce(one).mockResolvedValueOnce({})
    .mockResolvedValueOnce({ ...one, running: ['valkey', 'caddy'] }).mockResolvedValueOnce({}).mockResolvedValueOnce(one);
  const target = document.createElement('div');
  document.body.append(target);
  const app = mount(AndroidApplications, { target, props: { origin } });
  const buttons = (label: string) => [...target.querySelectorAll('button')].filter((button) => button.textContent?.trim() === label);
  try {
    await vi.waitFor(() => expect(buttons('Start')[0]?.disabled).toBe(false));
    buttons('Start')[0]?.click();
    await vi.waitFor(() => expect(buttons('Stop')).toHaveLength(2));
    buttons('Stop')[1]?.click();
    await vi.waitFor(() => expect(buttons('Stop')).toHaveLength(1));
    expect(shell.invoke.mock.calls.map((call) => call[1].action)).toEqual(['apps', 'start-caddy', 'apps', 'stop-caddy', 'apps']);
  } finally {
    await unmount(app);
    target.remove();
  }
});

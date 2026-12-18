// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import LocalModels from './LocalModels.svelte';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

it('only saves a port after review and consent, and leaves environment ports read-only', async () => {
  const origin = 'https://hub.test';
  const target = document.createElement('div');
  const list = { saved: [], environment: [9090] };
  invoke.mockResolvedValue(list);
  const app = mount(LocalModels, { target, props: { origin } });
  const click = (label: string) => {
    const button = [...target.querySelectorAll('button')].find((b) => b.textContent.trim() === label);
    if (!button) throw new Error(label);
    button.click();
    flushSync();
  };
  flushSync();
  await vi.waitFor(() => expect(target.textContent).toContain('127.0.0.1:9090'));
  expect(target.textContent).not.toContain('Remove');
  const input = target.querySelector('input');
  if (!input) throw new Error('Port input missing');
  for (const value of ['http://127.0.0.1:8080', '08080', '1234', '9090', '8080']) {
    input.value = value;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    click('Review port');
    expect(target.textContent?.includes('Trust and add')).toBe(value === '8080');
  }
  expect(invoke).toHaveBeenCalledTimes(1);
  expect(target.textContent).toContain('127.0.0.1:8080');
  invoke.mockResolvedValueOnce({ ...list, saved: [8080] });
  click('Trust and add');
  expect(invoke).toHaveBeenLastCalledWith('model_chat_endpoints', { origin, input: { action: 'add', port: 8080, confirmed: true } });
  await vi.waitFor(() => expect(target.textContent).toContain('Remove'));
  click('Remove');
  expect(invoke).toHaveBeenLastCalledWith('model_chat_endpoints', { origin, input: { action: 'remove', port: 8080 } });
  await vi.waitFor(() => expect(target.textContent).not.toContain('127.0.0.1:8080'));
  await unmount(app);
});

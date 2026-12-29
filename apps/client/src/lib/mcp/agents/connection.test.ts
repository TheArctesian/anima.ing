// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import ConnectionCheck from './ConnectionCheck.svelte';
import { connectionWords, type ConnectionReport } from './connection';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

it('MI7: a failed check stays separate from configuration and can be checked again', async () => {
  const check = vi.fn<() => Promise<ConnectionReport>>()
    .mockResolvedValueOnce({ state: 'unavailable' })
    .mockResolvedValueOnce({ state: 'ready', tools: 12 });
  const app = mount(ConnectionCheck, { target: document.body, props: { check } });
  const settle = async (): Promise<void> => {
    for (let turn = 0; turn < 12; turn += 1) await Promise.resolve();
    flushSync();
  };
  try {
    await settle();
    expect(document.querySelector('[role="status"]')?.textContent).toContain('key store is unavailable');
    document.querySelector<HTMLButtonElement>('button')?.click();
    await settle();
    expect(document.querySelector('[role="status"]')?.textContent).toContain('12 tools available');
    expect(document.body.textContent).toContain('does not confirm that a coding agent connected');
    expect(check).toHaveBeenCalledTimes(2);
  } finally {
    await unmount(app);
    document.body.replaceChildren();
  }
});

it('MI7: the tool count agrees with the number returned', () => {
  expect(connectionWords({ state: 'ready', tools: 1 })).toBe('MCP connected. 1 tool available.');
  expect(connectionWords({ state: 'ready', tools: 0 })).toBe('MCP connected. 0 tools available.');
});

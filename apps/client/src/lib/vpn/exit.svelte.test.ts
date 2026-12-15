// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import InternetExit from './InternetExit.svelte';

const shell = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: () => true }));
vi.mock('@tauri-apps/api/core', () => shell);
vi.mock('motion', async (original) => ({
  ...(await original<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

it('pairs only on request and clears the private code when the proxy stops', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Linux');
  shell.invoke.mockImplementation((command: string, args?: { action: string }) => {
    if (command === 'link_status') return Promise.resolve({ joined: true, state: 'up', publicKey: 'test-device' });
    if (args?.action === 'connect') return Promise.resolve({ action: 'connect', value: '127.0.0.1:1080' });
    return Promise.resolve({ action: 'stop', value: '' });
  });
  const app = mount(InternetExit, { target: document.body });
  try {
    flushSync();
    const click = (label: string): void => {
      const button = [...document.querySelectorAll('button')].find((element) => element.textContent.trim() === label);
      if (!button) throw new Error(label);
      button.click();
      flushSync();
    };
    const field = await vi.waitFor(() => {
      const input = document.querySelector<HTMLInputElement>('[aria-label="Exit code"]');
      if (!input) throw new Error('Missing pairing input');
      return input;
    });
    field.value = 'synthetic-code';
    field.dispatchEvent(new Event('input'));
    flushSync();
    expect(shell.invoke).not.toHaveBeenCalledWith('link_exit', expect.objectContaining({ action: 'connect' }));
    click('Start proxy');
    await vi.waitFor(() => expect(document.body.textContent).toContain('127.0.0.1:1080'));
    expect(shell.invoke).toHaveBeenCalledWith('link_exit', { action: 'connect', value: 'synthetic-code' });
    click('Stop proxy');
    await vi.waitFor(() => expect(document.querySelector<HTMLInputElement>('[aria-label="Exit code"]')?.value).toBe(''));
  } finally {
    await unmount(app);
    vi.restoreAllMocks();
  }
});

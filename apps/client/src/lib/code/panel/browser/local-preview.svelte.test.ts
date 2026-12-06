// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import LocalPreview from './LocalPreview.svelte';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function inputPort(): HTMLInputElement {
  return document.querySelector<HTMLInputElement>('input[name="port"]') ?? expect.fail('Missing the port field');
}

function enter(value: string): void {
  const input = inputPort();
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

function submit(): void {
  const form = inputPort().form ?? expect.fail('The port field has no form');
  form.requestSubmit();
  flushSync();
}

it('opens only an explicitly submitted numeric loopback destination and can retry a failed opener', async () => {
  const retry = Promise.withResolvers<undefined>();
  const openBrowser = vi.fn<(address: string) => Promise<void>>()
    .mockRejectedValueOnce(new Error('Synthetic browser refusal'))
    .mockReturnValueOnce(retry.promise);
  app = mount(LocalPreview, { target: document.body, props: { openBrowser } });
  flushSync();
  expect(inputPort().labels?.[0]?.textContent).toContain('Port');
  expect(inputPort().inputMode).toBe('numeric');

  for (const invalid of ['', '0', '65536', '3000.0', '3000/path', 'http://127.0.0.1:3000/', '３０００', '3000 ']) {
    enter(invalid);
    submit();
    expect(document.querySelector('[role="alert"]')?.textContent).toContain('Enter a port');
  }
  expect(openBrowser).not.toHaveBeenCalled();

  enter('3000');
  expect(document.body.textContent).toContain('http://127.0.0.1:3000/');
  expect(openBrowser).not.toHaveBeenCalled();
  submit();
  await vi.waitFor(() => expect(document.querySelector('[role="alert"]')?.textContent).toContain('could not open'));
  expect(openBrowser).toHaveBeenCalledExactlyOnceWith('http://127.0.0.1:3000/');

  inputPort().focus();
  submit();
  submit();
  expect(inputPort().readOnly).toBe(true);
  expect(document.activeElement).toBe(inputPort());
  expect(openBrowser.mock.calls).toEqual([['http://127.0.0.1:3000/'], ['http://127.0.0.1:3000/']]);
  retry.resolve(undefined);
  await vi.waitFor(() => expect(inputPort().readOnly).toBe(false));
  expect(document.querySelector('[role="alert"]')).toBeNull();
});

it('opens a reported port in the system browser only while its workspace still owns the preview', async () => {
  const openBrowser = vi.fn<(address: string) => Promise<void>>().mockResolvedValue(undefined);
  let current = false;
  app = mount(LocalPreview, { target: document.body, props: {
    openBrowser,
    ownerIsCurrent: () => current,
    servers: [{ id: 'reported', port: 4321, observation: 'terminal_reported' }],
  } });
  flushSync();
  const server = document.querySelector<HTMLButtonElement>('[aria-label="Open port 4321 in browser"]')
    ?? expect.fail('The candidate needs an explicit browser action');
  server.click();
  expect(openBrowser).not.toHaveBeenCalled();

  current = true;
  server.click();
  await vi.waitFor(() => expect(openBrowser).toHaveBeenCalledExactlyOnceWith('http://127.0.0.1:4321/'));
});

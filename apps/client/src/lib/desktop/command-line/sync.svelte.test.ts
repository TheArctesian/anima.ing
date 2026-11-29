// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import Sync from './Sync.fixture.svelte';
import { signOutCommandLine } from './sign-in';

const desktop = vi.hoisted(() => ({
  invoke: vi.fn<(command: string, args: Record<string, unknown>) => Promise<void>>(),
  token: vi.fn<() => Promise<string | null>>(),
  hub: {
    address: {
      origin: 'http://127.0.0.1:41641',
      http: 'http://127.0.0.1:41641/graphql',
      socket: 'ws://127.0.0.1:41641/graphql',
    },
    status: { current: { connection: 'connected' } },
  },
}));

vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/devices') } }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => ({ commandLine: true }) }));
vi.mock('$lib/hub/context', () => ({ useHub: () => desktop.hub }));
vi.mock('$lib/access/listener/check', () => ({ tokenFor: () => desktop.token }));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true, invoke: desktop.invoke }));

let sync: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  vi.useFakeTimers();
  desktop.token.mockReset().mockResolvedValue('fixture-session');
  desktop.invoke.mockReset().mockResolvedValue(undefined);
});

afterEach(async () => {
  if (sync !== undefined) await unmount(sync);
  sync = undefined;
  vi.useRealTimers();
});

it('R-383: startup signs in once the app session is readable and the CLI accepts it', async () => {
  desktop.token.mockResolvedValueOnce(null).mockRejectedValueOnce(new Error('Keychain is busy'));
  desktop.invoke.mockRejectedValueOnce({ code: 'refused' });
  sync = mount(Sync, { target: document.body });
  flushSync();
  await vi.advanceTimersByTimeAsync(60_000);

  expect(desktop.invoke.mock.calls.map(([command]) => command)).toEqual(['command_line_adopt', 'command_line_adopt']);
  expect(document.body.textContent).toContain('Command line signed in with this app.');
});

it('R-383: persistent refusal reports the failure and lets the operator try again', async () => {
  desktop.invoke.mockRejectedValue({ code: 'refused' });
  sync = mount(Sync, { target: document.body });
  flushSync();
  await vi.advanceTimersByTimeAsync(60_000);

  expect(document.body.textContent).toContain('Could not sign in the command line.');
  expect(desktop.invoke).toHaveBeenCalledTimes(4);
  const retry = [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Retry sign-in');
  expect(retry?.disabled).toBe(false);
  desktop.invoke.mockResolvedValue(undefined);
  retry?.click();
  flushSync();
  await vi.advanceTimersByTimeAsync(0);

  expect(document.body.textContent).toContain('Command line signed in with this app.');
});

it('R-383: leaving the signed-in view cancels the handoff even if the session read finishes later', async () => {
  desktop.token.mockImplementationOnce(() => new Promise((resolve) => {
    setTimeout(() => { resolve('fixture-session'); }, 100);
  }));
  sync = mount(Sync, { target: document.body });
  flushSync();
  expect(desktop.token).toHaveBeenCalledOnce();
  await unmount(sync);
  sync = undefined;
  await vi.advanceTimersByTimeAsync(60_000);

  expect(desktop.invoke).not.toHaveBeenCalled();
});

it('R-383: signing out cancels a scheduled retry before the page changes', async () => {
  desktop.invoke.mockRejectedValueOnce({ code: 'refused' });
  sync = mount(Sync, { target: document.body });
  flushSync();
  await vi.advanceTimersByTimeAsync(0);
  expect(document.body.textContent).toContain('Retrying command-line sign-in');

  await signOutCommandLine(desktop.hub.address);
  await vi.advanceTimersByTimeAsync(60_000);

  expect(desktop.invoke.mock.calls.map(([command]) => command)).toEqual(['command_line_adopt', 'command_line_sign_out']);
});

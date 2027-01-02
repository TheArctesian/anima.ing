// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { LinkDevice } from '../api';
import type { CommandCalls } from './api';
import CommandMaker from './CommandMaker.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const NOW = new Date('2026-12-29T10:00:00Z');
const INSTALL = { invite: 'anima-invite.1.Y29kZQ.hub', claim: 'Q2xhaW0', expiresAt: '2026-12-29T10:10:00Z' };
const SERVER: LinkDevice = { key: 'k', fingerprint: 'ab12', name: 'server', address: 'fd41::7', path: 'DIRECT', relay: null, expiresAt: null, streams: 1 };

let app: ReturnType<typeof mount> | undefined;
const props = $state({ now: NOW });

function fakeCalls() {
  return {
    install: vi.fn<CommandCalls['install']>(() => Promise.resolve({ ok: true, value: INSTALL })),
    linked: vi.fn<CommandCalls['linked']>(() => Promise.resolve({ ok: true, value: [] })),
    hosts: vi.fn<CommandCalls['hosts']>(() => Promise.resolve({ ok: true, value: [] })),
  };
}

function show(calls: CommandCalls, onadded = vi.fn()) {
  app = mount(CommandMaker, { target: document.body, props: { calls, onadded, get now() { return props.now; } } });
  return onadded;
}

function press(label: string): void {
  const found = [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === label);
  if (found === undefined) throw new Error(`no button ${label}`);
  found.click();
  flushSync();
}

async function make(name: string): Promise<void> {
  const input = document.querySelector<HTMLInputElement>('input[autocomplete="off"]');
  if (input === null) throw new Error('no name field');
  input.value = name;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  press('Make command');
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
}

beforeEach(() => {
  vi.useFakeTimers();
  props.now = NOW;
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
  vi.useRealTimers();
});

it('HM-T70: the command is copied whole while its code is covered, and works for ten minutes', async () => {
  const written = vi.fn(() => Promise.resolve());
  vi.stubGlobal('navigator', { clipboard: { writeText: written } });
  const calls = fakeCalls();
  show(calls);
  await make('server');
  expect(calls.install).toHaveBeenCalledWith('server');
  expect(document.body.innerHTML).not.toContain('Q2xhaW0');
  press('Copy command');
  expect(written).toHaveBeenCalledWith(expect.stringContaining("ANIMA_INSTALL_CODE='anima-install.1.Q2xhaW0.anima-invite.1.Y29kZQ.hub' sh"));
  press('Show code');
  expect(document.querySelector('code')?.textContent).toContain('Q2xhaW0');

  props.now = new Date('2026-12-29T10:10:00Z');
  flushSync();
  expect(document.body.textContent).toContain('The code expired');
  expect(document.querySelector('code')).toBeNull();
  press('Make a new command');
  await vi.advanceTimersByTimeAsync(0);
  expect(calls.install).toHaveBeenCalledTimes(2);
  vi.unstubAllGlobals();
});

it('HM-T70: the dialog follows the computer until it is in Devices, then asks no more', async () => {
  const calls = fakeCalls();
  const added = show(calls);
  await make('server');
  expect(document.querySelector('[role="status"]:not(.outcome)')?.textContent).toBe('Waiting for server.');
  calls.linked.mockResolvedValue({ ok: true, value: [SERVER] });
  await vi.advanceTimersByTimeAsync(3000);
  flushSync();
  expect(document.body.textContent).toContain('server joined');
  calls.hosts.mockResolvedValue({ ok: true, value: ['fd41::7'] });
  await vi.advanceTimersByTimeAsync(3000);
  flushSync();
  expect(document.body.textContent).toContain('server is in Devices.');
  expect(added).toHaveBeenCalledOnce();
  const asked = calls.linked.mock.calls.length;
  await vi.advanceTimersByTimeAsync(9000);
  expect(calls.linked).toHaveBeenCalledTimes(asked);
});

it('HM-T70: a computer that joins in the last seconds of the code is still added', async () => {
  const calls = fakeCalls();
  const added = show(calls);
  await make('server');
  props.now = new Date('2026-12-29T10:10:01Z');
  flushSync();
  expect(document.body.textContent).toContain('The code expired');
  calls.linked.mockResolvedValue({ ok: true, value: [SERVER] });
  calls.hosts.mockResolvedValue({ ok: true, value: ['fd41::7'] });
  await vi.advanceTimersByTimeAsync(3000);
  flushSync();
  expect(document.body.textContent).toContain('server is in Devices.');
  expect(added).toHaveBeenCalledOnce();
});

it('HM-T70: a computer that joined and was never added ends with a new command, and the hub is asked no more', async () => {
  const calls = fakeCalls();
  calls.linked.mockResolvedValue({ ok: true, value: [SERVER] });
  show(calls);
  await make('server');
  await vi.advanceTimersByTimeAsync(3000);
  props.now = new Date('2026-12-29T10:11:00Z');
  flushSync();
  expect(document.body.textContent).toContain('it is not in Devices');
  const asked = calls.linked.mock.calls.length;
  await vi.advanceTimersByTimeAsync(9000);
  expect(calls.linked).toHaveBeenCalledTimes(asked);
  press('Make a new command');
  await vi.advanceTimersByTimeAsync(0);
  expect(calls.install).toHaveBeenCalledTimes(2);
});

it('HM-T70: a code that a refused copy uncovered can be covered again', async () => {
  vi.stubGlobal('navigator', { clipboard: { writeText: () => Promise.reject(new Error('refused')) } });
  show(fakeCalls());
  await make('server');
  press('Copy command');
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
  expect(document.querySelector('code')?.textContent).toContain('Q2xhaW0');
  press('Hide code');
  expect(document.querySelector('code')?.textContent).not.toContain('Q2xhaW0');
  vi.unstubAllGlobals();
});

it('HM-T70: a computer that is on the link already is not reported as added', async () => {
  const calls = fakeCalls();
  calls.install.mockResolvedValue({ ok: true, value: { ...INSTALL, invite: null } });
  calls.linked.mockResolvedValue({ ok: true, value: [SERVER] });
  calls.hosts.mockResolvedValue({ ok: true, value: ['fd41::7'] });
  const added = show(calls);
  await make('server');
  await vi.advanceTimersByTimeAsync(3000);
  flushSync();
  expect(document.body.textContent).toContain('server is on the link already');
  expect(added).not.toHaveBeenCalled();
});

it('HM-T70: a hub with no link says so and shows no command', async () => {
  const calls = fakeCalls();
  calls.install.mockResolvedValue({ ok: false, error: { code: 'UNAVAILABLE', message: 'off' } });
  show(calls);
  await make('server');
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('no private link');
  expect(document.querySelector('code')).toBeNull();
});

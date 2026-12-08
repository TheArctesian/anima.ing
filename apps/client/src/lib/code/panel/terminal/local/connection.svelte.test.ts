import { afterEach, expect, it, vi } from 'vitest';
import type { TerminalReply, TerminalRequest } from '$lib/agent-threads/workspace/terminal';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { RunnerShellError } from '$lib/desktop/agent-threads/runner';
import { TerminalCalls } from './calls';
import { LocalTerminalConnection } from './connection.svelte';

const THREAD = '0190a000-0000-7000-8000-000000000001';
const SESSION = '0190a000-0000-7000-8000-000000000002';
const FIRST = Uint8Array.of(65);
const SECOND = Uint8Array.of(66);

function chunk(bytes: Uint8Array, next: number) {
  return { kind: 'chunk' as const, bytes, next, skipped: false, ended: false };
}

function fixture(session: string | null = SESSION) {
  vi.useFakeTimers();
  const runner = vi.fn<(request: TerminalRequest) => Promise<TerminalReply>>();
  const live = new LiveThreads({
    async call(action) {
      if (action.call !== 'local_terminal') throw new Error('Expected a terminal call');
      return { outcome: 'local_terminal', terminal: await runner(action.terminal) };
    },
    watch: () => Promise.resolve(() => undefined),
    notify: () => Promise.resolve(),
  }, () => ({ front: true, chosen: THREAD }));
  const calls = new TerminalCalls((terminal) => live.call({ call: 'local_terminal', terminal }));
  const connection = new LocalTerminalConnection(THREAD, ({ thread, ...command }) => {
    if (session === null) return calls.call({ thread, ...command });
    const attach = command.kind === 'open' ? { kind: 'resize' as const, rows: command.rows, cols: command.cols } : command;
    return calls.call({ kind: 'session', thread, session, command: attach });
  });
  const screen = {
    size: () => ({ rows: 24, cols: 80 }),
    write: vi.fn(),
    reset: vi.fn(),
    fit: vi.fn(),
    focus: vi.fn(),
    blur: vi.fn(),
    paste: vi.fn(),
    find: () => false,
    clearFind: vi.fn(),
    selection: () => '',
    jumpToLive: vi.fn(),
    dispose: vi.fn(),
  };
  runner.mockResolvedValueOnce({ kind: 'ready' }).mockResolvedValueOnce(chunk(FIRST, 1));
  return { connection, runner, screen, open: () => connection.open(() => Promise.resolve(screen)) };
}

afterEach(() => vi.useRealTimers());

it.each(['not_running', 'outcome_unknown'] as const)('continues the attached screen at the same cursor after %s', async (problem) => {
  const { connection, runner, screen, open } = fixture();
  runner.mockRejectedValueOnce(new RunnerShellError(problem)).mockResolvedValueOnce(chunk(SECOND, 2));
  await open();
  await vi.advanceTimersToNextTimerAsync();
  expect(connection.phase).toBe('ready');
  await vi.advanceTimersToNextTimerAsync();
  expect(screen.write.mock.calls).toEqual([[FIRST], [SECOND]]);
  expect(screen.focus).toHaveBeenCalledOnce();
  expect(screen.dispose).not.toHaveBeenCalled();
  expect(runner.mock.calls.map(([request]) => request)).toEqual([
    { kind: 'session', thread: THREAD, session: SESSION, command: { kind: 'resize', rows: 24, cols: 80 } },
    { kind: 'session', thread: THREAD, session: SESSION, command: { kind: 'read', after: 0 } },
    { kind: 'session', thread: THREAD, session: SESSION, command: { kind: 'read', after: 1 } },
    { kind: 'session', thread: THREAD, session: SESSION, command: { kind: 'read', after: 1 } },
  ]);
  connection.detach();
});

it('stops on the runner’s refusal for a lost session', async () => {
  const { connection, runner, screen, open } = fixture();
  runner.mockRejectedValueOnce(new RunnerShellError('not_running')).mockResolvedValueOnce({ kind: 'refused', words: 'The terminal is closed.' });
  await open();
  await vi.advanceTimersToNextTimerAsync();
  await vi.advanceTimersToNextTimerAsync();
  expect(connection.problem).toBe('The terminal is closed.');
  expect(screen.write.mock.calls).toEqual([[FIRST]]);
  await vi.advanceTimersByTimeAsync(10_000);
  expect(runner).toHaveBeenCalledTimes(4);
  connection.detach();
});

it.each(['detached', 'retry limit'])('does not keep reading after the %s', async (reason) => {
  const { connection, runner, open } = fixture();
  runner.mockRejectedValue(new RunnerShellError('not_running'));
  await open();
  await vi.advanceTimersToNextTimerAsync();
  if (reason === 'detached') connection.detach();
  await vi.advanceTimersByTimeAsync(10_000);
  expect(runner).toHaveBeenCalledTimes(reason === 'detached' ? 3 : 7);
  if (reason === 'retry limit') expect(connection.phase).toBe('failed');
  connection.detach();
});

it('does not retry an ambiguous read on the legacy default process', async () => {
  const { connection, runner, open } = fixture(null);
  runner.mockRejectedValue(new RunnerShellError('not_running'));
  await open();
  await vi.advanceTimersByTimeAsync(10_000);
  expect(runner).toHaveBeenCalledTimes(3);
  expect(connection.phase).toBe('failed');
  connection.detach();
});

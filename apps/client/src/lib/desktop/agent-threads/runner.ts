import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { outcomeFrom, updateFrom, type Action, type Outcome, type Update } from '$lib/agent-threads/live/run';

/** The shell's codes (THR-128). */
export type RunnerProblem = 'caller' | 'not_running' | 'foreign' | 'bad_call' | 'notification' | 'older_daemon' | 'outcome_unknown' | 'failed';

const MESSAGES: Readonly<Record<RunnerProblem, string>> = {
  caller: 'Only the main window can drive the threads.',
  not_running: 'The thread runner of this computer is not running. Start the Anima daemon.',
  foreign: 'The socket of the thread runner is not a private socket of this user.',
  bad_call: 'The call did not read.',
  notification: 'The notification was not shown.',
  older_daemon:
    'The daemon on this computer is older than this app and does not know this call. Quit Anima and open it again: the app updates the daemon at its start. Or install the daemon again in the settings of this computer, at Metrics source: Daemon.',
  outcome_unknown: 'The prompt may already have reached the runner. Check the thread before sending it again.',
  failed: 'The thread runner did not answer.',
};

const PROBLEMS = Object.keys(MESSAGES);

/** The message is fixed text: nothing of the shell's error reaches the screen (LOG-007). */
export class RunnerShellError extends Error {
  constructor(readonly problem: RunnerProblem) {
    super(MESSAGES[problem]);
    this.name = 'RunnerShellError';
  }
}

function problemOf(reason: unknown): RunnerProblem {
  const code = typeof reason === 'object' && reason !== null && 'code' in reason ? reason.code : undefined;
  return typeof code === 'string' && PROBLEMS.includes(code) ? (code as RunnerProblem) : 'failed';
}

function startupWords(reason: unknown): string | undefined {
  if (reason === 'keychain_wait') return 'The Code runner needs Keychain access. In the macOS Keychain prompt for the Anima daemon, click Always Allow.';
  if (reason === 'holder_locked') return 'An existing Code holder still owns holder.lock. Finish or save its active sessions before ending the holder. The daemon will retry after it exits.';
  return undefined;
}

export interface RunnerShell {
  /** A refusal of the runner is an outcome, not an error. */
  call(action: Action): Promise<Outcome>;
  watch(onUpdate: (update: Update) => void, onLink: (linked: boolean, startup?: string) => void): Promise<() => void>;
  /** A system notification of this computer (THR-059). */
  notify(title: string, words: string, thread: string): Promise<void>;
}

export const desktopRunnerShell: RunnerShell | null = isTauri()
  ? {
      async call(action) {
        let answer: unknown;
        try {
          answer = await invoke('agent_runner_call', { action });
        } catch (reason) {
          throw new RunnerShellError(problemOf(reason));
        }
        const outcome = outcomeFrom(answer);
        if (outcome === null) throw new RunnerShellError('failed');
        return outcome;
      },
      async watch(onUpdate, onLink) {
        const stops = await Promise.all([
          listen<unknown>('agent-runner:update', (event) => {
            const update = updateFrom(event.payload);
            if (update !== null) onUpdate(update);
          }),
          listen<unknown>('agent-runner:link', (event) => {
            onLink(event.payload === true, startupWords(event.payload));
          }),
        ]);
        try {
          await invoke('agent_runner_watch');
        } catch (reason) {
          for (const stop of stops) stop();
          throw new RunnerShellError(problemOf(reason));
        }
        return () => {
          for (const stop of stops) stop();
        };
      },
      async notify(title, words, thread) {
        try {
          await invoke('agent_thread_notify', { title, words, thread });
        } catch (reason) {
          throw new RunnerShellError(problemOf(reason));
        }
      },
    }
  : null;

const THREAD_ID = /^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/;

export function watchThreadNotice(onOpen: (thread: string) => void): Promise<() => void> {
  return listen<unknown>('agent-thread:notification-open', ({ payload }) => {
    if (typeof payload === 'string' && THREAD_ID.test(payload)) onOpen(payload);
  });
}

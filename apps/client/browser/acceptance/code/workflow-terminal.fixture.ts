import type { BrowserContext } from '@playwright/test';

export interface NativeAction {
  readonly call: string;
  readonly workflow?: { readonly kind: string; readonly id?: string; readonly name?: string; readonly thread: string; readonly step?: string; readonly session?: string; readonly paused?: boolean; readonly expected?: number; readonly steps?: readonly { name: string; script: string; revision: string }[] };
  readonly terminal?: { readonly kind: string; readonly thread?: string; readonly worktree?: string; readonly session?: string; readonly command?: { readonly kind: string; readonly after?: number }; readonly action?: { readonly kind: string; readonly session?: string } };
}

export type PauseFixture = (call: NonNullable<NativeAction['workflow']>, saved: SavedFixture, write: (state: unknown) => Promise<unknown>) => Promise<unknown> | null;

export type TerminalFixtureRoute = (call: NativeAction) => Promise<unknown> | undefined;

export interface SavedFixture {
  id: string;
  name: string;
  control?: { paused: boolean; revision: number };
  steps: { id: string; draft: { name: string; script: string; revision: string }; state: Record<string, unknown> }[];
}

export type Mode = 'complete' | 'cancel' | 'already-exited';

export async function installWorkflowTerminal(context: BrowserContext, mode: Mode, identity: { key: string; thread: string; root: string; session: string }): Promise<void> {
  await context.addInitScript(({ mode, thread, root, session, key }) => {
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    const pause: PauseFixture = (call, saved, write) => {
      if (saved.control === undefined || call.expected !== saved.control.revision || call.paused === undefined) return null;
      saved.control = { paused: call.paused, revision: saved.control.revision + 1 };
      const response = write(saved);
      if (Reflect.get(window, 'workflowPauseReplyLost') !== true) return response;
      Reflect.set(window, 'workflowPauseReplyLost', false);
      return response.then(() => Promise.reject(Object.assign(new Error('outcome_unknown'), { code: 'outcome_unknown' })));
    };
    Reflect.set(window, 'workflowPauseFixture', pause);
    const terminals: NativeAction[] = [];
    Reflect.set(window, 'workflowTerminalRequests', terminals);
    const terminal = (body: Record<string, unknown>) => Promise.resolve({ outcome: 'local_terminal', terminal: body });
    function status(call: NonNullable<NativeAction['terminal']>, saved: SavedFixture): Promise<unknown> {
      const current = saved.steps[0];
      if (call.worktree !== root || call.action?.session !== session || current === undefined) {
        return terminal({ kind: 'refused', words: 'The fixture did not find this script receipt.' });
      }
      if (mode === 'already-exited' && Reflect.get(window, 'workflowExitRecorded') === true && current.state['state'] === 'reserved') {
        current.state = { state: 'reported', attempt: session, result: 'failed', exit_code: 7 };
        localStorage.setItem(key, JSON.stringify(saved));
      }
      const state = current.state['state'];
      const result = state === 'reported' ? { kind: 'exited', code: 7 } : { kind: state === 'effects_unconfirmed' ? 'closed' : 'submitted' };
      return terminal({ kind: 'script_status', session, status: result });
    }
    function close(call: NonNullable<NativeAction['terminal']>, saved: SavedFixture): Promise<unknown> {
      const current = saved.steps[0];
      if (mode !== 'cancel' || call.session !== session || current?.state['state'] !== 'reserved') {
        return terminal({ kind: 'refused', words: 'The fixture refused this terminal close.' });
      }
      current.state = { state: 'effects_unconfirmed', attempt: session, acknowledged: false };
      localStorage.setItem(key, JSON.stringify(saved));
      return Promise.reject(Object.assign(new Error('outcome_unknown'), { code: 'outcome_unknown' }));
    }
    Reflect.set(window, 'workflowTestTerminal', (action: NativeAction): Promise<unknown> | undefined => {
      const call = action.terminal;
      const raw = localStorage.getItem(key);
      if (call?.thread !== thread || raw === null) return undefined;
      const saved = JSON.parse(raw) as SavedFixture;
      if (call.kind === 'project_scripts' && call.action?.kind === 'status') return status(call, saved);
      if (call.kind === 'session' && call.command?.kind === 'close') {
        terminals.push(action);
        return close(call, saved);
      }
      return undefined;
    });
  }, { mode, ...identity });
}

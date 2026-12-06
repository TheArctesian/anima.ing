import type { TerminalCalls } from './calls';

export const TERMINAL_SCRIPT_CONTEXT = Symbol('worktree terminal scripts');

/** The local drawer that an explicitly requested project script can attach to. */
export interface TerminalScriptContext {
  readonly calls: TerminalCalls;
  readonly attach: (thread: string, worktree: string, session: string) => void;
}

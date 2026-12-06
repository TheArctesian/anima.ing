import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { TerminalReply, TerminalRequest } from '$lib/agent-threads/workspace/terminal';

export type TerminalCaller = Pick<TerminalCalls, 'call'>;

const FAILED: TerminalReply = { kind: 'refused', words: 'The local terminal did not answer.' };

/** Mutations stay in order for the same PTY even when its screen detaches and reopens. */
export class TerminalCalls {
  private readonly pending = new Map<string, Promise<TerminalReply>>();

  constructor(private readonly invoke: (request: TerminalRequest) => Promise<CallResult>) {}

  async #call(request: TerminalRequest): Promise<TerminalReply> {
    try {
      const result = await this.invoke(request);
      if (!result.ok) return { kind: 'refused', words: result.words, delivery: result.delivery };
      return result.outcome.outcome === 'local_terminal' ? result.outcome.terminal : FAILED;
    } catch {
      return FAILED;
    }
  }

  forRepository(repository: string): TerminalCaller {
    return { call: (request) => {
      const { thread, ...terminal } = request;
      return terminal.kind === 'session' || terminal.kind === 'list_sessions'
        ? this.call({ kind: 'repository', thread, repository, terminal })
        : Promise.resolve({ kind: 'refused', words: 'Choose a named session in this repository.' });
    } };
  }

  call(request: TerminalRequest): Promise<TerminalReply> {
    if (request.kind === 'project_scripts' && request.action.kind === 'status') return this.#call(request);
    const command = request.kind === 'repository' ? request.terminal : request;
    if (command.kind === 'read' || command.kind === 'list_sessions' || command.kind === 'list_session_history' || (command.kind === 'session' && command.command.kind === 'read')) return this.#call(request);
    const terminal = command.kind === 'session' ? `${request.thread}/${command.session}` : request.thread;
    const previous = this.pending.get(terminal) ?? Promise.resolve();
    const current = previous.then(() => this.#call(request));
    this.pending.set(terminal, current);
    void current.then(() => {
      if (this.pending.get(terminal) === current) this.pending.delete(terminal);
    });
    return current;
  }
}

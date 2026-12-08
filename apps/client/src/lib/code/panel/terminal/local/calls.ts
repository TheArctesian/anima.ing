import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { TerminalReply as WireTerminalReply, TerminalRequest } from '$lib/agent-threads/workspace/terminal';

export type TerminalReply = WireTerminalReply & { readonly retryRead?: true };

interface TerminalCommand {
  readonly kind: string;
  readonly command?: { readonly kind: string };
}

function isNamedRead(request: TerminalCommand & { readonly terminal?: TerminalCommand }): boolean {
  const scoped = request.kind === 'repository' ? request.terminal : request;
  return scoped?.kind === 'session' && scoped.command?.kind === 'read';
}

export type TerminalCaller = Pick<TerminalCalls, 'call'>;

const FAILED: TerminalReply = { kind: 'refused', words: 'The local terminal did not answer.' };

/** Mutations stay in order for the same PTY even when its screen detaches and reopens. */
export class TerminalCalls {
  private readonly pending = new Map<string, Promise<TerminalReply>>();

  constructor(private readonly invoke: (request: TerminalRequest) => Promise<CallResult>) {}

  async #call(request: TerminalRequest): Promise<TerminalReply> {
    try {
      const result = await this.invoke(request);
      if (!result.ok) {
        const failure = { kind: 'refused' as const, words: result.words, delivery: result.delivery };
        // The legacy default key can refer to a replacement process after a runner restart.
        if (isNamedRead(request) && (result.runnerUnavailable === true || result.delivery === 'unknown')) {
          return { ...failure, retryRead: true };
        }
        return failure;
      }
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
    const command = request.kind === 'repository' ? request.terminal : request;
    if (command.kind === 'read' || command.kind === 'list_sessions' || (command.kind === 'session' && command.command.kind === 'read')) return this.#call(request);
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

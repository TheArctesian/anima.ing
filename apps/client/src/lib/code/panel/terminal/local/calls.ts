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

  call(request: TerminalRequest): Promise<TerminalReply> {
    if (request.kind === 'project_scripts' && request.action.kind === 'status') return this.#call(request);
    if (request.kind === 'read' || request.kind === 'list_sessions' || request.kind === 'list_session_history' || (request.kind === 'session' && request.command.kind === 'read')) return this.#call(request);
    const terminal = request.kind === 'session' ? `${request.thread}/${request.session}` : request.thread;
    const previous = this.pending.get(terminal) ?? Promise.resolve();
    const current = previous.then(() => this.#call(request));
    this.pending.set(terminal, current);
    void current.then(() => {
      if (this.pending.get(terminal) === current) this.pending.delete(terminal);
    });
    return current;
  }
}

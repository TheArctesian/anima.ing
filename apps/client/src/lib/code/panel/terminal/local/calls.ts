import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { TerminalReply, TerminalRequest } from '$lib/agent-threads/workspace/terminal';

const FAILED: TerminalReply = { kind: 'refused', words: 'The local terminal did not answer.' };

/** Mutations stay in order even when a drawer detaches and is opened again for the same thread. */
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

  call(request: TerminalRequest): Promise<TerminalReply> {
    if (request.kind === 'read' || request.kind === 'list_sessions' || (request.kind === 'session' && request.command.kind === 'read')) return this.#call(request);
    const previous = this.pending.get(request.thread) ?? Promise.resolve();
    const current = previous.then(() => this.#call(request));
    this.pending.set(request.thread, current);
    void current.then(() => {
      if (this.pending.get(request.thread) === current) this.pending.delete(request.thread);
    });
    return current;
  }
}

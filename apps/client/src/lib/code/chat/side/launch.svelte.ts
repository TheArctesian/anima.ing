import { isRunnerId } from '$lib/agent-threads/live/details';
import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action, RunRow } from '$lib/agent-threads/live/run';

const COULD_NOT_START = 'The thread runner could not start this side chat.';

export function offersSideChat(row: RunRow): boolean {
  return row.sideChatCapable === true && row.program === 'codex' && isRunnerId(row.id);
}

export class SideChatLaunch {
  pending = $state<string | null>(null);
  problem = $state<{ readonly source: string; readonly words: string } | null>(null);
  #disposed = false;

  constructor(private readonly call: (action: Extract<Action, { call: 'side_chat' }>) => Promise<CallResult>) {}

  dispose(): void {
    this.#disposed = true;
  }

  async start(row: RunRow, source: string, opened: (child: string) => void): Promise<void> {
    if (this.#disposed || this.pending !== null || !offersSideChat(row)) return;
    this.pending = source;
    this.problem = null;
    try {
      const result = await this.call({ call: 'side_chat', parent: row.id, source_turn: source });
      if (this.#disposed) return;
      if (!result.ok) this.problem = { source, words: result.words };
      else if (result.outcome.outcome === 'started' && isRunnerId(result.outcome.thread) && result.outcome.thread !== row.id) opened(result.outcome.thread);
      else this.problem = { source, words: COULD_NOT_START };
    } catch {
      if (!this.#disposed) this.problem = { source, words: COULD_NOT_START };
    } finally {
      this.pending = null;
    }
  }
}

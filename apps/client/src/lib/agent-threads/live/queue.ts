/** The runner sends the first queued prompt after a turn that ended well; an interrupt or a failure stops the queue (TH109). */

export type LastTurn = 'done' | 'failed' | 'interrupted';

export interface QueuedPrompt {
  readonly id: string;
  readonly text: string;
  readonly maybeSent?: true;
}

export const MOST_QUEUED = 20;

const LAST_TURNS: readonly string[] = ['done', 'failed', 'interrupted'];

/** A row from a runner without the queue has none; a prompt that does not read is left out. */
export function queuedFrom(value: unknown): readonly QueuedPrompt[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap((each: unknown) => {
    if (typeof each !== 'object' || each === null) return [];
    const { id, text, maybe_sent } = each as Record<string, unknown>;
    if (typeof id !== 'string' || typeof text !== 'string') return [];
    return [maybe_sent === true ? { id, text, maybeSent: true as const } : { id, text }];
  });
}

export function lastTurnFrom(value: unknown): LastTurn | null {
  return typeof value === 'string' && LAST_TURNS.includes(value) ? (value as LastTurn) : null;
}

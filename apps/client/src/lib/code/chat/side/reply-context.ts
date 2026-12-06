import type { LiveEntry } from '$lib/agent-threads/live/timeline';
import { boundedExcerpt } from '../../composer/context/context';
import { folded, turnsOf, type Turn } from '../../timeline/turns';

export const MAX_QUOTE_TITLE_CHARS = 200;

export interface CompletedReply {
  readonly source: string;
  readonly key: string;
  readonly text: string;
}

export function completedReply(turn: Turn): CompletedReply | null {
  const reply = completedAnswer(turn);
  return reply !== null && boundedExcerpt(reply.text) ? reply : null;
}

function completedAnswer(turn: Turn): CompletedReply | null {
  if (turn.running || turn.stopped || turn.ended === null || turn.sourceTurn === undefined) return null;
  const reply = folded(turn).answer;
  if (reply?.kind !== 'reply' || reply.streaming) return null;
  return { source: turn.sourceTurn, key: reply.key, text: reply.text };
}

export function residentReplies(entries: readonly LiveEntry[]): ReadonlyMap<string, CompletedReply> {
  const resident = new Map<string, CompletedReply>();
  for (const turn of turnsOf(entries, { streaming: '', asks: [], working: false })) {
    const reply = completedAnswer(turn);
    if (reply !== null) resident.set(reply.key, reply);
  }
  return resident;
}

export function sameReply(expected: CompletedReply, current: CompletedReply | undefined): boolean {
  return current !== undefined && expected.key === current.key && expected.source === current.source && expected.text === current.text;
}

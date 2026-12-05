import type { LiveEntry } from '$lib/agent-threads/live/timeline';
import { folded, turnsOf, type Turn } from '../../timeline/turns';

const MAX_REPLY_CHARS = 4000;
export const MAX_QUOTE_TITLE_CHARS = 200;

export interface CompletedReply {
  readonly source: string;
  readonly key: string;
  readonly text: string;
}

export function completedReply(turn: Turn): CompletedReply | null {
  if (turn.running || turn.stopped || turn.ended === null || turn.sourceTurn === undefined) return null;
  const reply = folded(turn).answer;
  if (reply?.kind !== 'reply' || reply.streaming || reply.text.length > MAX_REPLY_CHARS || reply.text.trim() === '') return null;
  return { source: turn.sourceTurn, key: reply.key, text: reply.text };
}

export function residentReplies(entries: readonly LiveEntry[]): ReadonlyMap<string, CompletedReply> {
  const resident = new Map<string, CompletedReply>();
  for (const turn of turnsOf(entries, { streaming: '', asks: [], working: false })) {
    const reply = completedReply(turn);
    if (reply !== null) resident.set(reply.key, reply);
  }
  return resident;
}

export function sameReply(expected: CompletedReply, current: CompletedReply | undefined): boolean {
  return current !== undefined && expected.key === current.key && expected.source === current.source && expected.text === current.text;
}

export function draftReply(title: string, text: string): string {
  const fence = '`'.repeat(Math.max(2, ...Array.from(text.matchAll(/`+/g), ([ticks]) => ticks.length)) + 1);
  return `Reply from Side Chat ${JSON.stringify(title)}\n${fence}\n${text}\n${fence}`;
}

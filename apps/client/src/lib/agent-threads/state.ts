import type { ThreadRow } from './thread';

/** A reading of the session file, not a report of the program: a file does not say that a tool call waits for an approval (THR-055 to THR-057). */
export type ThreadState =
  /** A program that the runner drives asks the person: an approval or a question waits (THR-030). */
  | 'asks'
  | 'may_wait'
  | 'your_turn'
  /** A program that the runner starts has not given its first answer yet (TH97). */
  | 'starting'
  | 'working'
  | 'done'
  | 'stopped'
  | 'idle';

export const WORKING_MS = 2 * 60_000;
export const QUIET_TOOL_MS = 60_000;
export const NEEDS_YOU_MS = 24 * 60 * 60_000;

export type Seen = ReadonlyMap<string, Date>;

function seenSince(row: ThreadRow, seen: Seen): boolean {
  const at = seen.get(row.id);
  return at !== undefined && row.last !== null && at.getTime() >= row.last.getTime();
}

export function threadState(row: ThreadRow, now: Date, seen: Seen): ThreadState {
  const age = row.last === null ? Number.POSITIVE_INFINITY : now.getTime() - row.last.getTime();
  const fresh = age < NEEDS_YOU_MS && !seenSince(row, seen);
  switch (row.tail) {
    case 'asks':
      return 'asks';
    case 'starting':
      return 'starting';
    case 'running':
      return 'working';
    case 'turn_ended':
      return fresh ? 'your_turn' : 'done';
    case 'stopped':
      return 'stopped';
    case 'open_tool':
      if (age < QUIET_TOOL_MS) return 'working';
      return fresh ? 'may_wait' : 'idle';
    case 'open':
      return age < WORKING_MS ? 'working' : 'idle';
    case 'nothing':
      return 'idle';
  }
}

export function needsYou(state: ThreadState): boolean {
  return state === 'asks' || state === 'may_wait' || state === 'your_turn';
}

/** How many threads need the person (THR-057). */
export function needsYouCount(rows: readonly ThreadRow[], now: Date, seen: Seen): number {
  return rows.filter((row) => needsYou(threadState(row, now, seen))).length;
}

const SEEN_KEY = 'anima.threads.seen';
const SEEN_LIMIT = 500;

export function storedSeen(storage: Pick<Storage, 'getItem'>): Seen {
  try {
    const parsed: unknown = JSON.parse(storage.getItem(SEEN_KEY) ?? '{}');
    if (typeof parsed !== 'object' || parsed === null) return new Map();
    const pairs = Object.entries(parsed).flatMap(([id, at]) => {
      const time = typeof at === 'string' ? new Date(at) : null;
      return time !== null && !Number.isNaN(time.getTime()) ? [[id, time] as const] : [];
    });
    return new Map(pairs);
  } catch {
    return new Map();
  }
}

export function markSeen(storage: Pick<Storage, 'setItem'> | null, seen: Seen, id: string, now: Date): Seen {
  const next = [...seen.entries(), [id, now] as const].sort((a, b) => b[1].getTime() - a[1].getTime());
  const kept = new Map(next.reverse().slice(-SEEN_LIMIT));
  try {
    storage?.setItem(SEEN_KEY, JSON.stringify(Object.fromEntries([...kept].map(([key, at]) => [key, at.toISOString()]))));
  } catch {
    // A full or closed store only means that the mark is not kept after a restart.
  }
  return kept;
}

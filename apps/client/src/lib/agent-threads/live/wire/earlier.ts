import type { Update } from '../run';

export interface EarlierAction {
  readonly call: 'earlier';
  readonly thread: string;
  readonly before: number;
  readonly most: number;
}

export interface EarlierPage {
  readonly outcome: 'earlier';
  readonly range: { readonly thread: string; readonly first: number; readonly last: number; readonly count: number } | null;
  readonly updates: readonly Update[];
}

export const EARLIER_PAGE_SIZE = 100;

function envelope(value: unknown): { thread: string; seq: number } | null {
  if (typeof value !== 'object' || value === null || !('thread' in value) || !('seq' in value)) return null;
  const { thread, seq } = value;
  return typeof thread === 'string' && thread !== '' && typeof seq === 'number' && Number.isSafeInteger(seq) && seq > 0 ? { thread, seq } : null;
}

/** TH106 returns raw updates in order. Valid events that this client does not draw still advance the cursor. */
export function earlierFrom(raw: unknown, updateFrom: (value: unknown) => Update | null): EarlierPage | null {
  if (!Array.isArray(raw) || raw.length > EARLIER_PAGE_SIZE) return null;
  if (raw.length === 0) return { outcome: 'earlier', range: null, updates: [] };
  const first = envelope(raw[0]);
  if (first === null) return null;
  let last = 0;
  const updates: Update[] = [];
  for (const frame of raw as unknown[]) {
    const found = envelope(frame);
    if (found === null || found.thread !== first.thread || found.seq <= last) return null;
    last = found.seq;
    const update = updateFrom(frame);
    if (update !== null) updates.push(update);
  }
  return { outcome: 'earlier', range: { thread: first.thread, first: first.seq, last, count: raw.length }, updates };
}

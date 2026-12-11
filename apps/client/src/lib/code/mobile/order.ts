/**
 * The order of the Code tab on a phone (Code v6, TH185): the threads that need the person under their heading, the other
 * active threads, then the shelves at the foot in the order of the desktop inbox. The hub keeps no marks of a thread, so
 * the runner's rule of the shelves runs with none: a quiet thread settles as it does on the desktop. Pure: the summaries
 * and the time go in; the parts come out.
 */
import { NO_MARKS, shelfOf } from '$lib/agent-threads/listing/shelf';
import { SHELF_ORDER, type ShelfKey } from '../inbox/inbox';
import type { ThreadSummary } from './api';

export interface PhoneParts {
  readonly needing: readonly ThreadSummary[];
  readonly active: readonly ThreadSummary[];
  readonly working: readonly ThreadSummary[];
  readonly settled: readonly ThreadSummary[];
  readonly snoozed: readonly ThreadSummary[];
}

function running(state: string): boolean {
  return state === 'working' || state === 'starting';
}

function newestFirst(a: ThreadSummary, b: ThreadSummary): number {
  return Date.parse(b.activityAt) - Date.parse(a.activityAt);
}

/** The part of one summary: a shelf by the runner's rule, else Working, Needs you or the other active threads. */
function partOf(thread: ThreadSummary, now: Date): keyof PhoneParts {
  const last = new Date(thread.activityAt);
  const working = running(thread.state);
  const asked = thread.state === 'needs_you' ? last : null;
  const { shelf } = shelfOf({ pinned: false, archived: false, marks: NO_MARKS }, { prompted: last, last, working, asked }, now);
  if (shelf !== 'active') return shelf;
  if (working) return 'working';
  return asked === null ? 'active' : 'needing';
}

/** The summaries in the parts of the Code tab, each part newest first. */
export function phoneParts(threads: readonly ThreadSummary[], now: Date): PhoneParts {
  const parts: Record<keyof PhoneParts, ThreadSummary[]> = { needing: [], active: [], working: [], settled: [], snoozed: [] };
  for (const thread of threads) parts[partOf(thread, now)].push(thread);
  for (const part of Object.values(parts)) part.sort(newestFirst);
  return parts;
}

/** The shelves of the dock, in the desktop's order: Settled always, Working and Snoozed when they hold a thread. */
export function dockShelves(parts: PhoneParts): readonly ShelfKey[] {
  return SHELF_ORDER.filter((key) => key === 'settled' || parts[key].length > 0);
}

export function unnamed(title: string): boolean {
  return !title.trim() || title.trim() === 'Untitled thread';
}

function foldable(thread: ThreadSummary): boolean {
  return thread.state === 'stopped' && !thread.question && unnamed(thread.title);
}

/** Fold consecutive stopped imports only when their visible context and minute coincide. */
export function sessionGroups(threads: readonly ThreadSummary[]) {
  const groups: { first: ThreadSummary; items: ThreadSummary[] }[] = [];
  for (const thread of threads) {
    const group = groups.at(-1);
    const first = group?.first;
    if (group && first && foldable(thread) && foldable(first)
      && thread.deviceId === first.deviceId && thread.onHub === first.onHub
      && thread.program === first.program && thread.repository === first.repository
      && Math.floor(Date.parse(thread.activityAt) / 60000) === Math.floor(Date.parse(first.activityAt) / 60000)) {
      group.items.push(thread);
    } else groups.push({ first: thread, items: [thread] });
  }
  return groups;
}

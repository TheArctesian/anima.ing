/**
 * The order of the Code tab on a phone (Code v6, TH185): the threads that need the person under their heading, the
 * pinned and the other active threads, then the shelves at the foot in the order of the desktop inbox. The shelves take
 * the runner's rule with the marks the hub keeps, so a thread is on the same shelf on each device; an older hub keeps
 * none, and then a thread settles only when it is quiet. Pure: the summaries and the time go in; the parts come out.
 */
import { shelfOf, type Shelf } from '$lib/agent-threads/listing/shelf';
import { SHELF_ORDER, type ShelfKey } from '../inbox/inbox';
import type { ThreadSummary } from './api';
import { marksOf } from '$lib/agent-threads/hub/marks.svelte';

export interface PhoneParts {
  readonly needing: readonly ThreadSummary[];
  readonly pinned: readonly ThreadSummary[];
  readonly active: readonly ThreadSummary[];
  readonly working: readonly ThreadSummary[];
  readonly settled: readonly ThreadSummary[];
  readonly snoozed: readonly ThreadSummary[];
}

const NO_PINS: ReadonlySet<string> = new Set();

function running(state: string): boolean {
  return state === 'working' || state === 'starting';
}

/** The shelf of a thread by the runner's rule. */
export function threadShelf(thread: ThreadSummary, now: Date, pinned = false): Shelf {
  const last = new Date(thread.activityAt);
  const activity = {
    prompted: thread.promptedAt === undefined ? last : new Date(thread.promptedAt),
    last,
    working: running(thread.state),
    asked: thread.state === 'needs_you' ? last : null,
  };
  return shelfOf({ pinned, archived: false, marks: marksOf(thread) }, activity, now);
}

interface Placed {
  readonly thread: ThreadSummary;
  readonly part: keyof PhoneParts;
  /** The place in its part, the lowest first: the nearest wake in Snoozed, else the newest. */
  readonly rank: number;
}

function placed(thread: ThreadSummary, now: Date, pinned: boolean): Placed {
  const shelf = threadShelf(thread, now, pinned);
  if (shelf.shelf === 'snoozed') return { thread, part: 'snoozed', rank: shelf.until.getTime() };
  if (shelf.shelf === 'settled') return { thread, part: 'settled', rank: -shelf.since.getTime() };
  const rank = -Date.parse(thread.activityAt);
  if (thread.state === 'needs_you') return { thread, part: 'needing', rank };
  if (pinned) return { thread, part: 'pinned', rank };
  return { thread, part: running(thread.state) ? 'working' : 'active', rank };
}

/** The summaries in the parts of the Code tab, each part in its order. */
export function phoneParts(threads: readonly ThreadSummary[], now: Date, pins: ReadonlySet<string> = NO_PINS): PhoneParts {
  const all = threads.map((thread) => placed(thread, now, pins.has(thread.id))).sort((a, b) => a.rank - b.rank);
  const of = (part: keyof PhoneParts): ThreadSummary[] => all.filter((each) => each.part === part).map((each) => each.thread);
  return { needing: of('needing'), pinned: of('pinned'), active: of('active'), working: of('working'), settled: of('settled'), snoozed: of('snoozed') };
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

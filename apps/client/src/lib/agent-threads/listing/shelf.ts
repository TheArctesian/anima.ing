/** The same rule as `Listing::shelf` of the runner (`crates/agent-threads/src/control/shelf.rs`), with the same test cases (TH61). */

const HOUR_MS = 60 * 60 * 1000;

/** A thread with no work and no prompt for this time settles by itself (T3 Code's default). */
export const SETTLE_AFTER_MS = 7 * 24 * HOUR_MS;

export const MOST_SNOOZE_MS = 30 * 24 * HOUR_MS;

export interface Marks {
  readonly settledAt: Date | null;
  readonly unsettledAt: Date | null;
  readonly snoozedAt: Date | null;
  readonly snoozedUntil: Date | null;
  readonly wokeAt: Date | null;
}

export const NO_MARKS: Marks = { settledAt: null, unsettledAt: null, snoozedAt: null, snoozedUntil: null, wokeAt: null };

/** A change of the marks of one thread. */
export type MarkChange =
  | { readonly change: 'settle'; readonly on: boolean }
  | { readonly change: 'snooze'; readonly until: Date }
  | { readonly change: 'wake' };

/** The marks as the runner will keep them after `change` (`control/shelf.rs`), so a row moves at once; the same object when nothing changes. */
export function remarked(marks: Marks, change: MarkChange, now: Date): Marks {
  switch (change.change) {
    case 'settle':
      if (change.on) return { ...marks, settledAt: now, snoozedAt: null, snoozedUntil: null, wokeAt: null };
      return { ...marks, settledAt: null, unsettledAt: now };
    case 'snooze':
      return { ...marks, settledAt: null, wokeAt: null, snoozedAt: now, snoozedUntil: change.until };
    case 'wake':
      return marks.snoozedUntil === null ? marks : { ...marks, snoozedAt: null, snoozedUntil: null, wokeAt: now };
  }
}

export interface Activity {
  /** The newest prompt of the person, or the start of the thread. */
  readonly prompted: Date;
  readonly last: Date;
  readonly working: boolean;
  readonly asked: Date | null;
}

export type Shelf =
  | { readonly shelf: 'active' }
  | { readonly shelf: 'snoozed'; readonly until: Date }
  | { readonly shelf: 'settled'; readonly since: Date; readonly auto: boolean };

function dateOf(value: unknown): Date | null {
  if (typeof value !== 'string') return null;
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? null : date;
}

/** The marks of one listing as the runner writes them (`settled_at` and the rest). */
export function marksFrom(fields: Readonly<Record<string, unknown>>): Marks {
  return {
    settledAt: dateOf(fields.settled_at),
    unsettledAt: dateOf(fields.unsettled_at),
    snoozedAt: dateOf(fields.snoozed_at),
    snoozedUntil: dateOf(fields.snoozed_until),
    wokeAt: dateOf(fields.woke_at),
  };
}

/** The person prompted the thread after `mark`, or a request from after it waits for them. */
function callsSince(activity: Activity, mark: Date): boolean {
  return activity.prompted > mark || (activity.asked !== null && activity.asked > mark);
}

function snoozedUntil(marks: Marks, activity: Activity, now: Date): Date | null {
  const { snoozedUntil: until, snoozedAt: from } = marks;
  if (until === null || from === null || until <= now) return null;
  return callsSince(activity, from) ? null : until;
}

function quietSince(marks: Marks, activity: Activity, now: Date): Date {
  const ranOut = marks.snoozedUntil !== null && marks.snoozedUntil <= now ? marks.snoozedUntil : null;
  const times = [activity.last, activity.prompted, marks.unsettledAt, marks.wokeAt, ranOut].filter((time) => time !== null);
  return new Date(Math.max(...times.map((time) => time.getTime())));
}

export function shelfOf(listing: { readonly pinned: boolean; readonly archived: boolean; readonly marks: Marks }, activity: Activity, now: Date): Shelf {
  const { marks } = listing;
  if (marks.settledAt !== null && !callsSince(activity, marks.settledAt)) return { shelf: 'settled', since: marks.settledAt, auto: false };
  const until = snoozedUntil(marks, activity, now);
  if (until !== null) return { shelf: 'snoozed', until };
  const holds = listing.pinned || listing.archived || activity.working || activity.asked !== null;
  const since = quietSince(marks, activity, now);
  if (!holds && now.getTime() - since.getTime() >= SETTLE_AFTER_MS) return { shelf: 'settled', since, auto: true };
  return { shelf: 'active' };
}

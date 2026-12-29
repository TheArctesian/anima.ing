/* eslint-disable svelte/prefer-svelte-reactivity -- the maps and times here are raw: each change puts a new one in place */
import type { HubResult } from '$lib/hub/hub';
import { NO_MARKS, remarked, type MarkChange, type Marks } from '$lib/agent-threads/listing/shelf';
import type { ThreadSummary } from './api';

const timeOf = (at: string | null | undefined): Date | null => (at == null ? null : new Date(at));
const written = (at: Date | null): string | null => at?.toISOString() ?? null;

/** Whether the hub keeps settle and snooze for `thread`; an older hub keeps none. */
export function keepsMarks(thread: ThreadSummary): boolean {
  return thread.marks != null;
}

/** The marks the hub keeps for `thread`; none from an older hub. */
export function marksOf({ marks }: ThreadSummary): Marks {
  if (marks == null) return NO_MARKS;
  return {
    settledAt: timeOf(marks.settledAt), unsettledAt: timeOf(marks.unsettledAt),
    snoozedAt: timeOf(marks.snoozedAt), snoozedUntil: timeOf(marks.snoozedUntil), wokeAt: timeOf(marks.wokeAt),
  };
}

function withMarks(thread: ThreadSummary, marks: Marks): ThreadSummary {
  return { ...thread, marks: {
    settledAt: written(marks.settledAt), unsettledAt: written(marks.unsettledAt),
    snoozedAt: written(marks.snoozedAt), snoozedUntil: written(marks.snoozedUntil), wokeAt: written(marks.wokeAt),
  } };
}

interface Held {
  /** What the person asked for, until the hub answers. */
  readonly asked: Marks | null;
  /** What the hub answered, until a read that began after the answer. */
  readonly kept: { readonly marks: Marks; readonly at: number } | null;
}

const NOTHING: Held = { asked: null, kept: null };

/**
 * Settle and snooze of the threads of the hub, at once in the list (TH61): a change shows before the hub answers, a
 * refusal puts the thread back, and a list read before the answer does not undo it.
 */
export class ThreadMarks {
  #held = $state.raw<ReadonlyMap<string, Held>>(new Map());
  readonly #sent = new Map<string, Promise<unknown>>();
  #clock = 0;

  constructor(
    private readonly send: (thread: string, change: MarkChange) => Promise<HubResult<ThreadSummary>>,
    private readonly now: () => Date = () => new Date(),
  ) {}

  /** `thread` with the change the person made last. */
  shown(thread: ThreadSummary): ThreadSummary {
    const held = this.#held.get(thread.id);
    const marks = held?.asked ?? held?.kept?.marks;
    return marks === undefined ? thread : withMarks(thread, marks);
  }

  /** A read of the hub starts; give its number to `finished` when its rows are in the list. */
  begun(): number {
    this.#clock += 1;
    return this.#clock;
  }

  /** The rows of a read are in the list. The threads of `unread` were not in it: their changes stay. */
  finished(read: number, unread: ReadonlySet<string> = new Set()): void {
    const old = (id: string, { kept }: Held): boolean => kept !== null && kept.at < read && !unread.has(id);
    const held = [...this.#held].map(([id, each]) => [id, old(id, each) ? { ...each, kept: null } : each] as const);
    this.#held = new Map(held.filter(([, each]) => each.asked !== null || each.kept !== null));
  }

  /** Changes the marks of `thread`; the words of a refusal, or `null`. The changes of one thread go out in order. */
  async change(thread: ThreadSummary, change: MarkChange): Promise<string | null> {
    const { id } = thread;
    const asked = remarked(marksOf(this.shown(thread)), change, this.now());
    this.#hold(id, { ...this.#of(id), asked });
    const sent = (this.#sent.get(id) ?? Promise.resolve()).then(() => this.send(id, change));
    this.#sent.set(id, sent);
    const result = await sent;
    const { asked: newest, kept } = this.#of(id);
    this.#hold(id, {
      asked: newest === asked ? null : newest,
      kept: result.ok ? { marks: marksOf(result.value), at: this.begun() } : kept,
    });
    return result.ok ? null : result.error.message;
  }

  #of(id: string): Held {
    return this.#held.get(id) ?? NOTHING;
  }

  #hold(id: string, held: Held): void {
    this.#held = new Map([...this.#held, [id, held]]);
  }
}

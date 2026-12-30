import type { CallResult } from '../live.svelte';
import type { Update } from '../run';
import { applied, begun, ENTRY_LIMIT, type LiveEntry, type LiveThread } from '../timeline';
import { EARLIER_PAGE_SIZE, type EarlierAction, type EarlierPage } from '../wire/earlier';

const MAX_HISTORY_TEXT = 2 * 1024 * 1024;
const FAILED = 'The thread runner could not load earlier turns.';

function canShow(update: Update): boolean {
  const change = update.change;
  return change.change === 'prompt' || (change.change === 'said' && change.event.kind !== 'text_delta');
}

/** A private replay can join tool calls and outputs spanning pages without changing current requests or stream state. */
function historyOf(thread: LiveThread, updates: readonly Update[]): readonly LiveEntry[] {
  const at = thread.row.started;
  // TH106 carries update sequence but no timestamps. The replay clock never reaches the displayed rows.
  return updates.reduce((replay, update) => applied(replay, update, at), begun(thread.row, at))
    .entries.map((entry) => ({ ...entry, at: null }));
}

/** Runner history belongs to one selected local thread. Dispose it when leaving that selection. */
export class LocalHistory {
  entries = $state.raw<readonly LiveEntry[]>([]);
  pending = $state(false);
  problem = $state<string | null>(null);
  exhausted = $state(false);
  limited = $state(false);

  #disposed = false;
  #before = $state<number | null>(null);
  #updates: readonly Update[] = [];
  #text = 0;
  #seen = 0;

  constructor(
    private readonly thread: string,
    private readonly call: (action: EarlierAction) => Promise<CallResult>,
  ) {}

  #cursor(thread: LiveThread): number {
    return this.#before ?? thread.entries[0]?.seq ?? thread.firstSeq ?? 0;
  }

  canLoad(thread: LiveThread): boolean {
    return !this.#disposed && this.thread === thread.row.id && !this.exhausted && !this.limited && this.#cursor(thread) > 1;
  }

  dispose(): void {
    this.#disposed = true;
  }

  async load(thread: LiveThread, beforeAppend?: () => void): Promise<void> {
    if (this.pending || !this.canLoad(thread)) return;
    const before = this.#cursor(thread);
    this.pending = true;
    this.problem = null;
    try {
      const result = await this.call({ call: 'earlier', thread: this.thread, before, most: EARLIER_PAGE_SIZE });
      if (this.#disposed) return;
      if (!result.ok) this.problem = result.words;
      else if (result.outcome.outcome === 'earlier') this.#take(thread, before, result.outcome, beforeAppend);
      else this.problem = FAILED;
    } catch {
      if (!this.#disposed) this.problem = FAILED;
    } finally {
      this.pending = false;
    }
  }

  #take(thread: LiveThread, before: number, page: EarlierPage, beforeAppend: (() => void) | undefined): void {
    const { range } = page;
    if (range === null) {
      beforeAppend?.();
      this.exhausted = true;
      return;
    }
    if (range.thread !== this.thread || range.last >= before) {
      this.problem = FAILED;
      return;
    }
    const updates = page.updates.filter(canShow);
    const text = updates.reduce((count, update) => count + JSON.stringify(update).length, this.#text);
    const seen = this.#seen + range.count;
    if (text > MAX_HISTORY_TEXT || seen > ENTRY_LIMIT) {
      this.limited = true;
      return;
    }
    this.#updates = [...updates, ...this.#updates];
    this.#text = text;
    this.#seen = seen;
    this.#before = range.first;
    this.exhausted = range.first === 1;
    if (updates.length > 0) {
      const entries = historyOf(thread, this.#updates);
      if (entries.length > this.entries.length) beforeAppend?.();
      this.entries = entries;
    }
  }
}

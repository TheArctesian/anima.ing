import { rowChecksDelay, type LinkedPullRequest } from '$lib/projects/work/linked-pull-request';

type Attempt =
  | { readonly kind: 'ready'; readonly request: LinkedPullRequest }
  | { readonly kind: 'unlinked' | 'failed' };

interface Result {
  readonly attempt: Attempt;
  readonly at: number;
  readonly failures: number;
}

interface Row {
  readonly scope: string;
  pending?: Promise<Result>;
  last?: Result;
}

export interface BadgeReading {
  readonly request: LinkedPullRequest | null;
  readonly again: number | null;
}

/** A row retains its polling deadline across focus and viewport changes. */
export class BadgePoll {
  readonly #rows = new Map<string, Row>();

  clear(thread: string): void {
    this.#rows.delete(thread);
  }

  async read(thread: string, scope: string, open: boolean, ask: () => Promise<Attempt>): Promise<BadgeReading> {
    const previous = this.#rows.get(thread);
    const row: Row = previous?.scope === scope ? previous : { scope };
    this.#rows.set(thread, row);
    if (row.pending !== undefined) return reading(await row.pending, open);
    const last = row.last;
    if (last !== undefined && Date.now() < last.at + rowChecksDelay(open, last.failures)) return reading(last, open);
    row.pending = ask().catch((): Attempt => ({ kind: 'failed' })).then((attempt) => ({
      attempt,
      at: Date.now(),
      failures: attempt.kind === 'failed' ? (last?.failures ?? 0) + 1 : 0,
    })).finally(() => { delete row.pending; });
    const result = await row.pending;
    row.last = result;
    return reading(result, open);
  }
}

function reading(result: Result, open: boolean): BadgeReading {
  return {
    request: result.attempt.kind === 'ready' ? result.attempt.request : null,
    again: result.attempt.kind === 'unlinked' ? null : Math.max(0, result.at + rowChecksDelay(open, result.failures) - Date.now()),
  };
}

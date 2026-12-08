import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
import { narrowed } from '$lib/agent-threads/thread';
import type { InboxEngine } from './engine';
import { arranged, inOrder, inProjects, projectsOf, shownRows, type Arranging, type InboxRow, type ShelfKey } from './inbox';
import { grouped } from './lineage/grouped';
import { forestOf } from './lineage/forest';
import { kept, NO_SELECTION, type Selection } from './selection';

const NO_PROJECTS: ReadonlySet<string | null> = new Set();
const SHELVES: readonly ShelfKey[] = ['working', 'snoozed', 'settled'];

function shelfKey(key: ShelfKey): string {
  return `anima.code.shelf.${key}`;
}

/** The shelves the person opened on this device; all start folded (02 section 5.4). Storage that refuses folds them. */
function storedShelves(storage: Pick<Storage, 'getItem'> | null): ReadonlySet<ShelfKey> {
  try {
    return new Set(SHELVES.filter((key) => storage?.getItem(shelfKey(key)) === 'true'));
  } catch {
    return new Set();
  }
}

/**
 * What the inbox shows of the threads of the store: the search, the project filter, the open shelves and the
 * selection, and from them the parts and the order of the list. The page reads `order` for its keys.
 */
export class InboxView {
  search = $state('');
  projects = $state(NO_PROJECTS);
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole at each change, never changed in place
  shelves = $state<ReadonlySet<ShelfKey>>(new Set());
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole after a disclosure changes
  #collapsedThreads = $state.raw<ReadonlySet<string>>(new Set());
  #selection = $state<Selection>(NO_SELECTION);
  #settling = $state(false);

  constructor(
    private readonly store: ThreadsStore,
    readonly engine: InboxEngine,
    private readonly storage: Pick<Storage, 'getItem' | 'setItem'> | null = null,
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the clock: read once at each read of the list
    private readonly now: () => Date = () => new Date(),
  ) {
    this.shelves = storedShelves(storage);
  }

  /** The time of the last read of the list: the states and ages are of this time. */
  readonly moment = $derived.by(() => {
    void this.store.allRows;
    return this.now();
  });

  readonly rows = $derived.by(() => this.store.listedRows ?? []);
  /** The newest prompt of each thread the runner drives: a prompt after a settle takes the thread back (TH61). */
  readonly prompted = $derived.by(() => {
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a lookup built and read in this derivation only
    const prompts = new Map<string, Date>();
    for (const [id, thread] of this.store.live?.threads ?? []) {
      const at = thread.entries.findLast((entry) => entry.kind === 'prompt')?.at;
      if (at != null) prompts.set(id, at);
    }
    return prompts;
  });
  readonly codeRows = $derived.by(() => shownRows(this.rows, this.engine.started));
  readonly shown = $derived(this.codeRows);
  readonly allProjects = $derived(projectsOf(this.shown));
  readonly parts = $derived.by(() => arranged(inProjects(this.shown, this.projects), this.#arranging(this.moment)));

  attentionCandidates(): readonly InboxRow[] {
    const { pinned, active } = arranged(this.codeRows, this.#arranging(this.now()));
    return [...pinned, ...active];
  }

  canSettleCompleted(id: string | null): boolean {
    if (id === null || !this.engine.ready || this.#settling) return false;
    const item = this.attentionCandidates().find(({ row }) => row.id === id);
    return item?.state === 'done' || item?.state === 'your_turn';
  }

  async settleCompleted(id: string): Promise<string | null> {
    if (!this.canSettleCompleted(id)) return 'Finish the current Code chat before settling it.';
    this.#settling = true;
    try {
      const result = await this.engine.change(id, { change: 'settle', on: true });
      if (!result.ok) return result.words;
      const confirmed = result.outcome.outcome === 'listings'
        && result.outcome.listings.some(({ thread, marks }) => thread === id && marks.settledAt !== null);
      return confirmed ? null : 'The runner did not confirm that this chat was settled.';
    } finally {
      this.#settling = false;
    }
  }

  #arranging(now: Date): Arranging {
    return { now, seen: this.store.seen, marks: this.engine.marks, started: this.engine.started, prompted: this.prompted };
  }

  readonly forest = $derived.by(() => forestOf(this.parts, this.store.live?.threads));

  readonly branches = $derived(grouped(this.parts, this.forest, this.#collapsedThreads));

  toggleBranch(id: string): void {
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole after a disclosure changes
    const closed = new Set(this.#collapsedThreads);
    if (closed.has(id)) closed.delete(id);
    else closed.add(id);
    this.#collapsedThreads = closed;
  }

  /** The rows in the order of the list; a search shows its hits in place of the list (02 section 5.10). */
  readonly order = $derived.by((): readonly InboxRow[] => {
    if (this.search.trim() === '') return inOrder(this.branches, this.shelves);
    const all = [...this.parts.pinned, ...this.parts.active, ...this.parts.working, ...this.parts.snoozed, ...this.parts.settled];
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a lookup built and read in this derivation only
    const hits = new Set(narrowed(all.map((item) => item.row), null, this.search).map((row) => row.id));
    return all.filter((item) => hits.has(item.row.id));
  });

  /** The selection, without the rows that left the list. */
  get selection(): Selection {
    return kept(this.#selection, this.order.map((item) => item.row.id));
  }

  set selection(next: Selection) {
    this.#selection = next;
  }

  /** The row of `id` wherever it is, on a folded shelf too; none when the filter or the list leaves it out. */
  itemOf(id: string): InboxRow | undefined {
    const { pinned, active, working, snoozed, settled } = this.parts;
    return [...pinned, ...active, ...working, ...snoozed, ...settled].find((item) => item.row.id === id);
  }

  /** Whether `id` is in Settled or Snoozed, for its menu. */
  shelfOf(id: string): 'list' | 'snoozed' | 'settled' {
    if (this.parts.snoozed.some((item) => item.row.id === id)) return 'snoozed';
    if (this.parts.settled.some((item) => item.row.id === id)) return 'settled';
    return 'list';
  }

  toggleShelf(key: ShelfKey): void {
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- built here, then set whole as the new state
    const next = new Set(this.shelves);
    const open = !next.has(key);
    if (open) next.add(key);
    else next.delete(key);
    this.shelves = next;
    try {
      this.storage?.setItem(shelfKey(key), String(open));
    } catch {
      // The shelf still opens; only the next start forgets it.
    }
  }

}

import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { Seen } from '$lib/agent-threads/state';
import { promptedAt } from '$lib/agent-threads/live/timeline';
import { narrowed } from '$lib/agent-threads/thread';
import type { Able } from './actions';
import type { InboxEngine, MarkDoor } from './engine';
import { arranged, inOrder, inProjects, projectsOf, shownRows, SHELF_ORDER, type Arranging, type InboxRow, type ShelfKey } from './inbox';
import { grouped } from './lineage/grouped';
import { forestOf } from './lineage/forest';
import { byNode, sectionRows } from './nodes/group';
import { mixedIn, isRemote, remoteInProjects, remoteParts } from './nodes/remote';
import { NodesState } from './nodes/remote.svelte';
import { kept, NO_SELECTION, type Selection } from './selection';

const NO_PROJECTS: ReadonlySet<string | null> = new Set();

function shelfKey(key: ShelfKey): string {
  return `anima.code.shelf.${key}`;
}

const GROUPING_KEY = 'anima.code.group-by-node';

/** Whether the person grouped the list by node on this device (TH183). Storage that refuses leaves the list mixed. */
function storedGrouping(storage: Pick<Storage, 'getItem'> | null): boolean {
  try {
    return storage?.getItem(GROUPING_KEY) === 'true';
  } catch {
    return false;
  }
}

/** The shelves the person opened on this device; all start folded (02 section 5.4). Storage that refuses folds them. */
function storedShelves(storage: Pick<Storage, 'getItem'> | null): ReadonlySet<ShelfKey> {
  try {
    return new Set(SHELF_ORDER.filter((key) => storage?.getItem(shelfKey(key)) === 'true'));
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
  /** The other nodes: their threads mix into the list, or group by node (TH183). */
  readonly nodes = new NodesState();
  /** The list is grouped by node, this computer first; the default mixes the threads of all nodes. */
  groupedByNode = $state(false);
  /** The thread of another node that is open. */
  #remote = $state<string | null>(null);

  constructor(
    private readonly store: ThreadsStore,
    readonly engine: InboxEngine,
    private readonly storage: Pick<Storage, 'getItem' | 'setItem'> | null = null,
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the clock: read once at each read of the list
    private readonly now: () => Date = () => new Date(),
  ) {
    this.shelves = storedShelves(storage);
    this.groupedByNode = storedGrouping(storage);
  }

  /** The time of the last read of the list: the states and ages are of this time. */
  readonly moment = $derived.by(() => {
    void this.store.allRows;
    void this.nodes.summaries;
    return this.now();
  });

  readonly rows = $derived.by(() => this.store.listedRows ?? []);
  /** The newest prompt of each thread the runner drives: a prompt after a settle takes the thread back (TH61). */
  readonly prompted = $derived.by(() => {
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a lookup built and read in this derivation only
    const prompts = new Map<string, Date>();
    for (const [id, thread] of this.store.live?.threads ?? []) {
      const at = promptedAt(thread);
      if (at !== null) prompts.set(id, at);
    }
    return prompts;
  });
  readonly codeRows = $derived.by(() => shownRows(this.rows, this.engine.started));
  readonly shown = $derived(this.codeRows);
  readonly allProjects = $derived(projectsOf(this.shown));
  readonly parts = $derived.by(() => {
    const local = arranged(inProjects(this.shown, this.projects), this.#arranging(this.moment));
    if (!this.nodes.reading) return local;
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a lookup built and read in this derivation only
    const mine = new Set(this.rows.map((row) => row.id));
    const others = remoteInProjects(remoteParts(
      { summaries: this.nodes.summaries, nodes: this.nodes.nodes, here: this.nodes.hereId, localIds: mine },
      { now: this.moment, seen: this.#seenNow },
    ), this.projects);
    return mixedIn(local, others, this.nodes.hereTag);
  });

  /** What the person has seen: the open thread of another node is in front of them. */
  readonly #seenNow = $derived.by((): Seen => {
    const open = this.remoteOpen;
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- made whole at each change, never changed in place
    return open === null ? this.store.seen : new Map([...this.store.seen, [open, this.moment]]);
  });

  /** Settles, snoozes or wakes a thread: the hub does it for a thread of another node, the runner for one of this computer. */
  readonly marking: MarkDoor = {
    change: (id, change) => {
      const item = this.itemOf(id);
      return item !== undefined && isRemote(item) ? this.nodes.change(id, change) : this.engine.change(id, change);
    },
  };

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

  /** The thread of another node that is open; `null` as soon as a thread of this computer is open. */
  get remoteOpen(): string | null {
    return this.store.chosen === null ? this.#remote : null;
  }

  /** Name the read-only transcript without exposing the editable local breadcrumb. */
  get remoteTitle(): string | undefined {
    const id = this.remoteOpen;
    if (id === null) return undefined;
    return this.nodes.summaries.find((summary) => summary.id === id)?.title?.trim() || 'Remote thread';
  }

  toggleGrouping(): void {
    this.groupedByNode = !this.groupedByNode;
    try {
      this.storage?.setItem(GROUPING_KEY, String(this.groupedByNode));
    } catch {
      // The list still groups; only the next start forgets it.
    }
  }

  /**
   * Opens `id` when it is a thread of another node: the page shows it as the hub holds it and no thread of this computer is open.
   * For any other `id` it closes that thread. Returns whether `id` is a thread of another node.
   */
  reach(id: string): boolean {
    const item = this.itemOf(id);
    const remote = item !== undefined && isRemote(item);
    if (this.#remote !== null) this.store.markSeen(this.#remote);
    this.#remote = remote ? id : null;
    if (remote) this.store.chosen = null;
    return remote;
  }

  toggleBranch(id: string): void {
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole after a disclosure changes
    const closed = new Set(this.#collapsedThreads);
    if (closed.has(id)) closed.delete(id);
    else closed.add(id);
    this.#collapsedThreads = closed;
  }

  /** The sections of the list grouped by node; `null` when the list is mixed or there is no hub to read (TH183). */
  readonly sections = $derived(this.groupedByNode && this.nodes.reading ? byNode(this.branches, this.nodes.nodesWithHere) : null);

  /** The rows in the order of the list; a search shows its hits in place of the list (02 section 5.10). */
  readonly order = $derived.by((): readonly InboxRow[] => {
    if (this.search.trim() === '' && this.sections !== null) return [...sectionRows(this.sections), ...inOrder({ ...this.branches, pinned: [], active: [], working: [] }, this.shelves)];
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

  /** What the menu of `item` knows of the list: its shelf, the project filter and whether its program runs. */
  menuFacts(item: InboxRow): Pick<Able, 'settled' | 'snoozed' | 'endable' | 'filtered'> {
    const shelf = this.shelfOf(item.row.id);
    const state = this.store.live?.threads.get(item.row.id)?.row.state;
    const endable = state !== undefined && state !== 'stopped';
    const filtered = item.row.folder !== null && this.projects.size === 1 && this.projects.has(item.row.folder);
    return { settled: shelf === 'settled', snoozed: shelf === 'snoozed', endable, filtered };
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

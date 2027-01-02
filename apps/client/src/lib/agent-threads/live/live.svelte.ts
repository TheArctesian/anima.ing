import { RunnerShellError, type RunnerShell } from '$lib/desktop/agent-threads/runner';
import { foreseen, type Listing, type ListingChange } from '../listing/listing';
import { ThreadNotices, type Looking } from './notify';
import type { FoundFile } from './files';
import { REFUSAL_WORDS } from './refusals';
import type { Action, Outcome, Update } from './run';
import type { Scope, WorkspaceChanges } from '../workspace/changes';
import { applied, begun, type LiveThread } from './timeline';

/** The runner replays its kept updates when the watch reaches it; no notification goes out this long after (THR-059). */
export const REPLAY_MS = 2_000;
/** While the replay goes on, each update keeps the page quiet this long again. */
export const REPLAY_GAP_MS = 500;
export const STOPPED_KEPT = 50;

function runnerWords(reason: unknown): string {
  return reason instanceof Error ? reason.message : 'The thread runner did not answer.';
}

export type CallResult =
  | { readonly ok: true; readonly outcome: Outcome }
  /** `answered`: the copies of a program that answered when the chosen one did not (TH97). */
  | { readonly ok: false; readonly words: string; readonly answered?: readonly string[]; readonly delivery?: 'unknown'; readonly runnerUnavailable?: true };

/** The threads that this computer's runner drives (TH14); a start over the soft limit waits for the person to raise it (THR-114). */
export class LiveThreads {
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole at each update, never changed in place
  threads = $state<ReadonlyMap<string, LiveThread>>(new Map());
  linked = $state<boolean | null>(null);
  problem = $state<string | null>(null);
  /** Words while the holder of the programs is older than the daemon (TH98). */
  holder = $state<string | null>(null);
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- replaced whole at each answer, never changed in place
  listings = $state<ReadonlyMap<string, Listing>>(new Map());
  overLimit = $state<Action | null>(null);
  /** Words of the update of this computer's daemon (HMD-055). */
  private daemonUpdate = $state<string | null>(null);
  private startup = $state<string | undefined>();

  get daemon(): string | null {
    return this.startup ?? this.daemonUpdate;
  }
  /** Called with a thread that changed while the person looks at it (THR-055). */
  seenOpen: ((id: string) => void) | null = null;
  daemonWords: (() => Promise<string | null>) | null = null;
  private quietUntil = 0;
  private linkGeneration = 0;
  private listingChanges = 0;
  private readonly notices = new ThreadNotices({
    now: () => this.now(),
    looking: () => this.looking(),
    thread: (id) => this.threads.get(id),
    listing: (id) => this.listings.get(id),
    deliver: (notice) => {
      this.shell.notify(notice.title, notice.words).catch((reason: unknown) => {
        this.problem = reason instanceof Error ? reason.message : 'The notification was not shown.';
      });
    },
  });

  constructor(
    private readonly shell: RunnerShell,
    private readonly looking: () => Looking,
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the clock: read once at each call, never kept
    private readonly now: () => Date = () => new Date(),
  ) {}

  async begin(): Promise<() => void> {
    let active = true;
    let refreshing: Promise<void> | undefined;
    const refresh = (): Promise<void> => {
      const generation = this.linkGeneration;
      return this.refreshInbox(() => active && generation === this.linkGeneration);
    };
    try {
      const stop = await this.shell.watch(
        (update) => {
          if (active) this.take(update);
        },
        (linked, startup) => {
          if (!active) return;
          this.startup = linked ? undefined : startup;
          if (linked === this.linked) return;
          this.linked = linked;
          this.linkGeneration += 1;
          this.notices.clear();
          if (!linked) return;
          this.quietUntil = this.now().getTime() + REPLAY_MS;
          this.problem = null;
          void this.readDaemon();
          refreshing = refresh();
        },
      );
      void this.readDaemon();
      await (refreshing ?? refresh());
      return () => {
        if (!active) return;
        active = false;
        this.linkGeneration += 1;
        this.notices.clear();
        stop();
      };
    } catch (reason) {
      active = false;
      this.linked = false;
      this.problem = runnerWords(reason);
      return () => undefined;
    }
  }

  private async refreshInbox(current: () => boolean): Promise<void> {
    try {
      await this.readRows(current);
      if (!current()) return;
      this.problem = null;
      await this.readListings();
    } catch (reason) {
      if (!current()) return;
      if (this.linked === null) this.linked = false;
      this.problem = runnerWords(reason);
    }
  }

  /** The update of the daemon ends after the app started; words of an earlier read stay until new words come. */
  private async readDaemon(): Promise<void> {
    const words = await this.daemonWords?.().catch(() => null);
    if (words !== null && words !== undefined) this.daemonUpdate = words;
  }

  /** The holder is replaced when no thread runs: its words go when the list no longer has them. */
  private async readHolder(): Promise<void> {
    const listed = await this.shell.call({ call: 'list' }).catch(() => null);
    if (listed?.outcome === 'threads') this.holder = listed.holder ?? null;
  }

  async readRows(current?: () => boolean): Promise<void> {
    const listed = await this.shell.call({ call: 'list' });
    if (current?.() === false || listed.outcome !== 'threads') return;
    this.holder = listed.holder ?? null;
    const at = this.now();
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- built here, then set whole as the new state
    const next = new Map(this.threads);
    for (const row of listed.threads) if (!next.has(row.id)) next.set(row.id, begun(row, at));
    this.threads = next;
  }

  #setListing(thread: string, listing: Listing | undefined): void {
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a copy set whole as the new state
    const next = new Map(this.listings);
    if (listing === undefined) next.delete(thread);
    else next.set(thread, listing);
    this.listings = next;
  }

  async readListings(): Promise<void> {
    if (this.listingChanges > 0) return;
    const generation = this.linkGeneration;
    const before = this.listings;
    const read = await this.shell.call({ call: 'listings' }).catch(() => null);
    if (generation !== this.linkGeneration || before !== this.listings || this.listingChanges > 0 || read?.outcome !== 'listings') return;
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- built here, then set whole as the new state
    this.listings = new Map(read.listings.map((listing) => [listing.thread, listing]));
  }

  /** Changes how the person lists a thread (TH46): the row moves at once and goes back when the runner refuses. */
  async changeListing(thread: string, change: ListingChange): Promise<CallResult> {
    const before = this.listings.get(thread);
    const next = foreseen(before, thread, change, this.now());
    if (next !== null) this.#setListing(thread, next);
    this.listingChanges += 1;
    const result = await this.call({ call: 'change_listing', thread, change }).finally(() => {
      this.listingChanges -= 1;
    });
    if (!result.ok || result.outcome.outcome !== 'listings') {
      if (next !== null && this.listings.get(thread) === next) this.#setListing(thread, before);
      return result;
    }
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- built here, then set whole as the new state
    this.listings = new Map(result.outcome.listings.map((listing) => [listing.thread, listing]));
    if (change.change === 'remove' && this.threads.has(thread)) {
      // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a copy set whole as the new state
      const next = new Map(this.threads);
      next.delete(thread);
      this.threads = next;
    }
    return result;
  }

  /** Sends the prompt of a thread that stopped with no sign-in. Gives the new thread, which takes the place of the old one. */
  async sendAgain(thread: string): Promise<{ readonly ok: true; readonly thread: string } | { readonly ok: false; readonly words: string }> {
    const result = await this.call({ call: 'send_again', thread });
    if (!result.ok) return result;
    if (result.outcome.outcome !== 'started') return { ok: false, words: 'The thread runner did not start the thread.' };
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a copy set whole as the new state
    const next = new Map(this.threads);
    next.delete(thread);
    this.threads = next;
    void this.readListings();
    return { ok: true, thread: result.outcome.thread };
  }

  /** The `@` list of the composer (TH108): the files of the folder of a thread that match `query`, the best first. */
  async files(thread: string, query: string, most: number): Promise<{ readonly ok: true; readonly paths: readonly FoundFile[]; readonly more: boolean } | { readonly ok: false; readonly words: string }> {
    const result = await this.call({ call: 'files', thread, query, most });
    if (!result.ok) return result;
    return result.outcome.outcome === 'files' ? { ok: true, paths: result.outcome.paths, more: result.outcome.more } : { ok: false, words: 'The thread runner did not answer with files.' };
  }

  markSeen(thread: string): void {
    this.notices.saw(thread);
  }

  take(update: Update): void {
    const at = this.now();
    const before = this.threads.get(update.thread);
    const base = before ?? (update.change.change === 'state' ? begun(update.change.row, at) : undefined);
    if (base === undefined) return;
    const after = applied(base, update, at);
    if (after === before) return;
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a copy set whole as the new state
    this.threads = pruned(new Map(this.threads).set(update.thread, after));
    if (this.holder !== null && update.change.change === 'state' && update.change.state === 'stopped') void this.readHolder();
    const looking = this.looking();
    if (looking.front && looking.chosen === update.thread) this.seenOpen?.(update.thread);
    if (at.getTime() < this.quietUntil) {
      this.quietUntil = Math.max(this.quietUntil, at.getTime() + REPLAY_GAP_MS);
      return;
    }
    this.notices.schedule(before, after, update, at);
  }

  async call(action: Action): Promise<CallResult> {
    let outcome: Outcome;
    try {
      outcome = await this.shell.call(action);
    } catch (reason) {
      if (reason instanceof RunnerShellError && reason.problem === 'outcome_unknown') {
        return { ok: false, words: reason.message, delivery: 'unknown' };
      }
      if (reason instanceof RunnerShellError && reason.problem === 'not_running') {
        return { ok: false, words: reason.message, runnerUnavailable: true };
      }
      return { ok: false, words: runnerWords(reason) };
    }
    if (outcome.outcome !== 'refused') return { ok: true, outcome };
    if (outcome.why === 'over_limit' && action.call === 'start') this.overLimit = action;
    const words = outcome.said ?? REFUSAL_WORDS[outcome.why];
    return outcome.answered === undefined ? { ok: false, words } : { ok: false, words, answered: outcome.answered };
  }

  async workspaceChanges(thread: string, scope: Scope, turnEnd?: number): Promise<WorkspaceChanges | { result: 'unsupported' }> {
    try {
      const answer = await this.shell.call({ call: 'workspace_changes', thread, scope, ...(turnEnd === undefined ? {} : { turn_end: turnEnd }) });
      if (answer.outcome === 'workspace_changes') return answer.result;
    } catch (reason) {
      if (reason instanceof RunnerShellError) {
        if (reason.problem === 'older_daemon') return { result: 'unsupported' };
        if (reason.problem === 'not_running') {
          // A same-version daemon can close an unknown call and still answer Version.
          const version = await this.shell.call({ call: 'version' }).catch(() => null);
          if (version?.outcome === 'version' && !version.workspaceChanges) return { result: 'unsupported' };
        }
      }
    }
    return { result: 'refused', why: 'unavailable' };
  }

  /** When the raise fails, the start still waits, so that the dialog can say why. */
  async raiseLimit(): Promise<CallResult> {
    const waiting = this.overLimit;
    const raised = await this.call({ call: 'raise_limit' });
    if (!raised.ok || waiting === null) return raised;
    this.overLimit = null;
    return this.call(waiting);
  }

  keepLimit(): void {
    this.overLimit = null;
  }

  /** The first root thread whose tree waits at its limit, with the words of the runner (THR-114). */
  get treeAtLimit(): { readonly thread: string; readonly words: string } | null {
    for (const { row } of this.threads.values()) if (row.treeLimit !== undefined) return { thread: row.id, words: row.treeHeld ?? '' };
    return null;
  }

  /** Only the person answers a tree at its limit: a yes raises the limits and starts what waited, a no drops it. */
  answerTreeLimit(thread: string, raise: boolean): Promise<CallResult> {
    return this.call({ call: 'answer_limit', thread, raise });
  }
}

function pruned(threads: Map<string, LiveThread>): Map<string, LiveThread> {
  const stopped = [...threads.values()].filter((thread) => thread.row.state === 'stopped' && !thread.row.queued?.length).sort((a, b) => a.last.getTime() - b.last.getTime());
  for (const thread of stopped.slice(0, Math.max(0, stopped.length - STOPPED_KEPT))) threads.delete(thread.row.id);
  return threads;
}

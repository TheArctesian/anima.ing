/* eslint-disable svelte/prefer-svelte-reactivity -- the sets, maps and times here are raw: each read makes new ones and drops them */
import type { MarkChange } from '$lib/agent-threads/listing/shelf';
import type { MobileCodeApi, ThreadSummary } from '$lib/agent-threads/hub/api';
import { ThreadMarks } from '$lib/agent-threads/hub/marks.svelte';

/** The pages that the clock reads again: the older ones wait for a refresh by the person. */
const NEWEST_PAGES = 2;

interface PageEnd { readonly hasNextPage: boolean; readonly endCursor?: string | null }

/** The threads of the Code tab: the pages the person loaded, read again as one, with the settle or snooze just made. */
export class PhoneInbox {
  #listed = $state.raw<readonly ThreadSummary[]>([]);
  /** The cursor of the next page; `null` when no older thread is left. */
  more = $state<string | null>(null);
  error = $state('');
  /** The person waits for a read; a refresh by the clock does not count. */
  busy = $state(false);
  loaded = $state(false);
  updated = $state(new Date());
  readonly #marks: ThreadMarks;
  #pages = 1;
  #last: Promise<unknown> = Promise.resolve();
  #refreshing = false;

  constructor(private readonly api: MobileCodeApi) {
    this.#marks = new ThreadMarks((thread, change) => api.mark(thread, change));
  }

  readonly threads = $derived(this.#listed.map((thread) => this.#marks.shown(thread)));

  /** Settles, snoozes or wakes a thread; the words of a refusal, or `null`. The row moves at once. */
  change(thread: ThreadSummary, change: MarkChange): Promise<string | null> {
    const sent = this.#marks.change(thread, change);
    this.updated = new Date();
    return sent;
  }

  /** Reads every loaded page again, so the threads that changed or left are right in each of them. */
  async refresh(): Promise<void> {
    this.busy = true;
    await this.#inTurn(() => this.#readAgain(this.#pages));
    this.busy = false;
  }

  /** The refresh by the clock: the newest pages only. It keeps the controls as they are and gives way to a read that already runs. */
  async quietly(): Promise<void> {
    if (this.#refreshing) return;
    await this.#inTurn(() => this.#readAgain(Math.min(this.#pages, NEWEST_PAGES)));
  }

  async older(): Promise<void> {
    this.busy = true;
    await this.#inTurn(async () => {
      if (this.more === null) return;
      const result = await this.api.inbox(this.more);
      this.error = result.ok ? '' : result.error.message;
      if (!result.ok) return;
      const seen = new Set(this.#listed.map((thread) => thread.id));
      this.#pages += 1;
      this.#take([...this.#listed, ...result.value.nodes.filter((thread) => !seen.has(thread.id))], result.value.pageInfo);
    });
    this.busy = false;
  }

  async #readAgain(pages: number): Promise<void> {
    this.#refreshing = true;
    const began = this.#marks.begun();
    const found = new Map<string, ThreadSummary>();
    let page: PageEnd | undefined;
    for (let read = 0; read < pages && page?.hasNextPage !== false; read += 1) {
      const result = await this.api.inbox(page?.endCursor ?? null);
      this.error = result.ok ? '' : result.error.message;
      if (!result.ok) break;
      for (const thread of result.value.nodes) if (!found.has(thread.id)) found.set(thread.id, thread);
      page = result.value.pageInfo;
    }
    this.#refreshing = false;
    if (this.error !== '' || page === undefined) return;
    const unread = pages < this.#pages && page.hasNextPage ? this.#after(found) : [];
    this.#take([...found.values(), ...unread], unread.length > 0 ? { hasNextPage: this.more !== null, endCursor: this.more } : page);
    this.#marks.finished(began, new Set(unread.map(({ id }) => id)));
  }

  /** The listed threads of the pages after `found`: a newer one that is not in `found` left the list. */
  #after(found: ReadonlyMap<string, ThreadSummary>): ThreadSummary[] {
    const last = [...found.values()].at(-1);
    if (last === undefined) return [];
    const end = Date.parse(last.activityAt);
    return this.#listed.filter((thread) => !found.has(thread.id) && Date.parse(thread.activityAt) <= end);
  }

  #take(threads: readonly ThreadSummary[], page: PageEnd): void {
    this.#listed = threads;
    this.more = page.hasNextPage ? page.endCursor ?? null : null;
    this.loaded = true;
    this.updated = new Date();
  }

  /** One read after another: a page never comes in the middle of a refresh. */
  #inTurn(read: () => Promise<void>): Promise<void> {
    const next = this.#last.then(read);
    this.#last = next;
    return next;
  }
}

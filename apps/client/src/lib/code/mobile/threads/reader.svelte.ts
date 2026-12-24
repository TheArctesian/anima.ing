import type { MarkChange } from '$lib/agent-threads/listing/shelf';
import { needsNewerHub } from '$lib/hub/hub';
import { followThread, watchSummary } from '../live.svelte';
import { createConversation } from '../transcript.svelte';
import type { MobileCodeApi } from '$lib/agent-threads/hub/api';
import { ThreadMarks } from '$lib/agent-threads/hub/marks.svelte';

const GONE = 'This thread is no longer on the hub.';
/** The answers that say this account can no longer read the thread. */
const REFUSED: readonly string[] = ['UNAUTHENTICATED', 'FORBIDDEN', 'NOT_FOUND'];

/** One open thread of the hub: its transcript, the entries that come, the earlier ones the reader scrolls to, and its marks. */
export class ThreadReader {
  conversation = $state.raw(createConversation());
  failure = $state('');
  /** The last refresh of the summary failed: what shows is the last known state. */
  stale = $state(false);
  live = $state.raw<ReturnType<typeof followThread> | null>(null);
  loadingEarlier = $state(false);
  earlierProblem = $state<string | null>(null);
  /** The hub is older than the reading of earlier entries: a second try cannot work. */
  earlierUnserved = $state(false);
  #attempt = $state(0);
  /** The sequence of the first entry held; 1 is the start of the thread. */
  #first = $state(1);
  readonly #marks: ThreadMarks;
  #refresh: (() => void) | undefined;

  constructor(private readonly api: MobileCodeApi, private readonly id: string) {
    this.#marks = new ThreadMarks((thread, change) => api.mark(thread, change));
  }

  readonly summary = $derived.by(() => {
    const summary = this.conversation.summary;
    return summary === null ? null : this.#marks.shown(summary);
  });
  readonly hasEarlier = $derived(this.#first > 1);

  retry(): void {
    this.failure = '';
    this.#attempt += 1;
  }

  refresh(): void {
    this.#refresh?.();
  }

  /** Settles, snoozes or wakes the thread; the words of a refusal, or `null`. */
  async mark(change: MarkChange): Promise<string | null> {
    return this.summary === null ? null : this.#marks.change(this.summary, change);
  }

  async loadEarlier(beforeAppend: () => void): Promise<void> {
    if (this.loadingEarlier || !this.hasEarlier) return;
    const { conversation } = this;
    const before = this.#first;
    this.loadingEarlier = true;
    this.earlierProblem = null;
    const result = await this.api.history(this.id, String(before));
    this.loadingEarlier = false;
    if (conversation !== this.conversation) return;
    if (!result.ok) {
      this.earlierProblem = result.error.message;
      this.earlierUnserved = needsNewerHub(result.error);
      return;
    }
    const earlier = result.value.filter((entry) => Number(entry.sequence) < before);
    beforeAppend();
    conversation.prepend(earlier);
    this.#first = Number(earlier[0]?.sequence ?? '1');
  }

  /** Reads the thread and follows it; the result stops it. A retry reads it again. */
  watch(): () => void {
    void this.#attempt;
    let active = true;
    let stop: (() => void) | undefined;
    const close = (): void => {
      active = false;
      this.#refresh = undefined;
      stop?.();
      stop = undefined;
    };
    void this.api.snapshot(this.id).then((result) => {
      if (!active) return;
      if (!result.ok || result.value === null) {
        this.failure = result.ok ? GONE : result.error.message;
        return;
      }
      const { summary, entries, lastSequence } = result.value;
      // The hub returns the newest published entries in order, with sequence starting at one.
      const first = Number(entries[0]?.sequence ?? '1');
      this.#first = Number.isSafeInteger(first) ? first : 1;
      for (const entry of entries) this.conversation.append(entry);
      this.conversation.acceptSummary(summary, lastSequence);
      const stream = followThread(this.api, this.id, lastSequence, this.conversation.append);
      this.live = stream;
      const refresh = this.#refresher(() => active, close);
      this.#refresh = refresh;
      const stopWatching = watchSummary(refresh);
      stop = () => {
        stream.stop();
        stopWatching();
      };
    });
    return close;
  }

  #refresher(active: () => boolean, close: () => void): () => void {
    let refreshing = false;
    return () => {
      if (refreshing) return;
      refreshing = true;
      const began = this.#marks.begun();
      void this.api.summary(this.id).then((result) => {
        refreshing = false;
        if (!active()) return;
        this.stale = !result.ok;
        if (!result.ok && !REFUSED.includes(result.error.code)) return;
        if (!result.ok || result.value === null) {
          close();
          this.live = null;
          this.conversation = createConversation();
          this.#first = 1;
          this.failure = GONE;
          return;
        }
        this.conversation.acceptSummary(result.value.summary, result.value.lastSequence);
        this.#marks.finished(began);
      });
    };
  }
}

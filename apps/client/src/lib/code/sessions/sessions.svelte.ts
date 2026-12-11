import type { SessionReference, SessionsApi } from './api';

/** The section of imported sessions reads the hub again after this time while it shows. */
export const SESSIONS_POLL_MS = 30_000;

/**
 * The imported sessions of the hub as the Code page shows them (THR-286): the list, read now and every 30 seconds while
 * a screen watches it, the session that is open, and which dialog is open. An import or a forget changes the list at
 * once with the answer of the hub.
 */
export class SessionsState {
  imported = $state.raw<readonly SessionReference[]>([]);
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- raw and read-only: each read puts a new map in its place
  nodes = $state.raw<ReadonlyMap<string, string>>(new Map());
  loaded = $state(false);
  /** The words of the last failed read; the list that was read stays. */
  problem = $state<string | null>(null);
  /** The imported session whose content shows; `null` when none does. */
  chosen = $state<string | null>(null);
  /** The dialog of the sessions to import is open. */
  dialog = $state<'import' | null>(null);
  /** The composer of a new session shows in the main column in place of a thread (THR-293): no dialog. */
  composing = $state(false);
  /** The time of the last read: the rows say their ages as of it. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- raw and never changed: each read puts a new time in its place
  moment = $state.raw(new Date(0));
  #busy = false;

  constructor(
    readonly api: SessionsApi,
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the clock: read once at each read of the list
    private readonly now: () => Date = () => new Date(),
  ) {}

  readonly session = $derived(this.imported.find((reference) => reference.id === this.chosen));

  async load(): Promise<void> {
    if (this.#busy) return;
    this.#busy = true;
    const result = await this.api.references(true);
    this.#busy = false;
    if (result.ok) {
      this.imported = result.value.references;
      this.nodes = result.value.nodes;
    }
    this.problem = result.ok ? null : result.error.message;
    this.moment = this.now();
    this.loaded = true;
  }

  /** Reads now and every 30 seconds; the result stops it. */
  watch(): () => void {
    void this.load();
    const timer = setInterval(() => void this.load(), SESSIONS_POLL_MS);
    return () => {
      clearInterval(timer);
    };
  }

  /** Puts a session into the inbox of Code; `null` when it took, else the words of the hub. */
  async import(reference: string): Promise<string | null> {
    const result = await this.api.import(reference);
    if (!result.ok) return result.error.message;
    const others = this.imported.filter((each) => each.id !== result.value.id);
    this.imported = [result.value, ...others];
    return null;
  }

  /** Takes a session out of the inbox; the session on its node does not change. */
  async forget(reference: string): Promise<string | null> {
    const result = await this.api.forget(reference);
    if (!result.ok) return result.error.message;
    this.imported = this.imported.filter((each) => each.id !== reference);
    if (this.chosen === reference) this.chosen = null;
    return null;
  }
}

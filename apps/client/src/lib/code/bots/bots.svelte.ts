import type { HubResult } from '$lib/hub/hub';
import type { Bot, BotsApi } from './api';
import type { BotSeed } from './draft/draft';

/** How the import of bots opens: the sources of other apps, a link, or an Anima bot file (the menu of the "+" of Bots). */
export type ImportStart = 'apps' | 'link' | 'file';

/** The section Bots reads the hub again after this time while it shows (THR-278). */
export const BOTS_POLL_MS = 30_000;

/** The words of a refused change of a bot: the hub's own message, with the one case that the person can fix named. */
export function refusalWords(result: Extract<HubResult<unknown>, { ok: false }>): string {
  if (result.error.code === 'CONFLICT') return 'The bot changed on the hub since this page read it. It is read again; try once more.';
  if (result.error.code === 'FORBIDDEN') return 'The hub refused this. Only you may do it, signed in to this app or a browser.';
  return result.error.message;
}

/**
 * The bots of the hub as the Code page shows them: the list, read now and every 30 seconds while a screen watches it,
 * and the bot that is open. A change answers with the new record, which takes the place of the old one at once.
 */
export class BotsState {
  list = $state.raw<readonly Bot[]>([]);
  /** The names of the nodes of the hub, by device ID. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- raw and read-only: each read puts a new map in its place
  nodes = $state.raw<ReadonlyMap<string, string>>(new Map());
  loaded = $state(false);
  /** The words of the last failed read; the list that was read stays. */
  problem = $state<string | null>(null);
  /** The bot that is open in the main column and the right panel; `null` when none is. */
  chosen = $state<string | null>(null);
  /** The form of a bot is open: `new` for a new bot, or the ID of the bot it changes. */
  editing = $state<string | null>(null);
  /** The draft that an agent gave (THR-295): the next form New bot opens with it in it, and takes it. */
  seed = $state.raw<BotSeed | null>(null);
  /** The import of bots is open (THR-292): from the files of another app, from a link, or from an Anima bot file. */
  importing = $state<ImportStart | null>(null);
  /** The time of the last read: the rows say their times as of it. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- raw and never changed: each read puts a new time in its place
  moment = $state.raw(new Date(0));
  #busy = false;

  constructor(
    readonly api: BotsApi,
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the clock: read once at each read of the list
    private readonly now: () => Date = () => new Date(),
    /** The time zone that the times show in: this computer's. */
    readonly zone: string = Intl.DateTimeFormat().resolvedOptions().timeZone,
  ) {}

  readonly bot = $derived(this.list.find((bot) => bot.id === this.chosen));

  async load(): Promise<void> {
    if (this.#busy) return;
    this.#busy = true;
    const result = await this.api.bots();
    this.#busy = false;
    if (result.ok) {
      this.list = result.value.bots;
      this.nodes = result.value.nodes;
    }
    this.problem = result.ok ? null : result.error.message;
    this.moment = this.now();
    this.loaded = true;
  }

  /** Reads now and every 30 seconds; the result stops it. */
  watch(): () => void {
    void this.load();
    const timer = setInterval(() => void this.load(), BOTS_POLL_MS);
    return () => {
      clearInterval(timer);
    };
  }

  open(id: string): void {
    this.chosen = id;
  }

  /** Opens the form New bot with the draft of an agent in it; the person makes the bot there, or not (THR-295). */
  review(seed: BotSeed): void {
    this.seed = seed;
    this.editing = 'new';
    // A thread opened from a link can come before any list of bots: the form opens when the list is read.
    if (!this.loaded) void this.load();
  }

  /** The draft that the form takes when it opens for a new bot, given one time. */
  takeSeed(): BotSeed | null {
    const seed = this.seed;
    this.seed = null;
    return seed;
  }

  close(): void {
    this.chosen = null;
  }

  /** Puts the answer of a change in place of the record it changed, or adds a new bot. */
  replace(bot: Bot): void {
    this.list = this.list.some((each) => each.id === bot.id) ? this.list.map((each) => (each.id === bot.id ? bot : each)) : [...this.list, bot];
  }

  removed(id: string): void {
    this.list = this.list.filter((bot) => bot.id !== id);
    if (this.chosen === id) this.chosen = null;
  }

  /** Runs a change of one bot; `null` when it took, else the words of the refusal. A conflict reads the list again. */
  async change(run: () => Promise<HubResult<Bot>>): Promise<string | null> {
    return this.settle(await run());
  }

  /** Takes the answer of a change of one bot: `null` when it took, else the words of the refusal. */
  settle(result: HubResult<Bot>): string | null {
    if (result.ok) {
      this.replace(result.value);
      return null;
    }
    if (result.error.code === 'CONFLICT') void this.load();
    return refusalWords(result);
  }
}

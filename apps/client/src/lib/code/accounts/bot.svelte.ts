import type { Hub } from '$lib/hub/hub';
import type { Bot } from '../bots/api';
import type { BotsState } from '../bots/bots.svelte';
import { draftOf, inputOf, placeOf } from '../bots/form/form';
import { ANY_DEVICE, THE_HUB } from '../pickers/places';
import { boundTo, standIn, type Wanted } from './choice';
import { AccountMenu } from './menu.svelte';

/** The account of one bot that exists: which one it has, and its change (THR-342). */
export class BotAccount {
  readonly menu: AccountMenu;
  busy = $state(false);
  problem = $state<string | null>(null);

  constructor(hub: Pick<Hub, 'request' | 'subscribe'>, private readonly bots: BotsState, private readonly bot: () => Bot) {
    this.menu = new AccountMenu(hub);
  }

  /** The accounts that the bot can have. None for a bot on a computer, which has its own sign-in. */
  readonly held = $derived.by(() => ([THE_HUB, ANY_DEVICE].includes(placeOf(this.bot().place)) ? this.menu.of(this.bot().program) : []));
  readonly wanted = $derived.by((): Wanted => this.bot().hubAccount ?? null);
  readonly chosen = $derived.by(() => boundTo(this.held, this.wanted));
  /** Its account was removed, and the hub never takes a different one by itself. */
  readonly lost = $derived.by(() => this.held.length > 0 && this.chosen === undefined);
  readonly standIn = $derived.by(() => (this.lost ? standIn(this.held) : undefined));

  /** Each change of a bot clears the confirmation of its terms (THR-350). */
  async change(wanted: Wanted): Promise<void> {
    if (this.busy) return;
    const bot = this.bot();
    const read = inputOf({ ...draftOf(bot, this.bots.zone), account: wanted }, this.held);
    if (!read.ok) {
      this.problem = Object.values(read.errors)[0] ?? null;
      return;
    }
    this.busy = true;
    this.problem = await this.bots.change(() => this.bots.api.change(bot.id, bot.revision, read.input));
    this.busy = false;
  }
}

import { getContext, setContext } from 'svelte';
import type { BotsState } from './bots.svelte';

const KEY = Symbol('code-bots');

/** Gives the Code page its bots (TH196); the route calls it, as it has the hub. */
export function provideBots(bots: BotsState): void {
  setContext(KEY, bots);
}

/** The bots of the hub; `undefined` under a page that gave none, which then shows no section Bots. */
export function botsState(): BotsState | undefined {
  return getContext<BotsState | undefined>(KEY);
}

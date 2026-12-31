import { NO_PICTURE_MS, openingWait, SLOW_STAGE_MS, type OpeningWait } from './waits';
import type { Progress } from '../steps/steps';

export interface OpeningWaits {
  /** The stage the opening has waited at for `SLOW_STAGE_MS`, if any. */
  readonly slow: OpeningWait | undefined;
  /** The gateway was ready `NO_PICTURE_MS` ago and no picture came: the tab offers Reconnect. */
  readonly noPicture: boolean;
}

/** Follows the stage of an opening and starts its two clocks again at each new stage (TRL-006). */
export function followOpening(read: () => { readonly progress: Progress; readonly display: boolean }): OpeningWaits {
  const wait = $derived(openingWait(read().progress, read().display));
  let slow: OpeningWait | undefined = $state();
  let noPicture = $state(false);

  $effect(() => {
    const current = wait;
    slow = undefined;
    noPicture = false;
    if (current === undefined) return;
    const slowTimer = window.setTimeout(() => {
      slow = current;
    }, SLOW_STAGE_MS);
    const pictureTimer = current === 'picture' ? window.setTimeout(() => (noPicture = true), NO_PICTURE_MS) : undefined;
    return () => {
      window.clearTimeout(slowTimer);
      window.clearTimeout(pictureTimer);
    };
  });

  return {
    get slow() {
      return slow;
    },
    get noPicture() {
      return noPicture;
    },
  };
}

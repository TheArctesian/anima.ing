import { createSubscriber } from 'svelte/reactivity';

/** How often a status that hangs on the time is read again, so a passed restart deadline shows within it (MW-005). */
export const STATUS_EVERY_MS = 30_000;

const subscribe = createSubscriber((update) => {
  const timer = setInterval(update, STATUS_EVERY_MS);
  return () => {
    clearInterval(timer);
  };
});

/** The time now, for `shownStatus` and `reasonOf`; read in a template or `$derived`, it is read again every 30 s. */
export function statusNow(): number {
  subscribe();
  return Date.now();
}

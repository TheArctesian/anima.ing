import { untrack } from 'svelte';

/**
 * Tells of each account that the hub gets while the caller shows. The count is null while the hub did not say, and
 * the first count that it gives is not an arrival.
 */
export function onArrival(count: () => number | null, tell: () => void): void {
  let known: number | null = null;
  $effect(() => {
    const now = count();
    if (now === null) return;
    const before = known;
    known = now;
    if (before !== null && now > before) untrack(tell);
  });
}

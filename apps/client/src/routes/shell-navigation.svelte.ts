import { untrack } from 'svelte';
import { shiftShell } from '$lib/nav/shell-shift';
import { BarFolding } from '$lib/nav/collapse/bar-fold.svelte';
import { storedCollapsed, storeCollapsed } from '$lib/nav/collapse/collapse';
import { watchIconOnly } from '$lib/nav/collapse/icon-only';
import { releaseWidth } from '$lib/nav/collapse/resize';
import { fadeInWords } from '$lib/nav/collapse/words';

/** Synchronize the root navigation width with the route, stored preference and measured viewport. */
export function createShellNavigation(path: () => string) {
  // Set before the first render so the bar's width never changes after load.
  let mode = $state({ iconOnly: false, compact: false });
  const folding = new BarFolding(storedCollapsed(localStorage), path, (next) => storeCollapsed(localStorage, next));
  let shownCollapsed = untrack(() => folding.collapsed);
  const iconOnlyWatch = watchIconOnly(document.documentElement, window, shownCollapsed, (now) => {
    mode = now;
  });
  $effect(() => iconOnlyWatch.stop);

  /** The bar's width changes at once and the page glides to its new edge (NAV-006, MOT-006). */
  $effect(() => {
    const next = folding.collapsed;
    untrack(() => {
      if (next === shownCollapsed) return;
      shownCollapsed = next;
      const root = document.documentElement;
      shiftShell(root, () => {
        releaseWidth(root);
        iconOnlyWatch.collapse(next);
      });
      const bar = document.getElementById('main-nav');
      if (!next && bar !== null) void fadeInWords(bar);
    });
  });

  return {
    folding,
    get iconOnly() { return mode.iconOnly; },
    get compact() { return mode.compact; },
  };
}

import { untrack } from 'svelte';
import { breakpoint } from '$lib/motion/tokens';
import { afterLeaving, afterToggle, shownFolded, type BarFold } from './code-fold';

/** The stored fold and the fold of the page Code for its visit (OD-THR60); made while the layout starts. */
export class BarFolding {
  #fold = $state<BarFold>({ stored: false, openedHere: false });

  // Reserve room for the page when the 14.5rem sidebar would take over two
  // fifths of a desktop window. The phone layout owns its own bottom bar.
  viewport = $state(window.innerWidth);
  unit = $state(parseFloat(getComputedStyle(document.documentElement).fontSize));
  readonly #narrow = $derived(this.viewport >= breakpoint.compact.maxPx && this.viewport < 36 * this.unit);
  #opened = $state(false);

  constructor(
    stored: boolean,
    private readonly path: () => string,
    private readonly store: (collapsed: boolean) => void,
  ) {
    this.#fold = { stored, openedHere: false };
    $effect(() => {
      if (!this.#narrow) this.#opened = false;
    });
    $effect(() => {
      const at = this.path();
      untrack(() => (this.#fold = afterLeaving(this.#fold, at)));
    });
  }

  readonly collapsed = $derived.by(() => shownFolded(this.#fold, this.path()) || (this.#narrow && !this.#opened));

  readonly measureUnit = (probe: HTMLElement) => {
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(() => {
      const width = probe.clientWidth;
      if (width > 0) this.unit = width;
    });
    observer.observe(probe);
    return () => observer.disconnect();
  };

  toggle(next: boolean): void {
    this.#opened = this.#narrow && !next;
    const after = afterToggle(this.#fold, next, this.path());
    this.#fold = after.fold;
    if (after.store) this.store(after.fold.stored);
  }
}

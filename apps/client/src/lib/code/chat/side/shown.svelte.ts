import { tick } from 'svelte';

export interface BesideThread {
  readonly parent: string;
  readonly child: string;
}

/** The Side Chat open beside a thread; it stays with that thread while another thread is open. */
export class SideChatShown {
  /** A visual reply goes to the Side Chat in place of its parent thread. */
  visualTarget = $state(false);
  #beside = $state<BesideThread | null>(null);
  #returnTo: HTMLElement | null = null;

  /** The Side Chat beside `lineage`; `null` when none is open beside it. */
  of(lineage: string | null): BesideThread | null {
    return this.#beside !== null && this.#beside.parent === lineage ? this.#beside : null;
  }

  /** Opens `child` beside `parent`; focus goes back to `from` when it closes. */
  open(parent: string, child: string, from: Element | null): void {
    if (this.#beside?.child !== child) this.visualTarget = false;
    this.#beside = { parent, child };
    this.#returnTo = from instanceof HTMLElement ? from : null;
  }

  /** Closes it; with `fallback`, focus goes back where it was, or to `fallback()` when that element is gone. */
  close(fallback?: () => HTMLElement | null | undefined): void {
    this.#beside = null;
    this.visualTarget = false;
    const target = this.#returnTo;
    this.#returnTo = null;
    if (fallback !== undefined) void tick().then(() => {
      if (target?.isConnected) target.focus();
      else fallback()?.focus();
    });
  }
}

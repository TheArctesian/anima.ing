import { tick } from 'svelte';

/** The Side Chat open beside its parent thread (TH80), and the place that focus goes back to when it closes. */
export class SideChatBeside {
  opened = $state<{ readonly parent: string; readonly child: string } | null>(null);
  /** The person chose the Side Chat, not the parent, as the target of visual replies. */
  useForParent = $state(false);
  #returnTo: HTMLElement | null = null;

  /** The open Side Chat, only while its parent is the thread shown. */
  shownFor(lineage: string | null): { readonly parent: string; readonly child: string } | null {
    return this.opened !== null && this.opened.parent === lineage ? this.opened : null;
  }

  open(parent: string, child: string, from: Element | null): void {
    if (this.opened?.child !== child) this.useForParent = false;
    this.opened = { parent, child };
    this.#returnTo = from instanceof HTMLElement ? from : null;
  }

  /** Closes the Side Chat; with `fallback`, focus goes back to where it opened, or else to `fallback()`. */
  close(fallback?: () => HTMLElement | null | undefined): void {
    this.opened = null;
    this.useForParent = false;
    const target = this.#returnTo;
    this.#returnTo = null;
    if (fallback !== undefined) void tick().then(() => {
      if (target?.isConnected) target.focus();
      else fallback()?.focus();
    });
  }
}

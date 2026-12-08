import { tick } from 'svelte';
import { focusOpener } from '../page-keys';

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

  /** Closes the Side Chat; with `returnFocus`, focus goes back to where it opened, or else to the details toggle of `page`. */
  close(returnFocus = false, page?: HTMLElement): void {
    this.opened = null;
    this.useForParent = false;
    const target = this.#returnTo;
    this.#returnTo = null;
    if (returnFocus) void tick().then(() => focusOpener(target, page));
  }
}

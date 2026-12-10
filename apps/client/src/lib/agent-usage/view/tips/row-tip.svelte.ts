/** The line of a table that a tip speaks for, and where it hangs. */
export interface TipTarget {
  readonly key: string;
  readonly anchor: HTMLElement;
}

/**
 * Which line shows its sessions (AU-14). A tap or a press pins it; the pointer over a line and the keyboard focus in it
 * show it too. Escape or a press outside closes it until the next hover, focus or tap.
 */
export class RowTip {
  #hover = $state.raw<TipTarget | null>(null);
  #focus = $state.raw<TipTarget | null>(null);
  #pinned = $state.raw<TipTarget | null>(null);
  #closed = $state(false);
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** `graceMs` lets the pointer cross from a line to its tip without closing it (WCAG 1.4.13). */
  constructor(private readonly graceMs = 120) {}

  get shown(): TipTarget | null {
    return this.#closed ? null : (this.#pinned ?? this.#hover ?? this.#focus);
  }

  hovered(target: TipTarget): void {
    clearTimeout(this.#timer);
    this.#closed = false;
    this.#hover = target;
  }

  unhovered(key: string): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      if (this.#hover?.key === key) this.#hover = null;
    }, this.graceMs);
  }

  focused(target: TipTarget): void {
    this.#closed = false;
    this.#focus = target;
  }

  unfocused(key: string): void {
    if (this.#focus?.key === key) this.#focus = null;
    if (this.#pinned?.key === key) this.#pinned = null;
  }

  toggle(target: TipTarget): void {
    if (this.shown?.key === target.key) {
      this.dismiss();
      return;
    }
    this.#closed = false;
    this.#pinned = target;
  }

  dismiss(): void {
    this.#pinned = null;
    this.#closed = true;
  }
}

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
  #pointer: { x: number; y: number } | undefined;
  stationary: { x: number; y: number } | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** `graceMs` lets the pointer cross from a line to its tip without closing it (WCAG 1.4.13). */
  constructor(private readonly graceMs = 120) {}

  get shown(): TipTarget | null {
    return this.#closed ? null : (this.#pinned ?? this.#focus ?? this.#hover);
  }

  // Browsers can send pointerenter when scrolling puts a row under a resting pointer.
  // After dismissal wait for movement, including movement within the same row.
  point(target: TipTarget, event: Pick<PointerEvent, 'type' | 'pointerType' | 'clientX' | 'clientY'>): void {
    if (event.pointerType === 'touch') return;
    const { clientX: x, clientY: y } = event;
    this.#pointer = { x, y };
    if (this.stationary) {
      if (Math.abs(x - this.stationary.x) < 1 && Math.abs(y - this.stationary.y) < 1) return;
      this.stationary = undefined;
    } else if (event.type === 'pointermove') return;
    this.hovered(target);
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

  /** A pointer can open the tip while focus remains in the dialog header (AIS-027). */
  readonly listen = (table: HTMLElement) => {
    const owner = table.closest<HTMLElement>('[role="dialog"]') ?? table;
    const escape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.defaultPrevented || event.isComposing || this.shown === null) return;
      event.preventDefault();
      event.stopPropagation();
      this.stationary = this.#pointer;
      this.dismiss();
    };
    // Moving away and back to the same pixel is a new hover too.
    const moved = (event: PointerEvent) => {
      if (!this.stationary || event.pointerType === 'touch' || table.contains(event.target as Node)) return;
      if (Math.abs(event.clientX - this.stationary.x) >= 1 || Math.abs(event.clientY - this.stationary.y) >= 1) {
        this.stationary = undefined;
      }
    };
    owner.addEventListener('keydown', escape);
    table.ownerDocument.addEventListener('pointermove', moved);
    return () => {
      owner.removeEventListener('keydown', escape);
      table.ownerDocument.removeEventListener('pointermove', moved);
    };
  };

  dismiss(): void {
    this.#pinned = null;
    this.#closed = true;
  }
}

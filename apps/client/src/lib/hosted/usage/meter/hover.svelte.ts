/** Passing over the control on the way to another opens nothing; leaving it gives time to reach the panel beside it. */
export const OPEN_AFTER_MS = 120;
export const CLOSE_AFTER_MS = 200;

/** A panel that a pointer opens for as long as it stays, and that a press keeps open. */
export class HoverPanel {
  #hovered = $state(false);
  #pinned = $state(false);
  #timer: ReturnType<typeof setTimeout> | undefined;

  readonly open = $derived(this.#hovered || this.#pinned);
  readonly pinned = $derived(this.#pinned);

  enter(event: PointerEvent): void {
    if (event.pointerType !== 'touch') this.#later(true, OPEN_AFTER_MS);
  }

  leave(event: PointerEvent): void {
    if (event.pointerType !== 'touch') this.#later(false, CLOSE_AFTER_MS);
  }

  press(): void {
    if (this.#pinned) this.close();
    else this.#pinned = true;
  }

  close(): void {
    clearTimeout(this.#timer);
    this.#hovered = false;
    this.#pinned = false;
  }

  #later(hovered: boolean, after: number): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      this.#hovered = hovered;
    }, after);
  }
}

/** The test-device pane of the Code workspace: open beside one thread at a time (TH144). */
export class DeviceShown {
  #thread = $state<string | null>(null);

  /** Whether the pane shows beside `thread`. */
  of(thread: string | null): boolean {
    return thread !== null && this.#thread === thread;
  }

  /** Closes the pane when it shows beside `thread`; else `clear` empties the workspace and the pane opens. */
  toggle(thread: string, clear: () => void): void {
    const opening = !this.of(thread);
    clear();
    this.#thread = opening ? thread : null;
  }

  close(): void {
    this.#thread = null;
  }
}

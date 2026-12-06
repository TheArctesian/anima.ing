export class DeviceDockState {
  #owner = $state<string | null>(null);

  constructor(
    private readonly activeThread: () => string | null,
    private readonly leaveOtherSurfaces: () => void,
  ) {}

  get open(): boolean {
    const thread = this.activeThread();
    return thread !== null && thread === this.#owner;
  }

  toggle(): void {
    const thread = this.activeThread();
    if (thread === null) return;
    const next = thread === this.#owner ? null : thread;
    this.leaveOtherSurfaces();
    this.#owner = next;
  }

  close(): void {
    this.#owner = null;
  }
}

import { isCheckDue, noticeFor, shouldAskAutomaticUpdates, type StoreNotice } from './notice';
import type { StorePort } from '$lib/desktop/store-updates/store';

/** The state of the store notice for the window (UPD-017). */
export class StoreUpdates {
  notice = $state<StoreNotice | null>(null);
  /** Shown once under the notice, then never again. */
  asksAutomaticUpdates = $state(false);
  problem = $state<string | null>(null);

  readonly #port: StorePort;
  readonly #now: () => number;
  #lastCheckAt: number | null = null;
  #closedVersion: string | null = null;

  constructor(port: StorePort, now: () => number = Date.now) {
    this.#port = port;
    this.#now = now;
  }

  /** Asks the store when the interval has passed; call it at start and when the window comes back to the front. */
  async checkIfDue(): Promise<void> {
    if (!isCheckDue(this.#lastCheckAt, this.#now())) return;
    this.#lastCheckAt = this.#now();
    const [listing, running] = await Promise.all([this.#port.listing(), this.#port.runningVersion()]);
    this.notice = noticeFor(listing, running, this.#closedVersion);
    if (this.notice !== null && shouldAskAutomaticUpdates(this.#port.wasAskedAutomaticUpdates())) {
      this.asksAutomaticUpdates = true;
      this.#port.markAskedAutomaticUpdates();
    }
  }

  async update(): Promise<void> {
    if (this.notice === null) return;
    this.problem = null;
    try {
      await this.#port.open(this.notice.pageUrl);
    } catch {
      this.problem = 'Could not open the store. Open it and update Anima.';
    }
  }

  close(): void {
    this.#closedVersion = this.notice?.version ?? null;
    this.notice = null;
  }
}

import { SvelteMap } from 'svelte/reactivity';
import { ended, statusMessage, type ApplyStatus } from '$lib/hosting/compose/api';
import type { CatalogueCalls, CatalogueEntry } from '$lib/catalogue/api';

/** The line under the head of an entry while its install runs, and whether the install still runs. */
export interface InstallProgress {
  readonly line: string;
  readonly running: boolean;
}

const READ_AGAIN_MS = 2000;

const pause = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

/** Task H60: asks the hub to install an entry on a machine and follows the apply that it queued, one line for each entry. */
export class Installs {
  readonly #progress = new SvelteMap<string, InstallProgress>();

  constructor(
    private readonly calls: Pick<CatalogueCalls, 'install' | 'apply'>,
    private readonly wait: (ms: number) => Promise<void> = pause,
  ) {}

  of(entryId: string): InstallProgress | null {
    return this.#progress.get(entryId) ?? null;
  }

  /** A generated entry names the digest that the description showed (OD-HOST-50). */
  async start(entry: CatalogueEntry, deviceId: string): Promise<void> {
    if (this.of(entry.id)?.running === true) return;
    this.#set(entry.id, 'Asking the hub to install.', true);
    const digest = entry.tier === 'GENERATED' ? (entry.digests[0] ?? null) : null;
    const asked = await this.calls.install(entry.id, deviceId, digest);
    if (!asked.ok) this.#set(entry.id, asked.error.message, false);
    else if (asked.value.apply == null) this.#set(entry.id, asked.value.reason ?? 'The hub did not install the entry.', false);
    else await this.#follow(entry.id, asked.value.apply);
  }

  async #follow(entryId: string, queued: ApplyStatus): Promise<void> {
    let apply = queued;
    this.#set(entryId, statusMessage(apply), !ended(apply));
    while (!ended(apply)) {
      await this.wait(READ_AGAIN_MS);
      const read = await this.calls.apply(apply.id);
      if (!read.ok) return this.#set(entryId, read.error.message, false);
      if (read.value === null) return this.#set(entryId, 'The hub no longer has this install.', false);
      apply = read.value;
      this.#set(entryId, statusMessage(apply), !ended(apply));
    }
  }

  #set(entryId: string, line: string, running: boolean): void {
    this.#progress.set(entryId, { line, running });
  }
}

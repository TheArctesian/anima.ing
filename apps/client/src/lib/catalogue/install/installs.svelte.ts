import { SvelteMap } from 'svelte/reactivity';
import { ended, statusMessage, type ApplyStatus } from '$lib/hosting/compose/api';
import type { CatalogueCalls, CatalogueEntry } from '$lib/catalogue/api';

/** The line under the head of an entry while its install runs, and whether the install still runs. */
export interface InstallProgress {
  readonly line: string;
  readonly running: boolean;
  readonly apply?: ApplyStatus;
  readonly canRetryRead?: boolean;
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
    const current = this.of(entry.id);
    if (current?.running === true || current?.canRetryRead === true) return;
    this.#set(entry.id, 'Asking the hub to install.', true);
    const digest = entry.tier === 'GENERATED' ? (entry.digests[0] ?? null) : null;
    const asked = await this.calls.install(entry.id, deviceId, digest);
    if (!asked.ok) this.#set(entry.id, asked.error.message, false);
    else if (asked.value.apply == null) this.#set(entry.id, asked.value.reason ?? 'The hub did not install the entry.', false);
    else {
      this.#record(entry.id, asked.value.apply);
      await this.#follow(entry.id, asked.value.apply, true);
    }
  }

  /** Read the existing operation again without issuing a replacement install. */
  async retryRead(entryId: string): Promise<void> {
    const current = this.of(entryId);
    if (current?.canRetryRead !== true || current.apply === undefined) return;
    this.#record(entryId, current.apply);
    await this.#follow(entryId, current.apply, false);
  }

  async #follow(entryId: string, queued: ApplyStatus, waitFirst: boolean): Promise<void> {
    let apply = queued;
    let wait = waitFirst;
    while (!ended(apply)) {
      if (wait) await this.wait(READ_AGAIN_MS);
      wait = true;
      const read = await this.calls.apply(apply.id);
      if (!read.ok) return this.#unavailable(entryId, apply, 'The latest status read failed.');
      if (read.value === null || !sameOperation(queued, read.value)) {
        return this.#unavailable(entryId, apply, 'This install has no readable status.');
      }
      apply = read.value;
      this.#record(entryId, apply);
    }
  }

  #record(entryId: string, apply: ApplyStatus): void {
    this.#progress.set(entryId, { line: statusMessage(apply), running: !ended(apply), apply });
  }

  #unavailable(entryId: string, apply: ApplyStatus, line: string): void {
    this.#progress.set(entryId, { line, running: false, apply, canRetryRead: true });
  }

  #set(entryId: string, line: string, running: boolean): void {
    this.#progress.set(entryId, { line, running });
  }
}

function sameOperation(first: ApplyStatus, latest: ApplyStatus): boolean {
  return first.id === latest.id && first.applicationId === latest.applicationId && first.deviceId === latest.deviceId;
}

import { SvelteMap } from 'svelte/reactivity';
import { ended, statusMessage, type ApplyStatus } from '$lib/hosting/compose/api';
import type { CatalogueCalls, CatalogueEntry, ShownValue, WebAddress } from '$lib/catalogue/api';
import { requirements } from '$lib/catalogue/plan/requirements';

/** The line under the head of an entry while its install runs, and whether the install still runs. */
export interface InstallProgress {
  readonly line: string;
  readonly running: boolean;
  readonly apply?: ApplyStatus;
  readonly incompatible?: boolean;
  readonly canRetryRead?: boolean;
}

/**
 * Task H288 (OD-HOST-127): the values that the hub showed one time for an install, kept only in the memory of this page
 * until Hide, and where to sign in with them: the web interfaces of the machine at a port that the entry publishes.
 */
export interface Shown {
  readonly values: readonly ShownValue[];
  readonly addresses: readonly WebAddress[];
}

const READ_AGAIN_MS = 2000;

const pause = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

/** Task H60: asks the hub to install an entry on a machine and follows the apply that it queued, one line for each entry. */
export class Installs {
  readonly #progress = new SvelteMap<string, InstallProgress>();
  readonly #shown = new SvelteMap<string, Shown>();
  /** The machine and the published ports of each install that showed values, until its address is read. */
  readonly #targets = new SvelteMap<string, { readonly deviceId: string; readonly ports: readonly number[] }>();

  constructor(
    private readonly calls: Pick<CatalogueCalls, 'install' | 'apply' | 'addresses'>,
    private readonly wait: (ms: number) => Promise<void> = pause,
  ) {}

  of(entryId: string): InstallProgress | null {
    return this.#progress.get(entryId) ?? null;
  }

  shownOf(entryId: string): Shown | null {
    return this.#shown.get(entryId) ?? null;
  }

  /** Drops the values from this page; the hub does not show them again. */
  hide(entryId: string): void {
    this.#shown.delete(entryId);
    this.#targets.delete(entryId);
  }

  /** A generated entry names the digest that the description showed (OD-HOST-50). */
  async start(entry: CatalogueEntry, deviceId: string): Promise<void> {
    const current = this.of(entry.id);
    if (current?.running === true || current?.canRetryRead === true) return;
    this.hide(entry.id);
    this.#set(entry.id, 'Asking the hub to install.', true);
    const digest = entry.tier === 'GENERATED' ? (entry.digests[0] ?? null) : null;
    const asked = await this.calls.install(entry.id, deviceId, digest);
    if (!asked.ok && asked.error.code === 'unserved') {
      // Never repeat a write without the one-time values required by H288.
      this.#progress.set(entry.id, { line: 'This hub does not support the install request.', running: false, incompatible: true });
    } else if (!asked.ok) this.#set(entry.id, asked.error.message, false);
    else if (asked.value.apply == null) this.#set(entry.id, asked.value.reason ?? 'The hub did not install the entry.', false);
    else {
      if (asked.value.shownOnce.length > 0) {
        this.#shown.set(entry.id, { values: asked.value.shownOnce, addresses: [] });
        this.#targets.set(entry.id, { deviceId, ports: publishedPorts(entry.composeFile) });
      }
      this.#record(entry.id, asked.value.apply);
      await this.#follow(entry.id, asked.value.apply, true);
      await this.#locate(entry.id);
    }
  }

  /** Read the existing operation again without issuing a replacement install. */
  async retryRead(entryId: string): Promise<void> {
    const current = this.of(entryId);
    if (current?.canRetryRead !== true || current.running || current.apply === undefined) return;
    // Keep the last confirmed values and the focused retry button while the read is pending.
    this.#progress.set(entryId, { ...current, running: true, line: 'Reading the latest status.' });
    await this.#follow(entryId, current.apply, false);
    await this.#locate(entryId);
  }

  /** After a done apply: the web interfaces that it added on the machine, at a port that the entry publishes. */
  async #locate(entryId: string): Promise<void> {
    const target = this.#targets.get(entryId);
    const shown = this.#shown.get(entryId);
    if (target === undefined || shown === undefined || this.of(entryId)?.apply?.state !== 'done' || this.calls.addresses === undefined) return;
    this.#targets.delete(entryId);
    const read = await this.calls.addresses(target.deviceId);
    if (!read.ok || this.#shown.get(entryId) !== shown) return;
    this.#shown.set(entryId, { ...shown, addresses: read.value.filter((address) => target.ports.includes(portOf(address.url))) });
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

function publishedPorts(file: string): number[] {
  return (requirements(file)?.publishedPorts ?? []).filter((port) => port.protocol === 'tcp').map((port) => port.port);
}

function portOf(url: string): number {
  try {
    const address = new URL(url);
    return address.port === '' ? (address.protocol === 'https:' ? 443 : 80) : Number(address.port);
  } catch {
    return -1;
  }
}

function sameOperation(first: ApplyStatus, latest: ApplyStatus): boolean {
  return first.id === latest.id && first.applicationId === latest.applicationId && first.deviceId === latest.deviceId;
}

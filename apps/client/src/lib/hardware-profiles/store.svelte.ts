import type { HardwareProfile, HardwareProfileCalls } from './api';

export type ReadStatus = 'idle' | 'loading' | 'ready' | 'failed';

/** The hub reads the profiles from its own program (AOS-051), so the list is read once when the page opens and again only on request. */
export class HardwareProfileStore {
  status = $state<ReadStatus>('idle');
  problem = $state('');
  profiles = $state.raw<readonly HardwareProfile[]>([]);
  #generation = 0;

  constructor(private readonly calls: HardwareProfileCalls) {}

  /** The fixed text of the hub: the profiles are for Anima OS only. */
  get notice(): string {
    return this.profiles[0]?.notice ?? '';
  }

  /** Reads the list; an answer to an earlier read is dropped. */
  async load(): Promise<void> {
    const generation = ++this.#generation;
    this.status = 'loading';
    const result = await this.calls.profiles();
    if (generation !== this.#generation) return;
    if (!result.ok) {
      this.problem = result.error.message;
      this.status = 'failed';
      return;
    }
    this.profiles = result.value;
    this.problem = '';
    this.status = 'ready';
  }
}

/** The words of a list for a cell, or None when it is empty. */
export function listed(words: readonly string[]): string {
  return words.length === 0 ? 'None' : words.join(', ');
}

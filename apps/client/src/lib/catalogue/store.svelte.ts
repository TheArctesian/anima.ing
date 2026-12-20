import type { CatalogueCalls, CatalogueEntry } from './api';
import { grouped, tierCounts, type ClassChoice, type Group, type TierChoice } from './entry';
import { Installs } from './install/installs.svelte';
import { SvelteMap } from 'svelte/reactivity';
import type { MachineHardware, MachinePlatform } from './runs';

export type ReadStatus = 'idle' | 'loading' | 'ready' | 'failed';

/** The hub reads the catalogue from its own binary, so it is read when first opened and again only on request (H38). */
export class CatalogueStore {
  status = $state<ReadStatus>('idle');
  problem = $state('');
  entries = $state.raw<readonly CatalogueEntry[]>([]);
  selected = $state<string | null>(null);
  search = $state('');
  /** The tier that the list shows (OD-HOST-50). */
  tier = $state<TierChoice>('ALL');
  classChoice = $state<ClassChoice>('ALL');
  tag = $state('');
  /** HOST-060: the hardware of each machine that sent it; a machine with none is not refused for it. */
  hardware = $state.raw<ReadonlyMap<string, MachineHardware>>(new SvelteMap());
  /** Why the hardware did not load, in the words of the hub; empty when it did. */
  hardwareProblem = $state('');
  /** HOST-064 (task H315): the processor fit of the shown entry on each machine that the hub answered for. */
  platforms = $state.raw<ReadonlyMap<string, MachinePlatform>>(new SvelteMap());
  #platformRead = 0;
  /** When the list last loaded, in milliseconds since the epoch (HSE-021). */
  readAt = $state<number | null>(null);
  #generation = 0;
  /** The installs that this view asked for (task H60). */
  readonly installs: Installs;

  constructor(private readonly calls: CatalogueCalls) {
    this.installs = new Installs(calls);
  }

  overrideAvailable(entryId: string): Promise<boolean> | undefined {
    return this.calls.overrides?.(entryId);
  }

  plan(entryId: string, deviceId: string): ReturnType<CatalogueCalls['plan']> {
    return this.calls.plan(entryId, deviceId);
  }

  get shown(): CatalogueEntry | null {
    return this.entries.find((entry) => entry.id === this.selected) ?? null;
  }

  /** Grouped by category (H39). */
  get groups(): Group<CatalogueEntry>[] {
    return grouped(this.entries, this.search, this.tier, { classChoice: this.classChoice, tag: this.tag });
  }

  /** How many entries each choice of the tier holds, before the search. */
  get counts(): Record<TierChoice, number> {
    return tierCounts(this.entries);
  }

  get unfiltered(): boolean {
    return this.search.trim() === '' && this.tier === 'ALL' && this.classChoice === 'ALL' && this.tag === '';
  }

  clearFilters(): void {
    this.search = '';
    this.tier = 'ALL';
    this.classChoice = 'ALL';
    this.tag = '';
  }

  move(step: number): void {
    const shown = this.groups.flatMap((group) => group.entries);
    if (shown.length === 0) return;
    const at = shown.findIndex((entry) => entry.id === this.selected);
    const next = at === -1 ? 0 : Math.min(Math.max(at + step, 0), shown.length - 1);
    this.selected = shown[next]?.id ?? null;
  }

  /** Reads the list; an answer to an earlier read is dropped. */
  async load(): Promise<void> {
    const generation = ++this.#generation;
    this.status = 'loading';
    const [result, hardware] = await Promise.all([this.calls.entries(), this.calls.hardware?.()]);
    if (generation !== this.#generation) return;
    if (hardware !== undefined) {
      this.hardware = hardware.ok ? hardware.value : new SvelteMap();
      this.hardwareProblem = hardware.ok ? '' : hardware.error.message;
    }
    if (!result.ok) {
      this.problem = result.error.message;
      this.status = 'failed';
      return;
    }
    this.entries = result.value;
    this.problem = '';
    this.status = 'ready';
    this.readAt = Date.now();
  }

  /** Reads the processor fit of an entry on the machines; an answer to an earlier read is dropped. */
  async readPlatforms(entryId: string, deviceIds: readonly string[]): Promise<void> {
    const read = ++this.#platformRead;
    this.platforms = new SvelteMap();
    const found = await this.calls.platforms?.(entryId, deviceIds);
    if (read === this.#platformRead && found !== undefined) this.platforms = found;
  }

  async open(): Promise<void> {
    if (this.status === 'idle') await this.load();
  }

  select(id: string | null): void {
    this.selected = id;
  }
}

import type { HubCalls, HubRepository, HubSettings, ModelHubScope, ModelHubSort } from './api';

export type ReadStatus = 'idle' | 'loading' | 'ready' | 'failed';

/**
 * The Hugging Face page of Hosting (task L1-NEW-browse of compute-plan.md; LIBM-004): the search text, where it looks, the
 * order, the results, the featured list of Anima, the selected repository, and its add to the library. Each text of a
 * result comes from Hugging Face and is shown only as text (MCP-008).
 */
export class HubStore {
  status = $state<ReadStatus>('idle');
  problem = $state('');
  text = $state('');
  scope = $state<ModelHubScope>('APPROVED');
  sort = $state<ModelHubSort>('DOWNLOADS');
  results = $state.raw<readonly HubRepository[]>([]);
  readAt = $state<string | null>(null);
  leftOut = $state(0);
  settings = $state.raw<HubSettings>({ featured: [], community: false, inLibrary: {} });
  selected = $state('');
  /** Why the last add or setting change did not happen, in the hub's words. */
  refusal = $state('');
  adding = $state(false);

  #generation = 0;

  constructor(private readonly calls: HubCalls) {}

  get repository(): HubRepository | undefined {
    return this.results.find((each) => each.repository === this.selected);
  }

  /** The featured repositories that the results hold, in the order of the featured list. */
  get featured(): readonly HubRepository[] {
    return this.settings.featured.flatMap((name) => this.results.filter((each) => each.repository === name));
  }

  /** The results that are not featured. */
  get others(): readonly HubRepository[] {
    return this.results.filter((each) => !each.featured);
  }

  /** The name of the library model of a repository, or null when it is not in the library. */
  modelOf(repository: string): string | null {
    return this.settings.inLibrary[repository.toLowerCase()] ?? null;
  }

  /** Reads the settings, then searches. */
  async load(): Promise<void> {
    const settings = await this.calls.settings();
    if (!settings.ok) return this.#fail(settings.error.message);
    this.settings = settings.value;
    await this.search();
  }

  /** Searches with the text, the scope and the sort; an answer to an earlier search is dropped. */
  async search(): Promise<void> {
    const generation = ++this.#generation;
    this.status = 'loading';
    const result = await this.calls.search(this.text.trim(), this.scope, this.sort);
    if (generation !== this.#generation) return;
    if (!result.ok) return this.#fail(result.error.message);
    this.results = result.value.repositories;
    this.readAt = result.value.readAt;
    this.leftOut = result.value.organisationsLeftOut;
    this.problem = '';
    this.status = 'ready';
    if (this.repository === undefined) this.selected = this.results[0]?.repository ?? '';
  }

  /** Turns the community search on or off; only a person can (D-23). Off sends the search back to the approved list. */
  async setCommunity(on: boolean): Promise<boolean> {
    this.refusal = '';
    const result = await this.calls.setCommunity(on);
    if (!result.ok) {
      this.refusal = result.error.message;
      return false;
    }
    this.settings = { ...this.settings, community: result.value };
    if (!result.value && this.scope === 'COMMUNITY') {
      this.scope = 'APPROVED';
      await this.search();
    }
    return true;
  }

  /**
   * Reads the selected repository into the library (LIBM-004); the name of the model, or null with the refusal. `untrusted` is
   * true only after the person confirmed an organisation that is not on the trusted list.
   */
  async add(repository: string, untrusted = false): Promise<string | null> {
    this.refusal = '';
    this.adding = true;
    const result = await this.calls.add(repository, untrusted);
    this.adding = false;
    if (!result.ok) {
      this.refusal = result.error.message;
      return null;
    }
    this.settings = { ...this.settings, inLibrary: { ...this.settings.inLibrary, [repository.toLowerCase()]: result.value } };
    return result.value;
  }

  #fail(message: string): void {
    this.problem = message;
    this.status = 'failed';
  }
}

/** A count in short words: 9.0M, 6.1K, 300. */
export function shortCount(count: number): string {
  if (count >= 1_000_000) return `${(count / 1_000_000).toFixed(1)}M`;
  if (count >= 1_000) return `${(count / 1_000).toFixed(1)}K`;
  return String(count);
}

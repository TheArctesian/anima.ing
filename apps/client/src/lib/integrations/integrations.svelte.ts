import type { BotsState } from '$lib/code/bots/bots.svelte';
import type { HubSignIns } from '$lib/code/bots/runner/sign-ins.svelte';
import type { Provider } from '$lib/devices/own-cloud/api';
import type { OwnCloudState } from '$lib/devices/own-cloud/own-cloud.svelte';
import type { ReadingAccounts } from '$lib/library/accounts/reading.svelte';
import type { SourcesStore } from '$lib/sources/store.svelte';
import { agentRows, cloudRows, type Integration, readingRows, sourceRows } from './list';

interface Parts {
  readonly bots: BotsState;
  readonly signIns: HubSignIns;
  readonly sources: SourcesStore;
  readonly cloud: OwnCloudState;
  readonly reading: ReadingAccounts;
  /** Whether the extension Library is on: the hub gives the reading accounts only then (EXT-002). */
  readonly library: () => boolean;
}

/** A part of the page that the hub did not give, in words (ITG-013). */
export interface Unread {
  readonly part: string;
  readonly message: string;
}

/** Each account that the hub uses at a different service (ITG-001). The parts are read apart, so one that fails leaves the others. */
export class IntegrationsState {
  readonly bots: BotsState;
  readonly signIns: HubSignIns;
  readonly sources: SourcesStore;
  readonly cloud: OwnCloudState;
  readonly reading: ReadingAccounts;
  readonly #library: () => boolean;
  providers = $state.raw<readonly Provider[]>([]);
  loading = $state(true);
  #providersProblem = $state<string | null>(null);

  constructor(parts: Parts) {
    this.bots = parts.bots;
    this.signIns = parts.signIns;
    this.sources = parts.sources;
    this.cloud = parts.cloud;
    this.reading = parts.reading;
    this.#library = parts.library;
  }

  readonly rows = $derived.by(() => [
    ...agentRows({ signIns: this.signIns.list, bots: this.bots.list, nodes: this.bots.nodes }),
    ...sourceRows(this.sources.sources),
    ...cloudRows({ providers: this.providers, accounts: this.cloud.accounts, servers: this.cloud.servers }),
    ...(this.#library() ? readingRows(this.reading.list) : []),
  ]);

  readonly unread = $derived.by((): readonly Unread[] => {
    const cloud = this.#providersProblem ?? this.cloud.problem?.message ?? null;
    const parts: readonly (readonly [string, string | null])[] = [
      ['the coding agents', this.signIns.problem ?? this.bots.problem],
      ['the sources', this.sources.status === 'failed' ? this.sources.loadProblem : null],
      ['the clouds', cloud],
      ['the reading accounts', this.#library() ? this.reading.problem : null],
    ];
    return parts.flatMap(([part, message]) => (message === null ? [] : [{ part, message }]));
  });

  /** How many accounts the hub has of a source or a reading service; null while it did not say. */
  accountsOf({ kind, key }: Integration): number | null {
    if (kind === 'reading') return this.reading.list?.filter((account) => account.provider === key).length ?? null;
    if (kind === 'source') return this.sources.status === 'ready' ? this.sources.rows.filter((account) => account.sourceKey === key).length : null;
    return null;
  }

  async load(): Promise<void> {
    this.loading = true;
    const reading = this.#library() ? this.reading.load() : undefined;
    await Promise.all([this.bots.load(), this.signIns.load(), this.sources.ensureLoaded(), this.cloud.load(), this.#loadProviders(), reading]);
    this.loading = false;
  }

  stop(): void {
    this.sources.stop();
  }

  async #loadProviders(): Promise<void> {
    const answer = await this.cloud.api.providers();
    if (answer.ok) this.providers = answer.value;
    this.#providersProblem = answer.ok ? null : answer.error.message;
  }
}

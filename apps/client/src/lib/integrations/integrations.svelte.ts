import type { BotsState } from '$lib/code/bots/bots.svelte';
import type { HubSignIns } from '$lib/code/bots/runner/sign-ins.svelte';
import type { Provider } from '$lib/devices/own-cloud/api';
import type { OwnCloudState } from '$lib/devices/own-cloud/own-cloud.svelte';
import type { SourcesStore } from '$lib/sources/store.svelte';
import { agentRows, cloudRows, sourceRows } from './list';

interface Parts {
  readonly bots: BotsState;
  readonly signIns: HubSignIns;
  readonly sources: SourcesStore;
  readonly cloud: OwnCloudState;
}

/** A part of the page that the hub did not give, in words (ITG-013). */
export interface Unread {
  readonly part: string;
  readonly message: string;
}

/** Each account that the hub uses at a different service (ITG-001). The three parts are read apart, so one that fails leaves the others. */
export class IntegrationsState {
  readonly bots: BotsState;
  readonly signIns: HubSignIns;
  readonly sources: SourcesStore;
  readonly cloud: OwnCloudState;
  providers = $state.raw<readonly Provider[]>([]);
  loading = $state(true);
  #providersProblem = $state<string | null>(null);

  constructor(parts: Parts) {
    this.bots = parts.bots;
    this.signIns = parts.signIns;
    this.sources = parts.sources;
    this.cloud = parts.cloud;
  }

  readonly rows = $derived.by(() => [
    ...agentRows({ signIns: this.signIns.list, bots: this.bots.list, nodes: this.bots.nodes }),
    ...sourceRows(this.sources.sources),
    ...cloudRows({ providers: this.providers, accounts: this.cloud.accounts, servers: this.cloud.servers }),
  ]);

  readonly unread = $derived.by((): readonly Unread[] => {
    const cloud = this.#providersProblem ?? this.cloud.problem?.message ?? null;
    const parts: readonly (readonly [string, string | null])[] = [
      ['the coding agents', this.signIns.problem ?? this.bots.problem],
      ['the sources', this.sources.status === 'failed' ? this.sources.loadProblem : null],
      ['the clouds', cloud],
    ];
    return parts.flatMap(([part, message]) => (message === null ? [] : [{ part, message }]));
  });

  async load(): Promise<void> {
    this.loading = true;
    await Promise.all([this.bots.load(), this.signIns.load(), this.sources.ensureLoaded(), this.cloud.load(), this.#loadProviders()]);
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

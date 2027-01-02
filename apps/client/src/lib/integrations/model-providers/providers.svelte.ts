import { needsNewerHub } from '$lib/hub/hub';
import type { ModelsApi } from './api';
import { belongsTo, type ModelProvider, knownProvider } from './known';

/** The model providers that the hub holds. It holds names, never a key. */
export class ModelProviders {
  /** Null until the first read. */
  list = $state.raw<readonly ModelProvider[] | null>(null);
  /** False for a hub that is older than the providers: then the page has no row for them. */
  served = $state(false);
  problem = $state<string | null>(null);

  constructor(readonly api: ModelsApi) {}

  of(key: string): readonly ModelProvider[] {
    const service = knownProvider(key);
    return service === undefined ? [] : (this.list?.filter((each) => belongsTo(service, each)) ?? []);
  }

  async load(): Promise<void> {
    const read = await this.api.list();
    this.served = read.ok || !needsNewerHub(read.error);
    if (read.ok) this.list = read.value;
    this.problem = read.ok || !this.served ? null : read.error.message;
  }
}

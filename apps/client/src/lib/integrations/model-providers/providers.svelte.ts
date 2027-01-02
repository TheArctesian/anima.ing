import { graphql } from '$lib/hub/generated';
import type { ConnectModelUpstreamInput } from '$lib/hub/generated/graphql';
import { field, type Hub, needsNewerHub } from '$lib/hub/hub';
import { belongsTo, type ModelProvider, knownProvider } from './known';

const Providers = graphql(`query ModelProviders { modelUpstreams { name kind place models connectedAt } }`);
const Catalogue = graphql(`query ModelProviderCatalogue($name: String!, $search: String!) { modelUpstreamCatalogue(name: $name, search: $search) }`);
const Connect = graphql(`mutation ModelProviderConnect($input: ConnectModelUpstreamInput!) { connectModelUpstream(input: $input) { name } }`);
const Offer = graphql(`mutation ModelProviderOffer($name: String!, $models: [String!]!) { setModelUpstreamModels(name: $name, models: $models) { name } }`);
const Disconnect = graphql(`mutation ModelProviderDisconnect($name: String!) { disconnectModelUpstream(name: $name) }`);

/**
 * The providers of cloud models that the person connected (MGW-016 to MGW-022). It holds names, never a key. Each change
 * is for a person only, and a caller loads the list again after it.
 */
export class ModelProviders {
  /** Null until the first read. */
  list = $state.raw<readonly ModelProvider[] | null>(null);
  /** False for a hub that is older than the providers: then the page has no row for them. */
  served = $state(false);
  problem = $state<string | null>(null);

  constructor(private readonly hub: Pick<Hub, 'request'>) {}

  of(key: string): readonly ModelProvider[] {
    const service = knownProvider(key);
    return service === undefined ? [] : (this.list?.filter((each) => belongsTo(service, each)) ?? []);
  }

  async load(): Promise<void> {
    const read = await field(this.hub, Providers, 'modelUpstreams', {});
    this.served = read.ok || !needsNewerHub(read.error);
    if (read.ok) this.list = read.value;
    this.problem = read.ok || !this.served ? null : read.error.message;
  }

  /** At most 200 names. The hub asks the provider each time. */
  catalogue(name: string, search: string) {
    return field(this.hub, Catalogue, 'modelUpstreamCatalogue', { name, search });
  }

  /** The hub asks the provider with the key, seals it and never gives it back. */
  connect(input: ConnectModelUpstreamInput) {
    return field(this.hub, Connect, 'connectModelUpstream', { input });
  }

  offer(name: string, models: readonly string[]) {
    return field(this.hub, Offer, 'setModelUpstreamModels', { name, models: [...models] });
  }

  disconnect(name: string) {
    return field(this.hub, Disconnect, 'disconnectModelUpstream', { name });
  }
}

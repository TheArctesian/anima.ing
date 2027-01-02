import { graphql } from '$lib/hub/generated';
import type { ConnectModelUpstreamInput } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The providers of cloud models that the person connected (MGW-016 to MGW-022). An older hub answers the read with `unserved`.

const Providers = graphql(`query ModelProviders { modelUpstreams { name kind place models connectedAt } }`);
const Catalogue = graphql(`query ModelProviderCatalogue($name: String!, $search: String!) { modelUpstreamCatalogue(name: $name, search: $search) }`);
const Connect = graphql(`mutation ModelProviderConnect($input: ConnectModelUpstreamInput!) { connectModelUpstream(input: $input) { name } }`);
const Offer = graphql(`mutation ModelProviderOffer($name: String!, $models: [String!]!) { setModelUpstreamModels(name: $name, models: $models) { name } }`);
const Disconnect = graphql(`mutation ModelProviderDisconnect($name: String!) { disconnectModelUpstream(name: $name) }`);

function pick<T, K extends keyof T>(result: HubResult<T>, key: K): HubResult<T[K]> {
  return result.ok ? { ok: true, value: result.value[key] } : result;
}

/** Each change is for a person only. A caller reads the list again after it. */
export function modelsApi(hub: Pick<Hub, 'request'>) {
  return {
    list: async () => pick(await hub.request(Providers, {}), 'modelUpstreams'),
    /** At most 200 names. The hub asks the provider each time. */
    catalogue: async (name: string, search: string) => pick(await hub.request(Catalogue, { name, search }), 'modelUpstreamCatalogue'),
    /** The hub asks the provider with the key, seals it and never gives it back. */
    connect: async (input: ConnectModelUpstreamInput) => pick(await hub.request(Connect, { input }), 'connectModelUpstream'),
    offer: async (name: string, models: readonly string[]) => pick(await hub.request(Offer, { name, models: [...models] }), 'setModelUpstreamModels'),
    disconnect: async (name: string) => pick(await hub.request(Disconnect, { name }), 'disconnectModelUpstream'),
  };
}

export type ModelsApi = ReturnType<typeof modelsApi>;

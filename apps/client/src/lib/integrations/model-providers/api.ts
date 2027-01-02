import { graphql } from '$lib/hub/generated';

// The questions about the providers of cloud models (MGW-016 to MGW-022, CQ-045).

export const Providers = graphql(`query ModelProviders { modelUpstreams { name kind place models connectedAt } }`);
export const Catalogue = graphql(`query ModelProviderCatalogue($name: String!, $search: String!) { modelUpstreamCatalogue(name: $name, search: $search) }`);
export const Connect = graphql(`mutation ModelProviderConnect($input: ConnectModelUpstreamInput!) { connectModelUpstream(input: $input) { name } }`);
export const Offer = graphql(`mutation ModelProviderOffer($name: String!, $models: [String!]!) { setModelUpstreamModels(name: $name, models: $models) { name } }`);
export const Disconnect = graphql(`mutation ModelProviderDisconnect($name: String!) { disconnectModelUpstream(name: $name) }`);

import { graphql } from '$lib/hub/generated';
import type {
  CloudAccountLimitsInput,
  CloudAccountOptionsQuery,
  CloudAccountsQuery,
  CloudFoundServersQuery,
  CloudProvidersQuery,
  CloudServerEndInput,
  CloudServersOrderQuery,
  CloudServersPlanInput,
  CloudServersPlanQuery,
  CloudServersQuery,
  ConnectCloudAccountInput,
  CreateCloudServerInput,
  CreateCloudServersInput,
  ImportCloudServerInput,
  ImportCloudServerMutation,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const CloudProviders = graphql(`
  query CloudProviders {
    cloudProviders {
      key
      name
      fields { key label secret file required pasted help link choices { value label } }
      setups { choice page steps rights command }
    }
  }
`);

/** For a hub from before one paste could connect an account (CVM-036). */
const CloudProvidersBefore = graphql(`
  query CloudProvidersBefore {
    cloudProviders {
      key
      name
      fields { key label secret file required help link choices { value label } }
    }
  }
`);

const CloudAccounts = graphql(`
  query CloudAccounts {
    cloudAccounts { id label state fault currency monthlyLimit mostServers monthlyCost unpricedServers provider { key name sizedByHand } }
  }
`);

const CloudAccountOptions = graphql(`
  query CloudAccountOptions($account: ID!) {
    cloudAccountOptions(account: $account) {
      currency
      locations { id name }
      types { id name cores memoryMb diskGb prices { location hourly monthly } }
      images { id name location }
      sshKeys { id name }
    }
  }
`);

const CloudServers = graphql(`
  query CloudServers {
    cloudServers { id name providerId imported location type state fault takesInstall deleteAt idleMinutes endFault device { id } account { id label provider { name } } }
  }
`);

const CloudFoundServers = graphql(`
  query CloudFoundServers($account: ID!) {
    cloudFoundServers(account: $account) { id name suggestedName location type state device { id name } }
  }
`);

/** Its answer holds an install code: never logged (LOG-007). */
const ImportCloudServer = graphql(`
  mutation ImportCloudServer($input: ImportCloudServerInput!) {
    importCloudServer(input: $input) { install { line code expiresAt } }
  }
`);

const ForgetCloudServer = graphql(`
  mutation ForgetCloudServer($id: ID!) {
    forgetCloudServer(id: $id)
  }
`);

const ConnectCloudAccount = graphql(`
  mutation ConnectCloudAccount($input: ConnectCloudAccountInput!) {
    connectCloudAccount(input: $input) { id }
  }
`);

const DisconnectCloudAccount = graphql(`
  mutation DisconnectCloudAccount($id: ID!) {
    disconnectCloudAccount(id: $id)
  }
`);

const SetCloudAccountLimits = graphql(`
  mutation SetCloudAccountLimits($id: ID!, $input: CloudAccountLimitsInput!) {
    setCloudAccountLimits(id: $id, input: $input) { id }
  }
`);

const SetCloudServerEnd = graphql(`
  mutation SetCloudServerEnd($id: ID!, $input: CloudServerEndInput!) {
    setCloudServerEnd(id: $id, input: $input) { id }
  }
`);

const CreateCloudServer = graphql(`
  mutation CreateCloudServer($input: CreateCloudServerInput!) {
    createCloudServer(input: $input) { id }
  }
`);

const CloudServersPlan = graphql(`
  query CloudServersPlan($input: CloudServersPlanInput!) {
    cloudServersPlan(input: $input) { order names monthlyEach monthly refusal account { currency monthlyLimit } }
  }
`);

const CloudServersOrder = graphql(`
  query CloudServersOrder($id: ID!) {
    cloudServersOrder(id: $id) { id lines { name state fault server { id state fault takesInstall device { id } } } }
  }
`);

const CreateCloudServers = graphql(`
  mutation CreateCloudServers($input: CreateCloudServersInput!) {
    createCloudServers(input: $input) { id }
  }
`);

const RetryCloudServers = graphql(`
  mutation RetryCloudServers($order: ID!) {
    retryCloudServers(order: $order) { id }
  }
`);

const DeleteCloudServer = graphql(`
  mutation DeleteCloudServer($id: ID!, $confirm: String!) {
    deleteCloudServer(id: $id, confirm: $confirm)
  }
`);

type ToldProvider = CloudProvidersQuery['cloudProviders'][number];
type ToldField = ToldProvider['fields'][number];
export type Setup = ToldProvider['setups'][number];
/** What a person gives to connect an account. An older hub gives no `setups` and no `pasted` (CVM-036). */
export type Provider = Omit<ToldProvider, 'setups' | 'fields'> & {
  readonly setups?: readonly Setup[];
  readonly fields: readonly (Omit<ToldField, 'pasted'> & Partial<Pick<ToldField, 'pasted'>>)[];
};
export type Account = CloudAccountsQuery['cloudAccounts'][number];
export type Options = CloudAccountOptionsQuery['cloudAccountOptions'];
export type Server = CloudServersQuery['cloudServers'][number];
export type FoundServer = CloudFoundServersQuery['cloudFoundServers'][number];
export type Plan = CloudServersPlanQuery['cloudServersPlan'];
export type Ordered = CloudServersOrderQuery['cloudServersOrder'];
export type Install = NonNullable<ImportCloudServerMutation['importCloudServer']['install']>;

function mapValue<T, U>(result: HubResult<T>, pick: (value: T) => U): HubResult<U> {
  return result.ok ? { ok: true, value: pick(result.value) } : result;
}

/** The person's own cloud accounts, which the hub keeps, and the servers in them (CVM-030). */
export function cloudApi(hub: Pick<Hub, 'request'>) {
  return {
    providers: async (): Promise<HubResult<readonly Provider[]>> => {
      const answer = await hub.request(CloudProviders, {});
      if (answer.ok || answer.error.code !== 'unserved') return mapValue(answer, (value) => value.cloudProviders);
      return mapValue(await hub.request(CloudProvidersBefore, {}), (value) => value.cloudProviders);
    },
    accounts: async (): Promise<HubResult<readonly Account[]>> => mapValue(await hub.request(CloudAccounts, {}), (value) => value.cloudAccounts),
    options: async (account: string): Promise<HubResult<Options>> => mapValue(await hub.request(CloudAccountOptions, { account }), (value) => value.cloudAccountOptions),
    servers: async (): Promise<HubResult<readonly Server[]>> => mapValue(await hub.request(CloudServers, {}), (value) => value.cloudServers),
    found: async (account: string): Promise<HubResult<readonly FoundServer[]>> => mapValue(await hub.request(CloudFoundServers, { account }), (value) => value.cloudFoundServers),
    /** Null for a server that is a device already. */
    import: async (input: ImportCloudServerInput): Promise<HubResult<Install | null>> => mapValue(await hub.request(ImportCloudServer, { input }), (value) => value.importCloudServer.install ?? null),
    forget: async (id: string): Promise<HubResult<string>> => mapValue(await hub.request(ForgetCloudServer, { id }), (value) => value.forgetCloudServer),
    connect: async (input: ConnectCloudAccountInput): Promise<HubResult<string>> => mapValue(await hub.request(ConnectCloudAccount, { input }), (value) => value.connectCloudAccount.id),
    disconnect: async (id: string): Promise<HubResult<string>> => mapValue(await hub.request(DisconnectCloudAccount, { id }), (value) => value.disconnectCloudAccount),
    limit: async (id: string, input: CloudAccountLimitsInput): Promise<HubResult<string>> => mapValue(await hub.request(SetCloudAccountLimits, { id, input }), (value) => value.setCloudAccountLimits.id),
    end: async (id: string, input: CloudServerEndInput): Promise<HubResult<string>> => mapValue(await hub.request(SetCloudServerEnd, { id, input }), (value) => value.setCloudServerEnd.id),
    create: async (input: CreateCloudServerInput): Promise<HubResult<string>> => mapValue(await hub.request(CreateCloudServer, { input }), (value) => value.createCloudServer.id),
    plan: async (input: CloudServersPlanInput): Promise<HubResult<Plan>> => mapValue(await hub.request(CloudServersPlan, { input }), (value) => value.cloudServersPlan),
    /** The same order a second time makes nothing more, so it is safe to send again after no answer (CVM-034). */
    createSeveral: async (input: CreateCloudServersInput): Promise<HubResult<string>> => mapValue(await hub.request(CreateCloudServers, { input }), (value) => value.createCloudServers.id),
    ordered: async (id: string): Promise<HubResult<Ordered>> => mapValue(await hub.request(CloudServersOrder, { id }), (value) => value.cloudServersOrder),
    retry: async (order: string): Promise<HubResult<string>> => mapValue(await hub.request(RetryCloudServers, { order }), (value) => value.retryCloudServers.id),
    delete: async (id: string, confirm: string): Promise<HubResult<string>> => mapValue(await hub.request(DeleteCloudServer, { id, confirm }), (value) => value.deleteCloudServer),
  };
}

export type CloudApi = ReturnType<typeof cloudApi>;

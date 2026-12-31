import { graphql } from '$lib/hub/generated';
import type {
  DnsAccountsQuery,
  DnsChangeInput,
  DnsChangesQuery,
  DnsDomainsQuery,
  DnsRecordsQuery,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The fragments are only read by codegen, which inlines them into the documents that spread them.
void graphql(`
  fragment DnsAccountFields on DnsAccount {
    id label fault connectedAt
    provider { key name }
  }
`);

void graphql(`
  fragment DnsContentFields on DnsRecordContent {
    kind name value ttl proxied
  }
`);

void graphql(`
  fragment DnsChangeFields on DnsChange {
    id account domain domainName action digest state fault byPerson expiresAt
    before { ...DnsContentFields }
    after { ...DnsContentFields }
  }
`);

const ACCOUNTS = graphql(`
  query DnsAccounts {
    dnsProviders { key name tokenLink }
    dnsAccounts { ...DnsAccountFields }
  }
`);

const DOMAINS = graphql(`
  query DnsDomains($account: ID!) {
    dnsDomains(account: $account) { id name state owner }
  }
`);

const RECORDS = graphql(`
  query DnsRecords($account: ID!, $domain: ID!) {
    dnsRecords(account: $account, domain: $domain) {
      id madeByAnima
      content { ...DnsContentFields }
    }
  }
`);

const CHANGES = graphql(`
  query DnsChanges {
    dnsChanges { ...DnsChangeFields }
  }
`);

const CHANGE = graphql(`
  query DnsChange($id: ID!) {
    dnsChange(id: $id) { ...DnsChangeFields }
  }
`);

const CONNECT = graphql(`
  mutation ConnectDnsAccount($input: ConnectDnsAccountInput!) {
    connectDnsAccount(input: $input) { ...DnsAccountFields }
  }
`);

const DISCONNECT = graphql(`
  mutation DisconnectDnsAccount($id: ID!) {
    disconnectDnsAccount(id: $id)
  }
`);

const PREPARE = graphql(`
  mutation PrepareDnsChange($input: DnsChangeInput!) {
    prepareDnsChange(input: $input) { ...DnsChangeFields }
  }
`);

const APPROVE = graphql(`
  mutation ApproveDnsChange($input: ApproveDnsChangeInput!) {
    approveDnsChange(input: $input) { ...DnsChangeFields }
  }
`);

export type DnsProvider = DnsAccountsQuery['dnsProviders'][number];
export type DnsAccount = DnsAccountsQuery['dnsAccounts'][number];
export type DnsDomain = DnsDomainsQuery['dnsDomains'][number];
export type DnsRecord = DnsRecordsQuery['dnsRecords'][number];
export type DnsChange = DnsChangesQuery['dnsChanges'][number];
export type WantedChange = DnsChangeInput;

/** The token goes to the hub and nowhere else: no answer holds it (LOG-007). */
export interface NewConnection {
  readonly provider: string;
  readonly token: string;
  /** The account that gets this token in place of its own. */
  readonly replaces: string | null;
}

export interface DnsCalls {
  accounts(): Promise<HubResult<DnsAccountsQuery>>;
  domains(account: string): Promise<HubResult<readonly DnsDomain[]>>;
  records(account: string, domain: string): Promise<HubResult<readonly DnsRecord[]>>;
  /** The changes that wait for an approval. */
  changes(): Promise<HubResult<readonly DnsChange[]>>;
  change(id: string): Promise<HubResult<DnsChange>>;
  connect(connection: NewConnection): Promise<HubResult<DnsAccount>>;
  disconnect(id: string): Promise<HubResult<unknown>>;
  /** Writes nothing at the provider. */
  prepare(change: WantedChange): Promise<HubResult<DnsChange>>;
  /** Writes exactly the change that the person saw: the hub compares its digest. */
  approve(change: Pick<DnsChange, 'id' | 'digest'>, totpCode: string | null): Promise<HubResult<DnsChange>>;
}

async function part<T, P>(answer: Promise<HubResult<T>>, take: (value: T) => P): Promise<HubResult<P>> {
  const result = await answer;
  return result.ok ? { ok: true, value: take(result.value) } : result;
}

/** The hub asks the provider before it answers, and one list there can take 45 seconds. */
const PROVIDER_TIME_MS = 120_000;

export function dnsApi(hub: Pick<Hub, 'request'>): DnsCalls {
  return {
    accounts: () => hub.request(ACCOUNTS, {}),
    domains: (account) => part(hub.request(DOMAINS, { account }, PROVIDER_TIME_MS), (value) => value.dnsDomains),
    records: (account, domain) => part(hub.request(RECORDS, { account, domain }, PROVIDER_TIME_MS), (value) => value.dnsRecords),
    changes: () => part(hub.request(CHANGES, {}), (value) => value.dnsChanges),
    change: (id) => part(hub.request(CHANGE, { id }, PROVIDER_TIME_MS), (value) => value.dnsChange),
    connect: (input) => part(hub.request(CONNECT, { input }, PROVIDER_TIME_MS), (value) => value.connectDnsAccount),
    disconnect: (id) => hub.request(DISCONNECT, { id }, PROVIDER_TIME_MS),
    prepare: (input) => part(hub.request(PREPARE, { input }, PROVIDER_TIME_MS), (value) => value.prepareDnsChange),
    approve: ({ id, digest }, totpCode) => part(hub.request(APPROVE, { input: { id, digest, totpCode } }, PROVIDER_TIME_MS), (value) => value.approveDnsChange),
  };
}

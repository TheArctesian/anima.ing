import { graphql } from '$lib/hub/generated';
import type { HostingIngressInspectQuery, HostingIngressPrepareMutation } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const Inspect = graphql(`
  query HostingIngressInspect($connection: ID!, $request: ID) {
    hostingDomainIngress(connectionId: $connection, requestId: $request) {
      connectionId
      zone
      modes { mode available reason }
      current { id state mode revision record { kind value } configurationMatches guidanceState }
      proposal { id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState }
      dnsProof
      originReachability
      certificate
      serving
    }
  }
`);

const Prepare = graphql(`
  mutation HostingIngressPrepare($input: HostingDomainIngressInput!) {
    prepareHostingDomainIngress(input: $input) {
      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState
    }
  }
`);

const Select = graphql(`
  mutation HostingIngressSelect($input: HostingDomainIngressSelection!) {
    selectHostingDomainIngress(input: $input) {
      id connectionId zone mode state record { kind value } digest expectedRevision revision reviewPath expiresAt configurationMatches guidanceState
    }
  }
`);

export type Ingress = NonNullable<HostingIngressInspectQuery['hostingDomainIngress']>;
export type IngressProposal = HostingIngressPrepareMutation['prepareHostingDomainIngress'];

export function ingressApi(hub: Pick<Hub, 'request'>) {
  return {
    inspect: (connection: string, request: string | null) => hub.request(Inspect, { connection, request }),
    prepare: (connectionId: string, expectedRevision: number | null) => hub.request(Prepare, { input: { connectionId, mode: 'MANUAL_DNS', expectedRevision } }),
    select: ({ connectionId, id, digest, expectedRevision }: IngressProposal) => hub.request(Select, { input: { connectionId, requestId: id, digest, expectedRevision } }),
  };
}

/** The browser review can open only this Hub and the exact scoped proposal. */
export function ingressAddress(origin: string, proposal: IngressProposal): string | null {
  const uuid = /^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/u;
  const { connectionId, id, reviewPath } = proposal;
  if (!uuid.test(connectionId) || !uuid.test(id) || reviewPath !== `/hosting/routes/domain/${connectionId}/ingress/${id}` || !URL.canParse(origin)) return null;
  const url = new URL(reviewPath, origin);
  return url.protocol === 'https:' || url.protocol === 'http:' ? url.href : null;
}

export function guidance(record: NonNullable<IngressProposal['record']> | null): string {
  return record === null ? 'Target unconfigured' : `${record.kind} ${record.value}`;
}

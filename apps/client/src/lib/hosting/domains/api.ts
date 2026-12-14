import { graphql } from '$lib/hub/generated';
import type { HostingDomainStatusQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const Zones = graphql(`
  query HostingDomainZones {
    hostingDomainZones { id zone state }
  }
`);

const Status = graphql(`
  query HostingDomainStatus($id: ID!) {
    hostingDomainStatus(id: $id) {
      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason
    }
  }
`);

const Prepare = graphql(`
  mutation PrepareHostingDomain($input: HostingDomainInput!) {
    prepareHostingDomainConnection(input: $input) { id reviewPath }
  }
`);

const Select = graphql(`
  mutation SelectHostingDomainZone($id: ID!, $zone: String!) {
    selectHostingDomainZone(id: $id, zone: $zone) {
      id zone proposedZone state expiresAt reviewPath selectedAt lastVerifiedAt account capabilities credentialExpiresAt reconnectReason
    }
  }
`);

export type Domain = NonNullable<HostingDomainStatusQuery['hostingDomainStatus']>;

export function readDomains(hub: Pick<Hub, 'request'>) {
  return {
    list: () => hub.request(Zones, {}),
    status: (id: string) => hub.request(Status, { id }),
    prepare: (zone: string) => hub.request(Prepare, { input: { provider: 'MANUAL', ...(zone.trim() === '' ? {} : { zone }) } }),
    select: (id: string, zone: string) => hub.request(Select, { id, zone }),
  };
}

/** The Hub only supplies a relative review path bound to this exact opaque ID. */
export function reviewAddress(origin: string, path: string, id: string): string | null {
  if (!/^[\da-f-]{36}$/u.test(id) || path !== `/hosting/routes/domain/${id}` || !URL.canParse(origin)) return null;
  const url = new URL(path, origin);
  return url.protocol === 'https:' || url.protocol === 'http:' ? url.href : null;
}

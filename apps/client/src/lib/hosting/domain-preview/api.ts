import { graphql } from '$lib/hub/generated';
import type { HostingWildcardPreviewQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const Preview = graphql(`
  query HostingWildcardPreview($connection: ID!, $revision: Int!) {
    hostingDomainWildcardPreview(connectionId: $connection, expectedIngressRevision: $revision) {
      connectionId
      zone
      ingressRevision
      digest
      state
      action
      desired { owner kind value ttlSeconds }
      evidence { ownership wildcard apex explicitRecords delegation originReachability certificateCoverage serving }
    }
  }
`);

export type WildcardPreview = NonNullable<HostingWildcardPreviewQuery['hostingDomainWildcardPreview']>;

export function wildcardApi(hub: Pick<Hub, 'request'>) {
  return (connection: string, revision: number) => hub.request(Preview, { connection, revision });
}

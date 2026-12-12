import { graphql } from '$lib/hub/generated';
import type { HostingRecordedApplicationSourceQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const SOURCE = graphql(`
  query HostingRecordedApplicationSource($applicationId: ID!) {
    applicationSource(applicationId: $applicationId) {
      applicationId repository path branch commit follow pending held checkedAt problem
    }
  }
`);

export type RecordedSource = NonNullable<HostingRecordedApplicationSourceQuery['applicationSource']>;

export interface SourceCalls {
  read(applicationId: string): Promise<HubResult<RecordedSource | null>>;
}

export function sourceApi(hub: Pick<Hub, 'request'>): SourceCalls {
  return {
    read: async (applicationId) => {
      const result = await hub.request(SOURCE, { applicationId });
      return result.ok ? { ok: true, value: result.value.applicationSource } : result;
    },
  };
}

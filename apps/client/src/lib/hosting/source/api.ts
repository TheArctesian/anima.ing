import { graphql } from '$lib/hub/generated';
import type { HostingAppliedRepositorySourceQuery, HostingRecordedApplicationSourceQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const SOURCE = graphql(`
  query HostingRecordedApplicationSource($applicationId: ID!) {
    applicationSource(applicationId: $applicationId) {
      applicationId repository path branch commit follow pending held checkedAt problem
    }
  }
`);

export type RecordedSource = NonNullable<HostingRecordedApplicationSourceQuery['applicationSource']>;
export type AppliedRepositorySource = NonNullable<HostingAppliedRepositorySourceQuery['applicationAppliedSource']>;

const APPLIED = graphql(`
  query HostingAppliedRepositorySource($applicationId: ID!, $deviceId: ID!) {
    applicationAppliedSource(applicationId: $applicationId, deviceId: $deviceId) {
      commit settledAt
    }
  }
`);

export type ReadApplied = (applicationId: string, deviceId: string) => Promise<HubResult<AppliedRepositorySource | null>>;

export interface SourceCalls {
  read(applicationId: string): Promise<HubResult<RecordedSource | null>>;
  readApplied?: ReadApplied;
}

export function sourceApi(hub: Pick<Hub, 'request'>): SourceCalls {
  return {
    read: async (applicationId) => {
      const result = await hub.request(SOURCE, { applicationId });
      return result.ok ? { ok: true, value: result.value.applicationSource } : result;
    },
    readApplied: async (applicationId, deviceId) => {
      const result = await hub.request(APPLIED, { applicationId, deviceId });
      return result.ok ? { ok: true, value: result.value.applicationAppliedSource } : result;
    },
  };
}

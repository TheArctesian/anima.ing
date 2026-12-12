import { graphql } from '$lib/hub/generated';
import type { HostingApplyRecoveryInput, HostingApplyRecoveryPageQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const RECOVERY = graphql(`query HostingApplyRecoveryPage($input: HostingApplyRecoveryInput!) {
  hostingApplyRecovery(input: $input) {
    rows { operationId requestId applicationId deviceId queuedAt source state failure observedHealth }
    nextCursor
  }
}`);

export type RecoveryPage = HostingApplyRecoveryPageQuery['hostingApplyRecovery'];
export type RecoveryRow = RecoveryPage['rows'][number];

export function recoveryApi(hub: Pick<Hub, 'request'>): (input: HostingApplyRecoveryInput) => Promise<HubResult<HostingApplyRecoveryPageQuery>> {
  return (input) => hub.request(RECOVERY, { input });
}

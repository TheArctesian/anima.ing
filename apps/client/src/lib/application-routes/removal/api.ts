import { graphql } from '$lib/hub/generated';
import type {
  HostingRouteRemovalApproval,
  HostingRouteRemovalRequestFieldsFragment,
  ReviewHostingRouteRemovalQuery,
} from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

graphql(`fragment HostingRouteRemovalRequestFields on HostingRouteRemovalRequest {
  id revision expiresAt reviewPath state blocker receipt { routeId removedAt }
}`);

const REVIEW = graphql(`query ReviewHostingRouteRemoval($id: ID!) {
  hostingRouteRemovalReview(id: $id) {
    request { ...HostingRouteRemovalRequestFields }
    target {
      routeId name kind access applicationId deviceId port listenPort protocol redirectHost waitsFor localRecords
    }
    reviewDigest
    issue
  }
}`);

const APPROVE = graphql(`mutation ApproveExactHostingRouteRemoval($input: HostingRouteRemovalApproval!) {
  approveHostingRouteRemoval(input: $input) { ...HostingRouteRemovalRequestFields }
}`);

const VERIFY = graphql(`query VerifyRemovedHostingRoute($id: ID!) {
  applicationRoute(id: $id) { id }
}`);

export type RemovalReview = NonNullable<ReviewHostingRouteRemovalQuery['hostingRouteRemovalReview']>;
export type RemovalTarget = NonNullable<RemovalReview['target']>;
export type RemovalReceipt = NonNullable<HostingRouteRemovalRequestFieldsFragment['receipt']>;

export function acceptedRemoval(
  next: HostingRouteRemovalRequestFieldsFragment | null,
  expected: Pick<HostingRouteRemovalRequestFieldsFragment, 'id' | 'revision'>,
  routeId: string,
): next is HostingRouteRemovalRequestFieldsFragment & { receipt: RemovalReceipt } {
  return next?.state === 'REMOVED'
    && next.id === expected.id
    && next.revision === expected.revision
    && next.receipt?.routeId === routeId;
}

export function routeRemovalApi(hub: Pick<Hub, 'request'>) {
  return {
    read: (id: string) => hub.request(REVIEW, { id }),
    approve: (input: HostingRouteRemovalApproval) => hub.request(APPROVE, { input }),
    verify: (id: string) => hub.request(VERIFY, { id }),
  };
}

import { graphql } from '$lib/hub/generated';
import type {
  HostingRouteCheckApprovalInput,
  HostingRouteCheckReviewFieldsFragment,
  SavedProofForReviewQuery,
} from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

graphql(`fragment HostingRouteCheckReviewFields on HostingRouteCheckRequest {
  id revision expiresAt state blocker routeId name kind access applicationId deviceId
  port listenPort protocol rule
  receipt { routeId checkedAt observation proof failedReads waitsFor }
}`);

const REVIEW = graphql(`query ReviewHostingRouteCheck($id: ID!) {
  hostingRouteCheckReview(id: $id) { ...HostingRouteCheckReviewFields }
}`);

const PROOF = graphql(`query SavedProofForReview($id: ID!) {
  applicationRoute(id: $id) {
    id name kind access applicationId deviceId port listenPort protocol proof checkedAt
  }
}`);

const APPROVE = graphql(`mutation ApproveHostingRouteCheck($input: HostingRouteCheckApprovalInput!) {
  approveHostingRouteCheck(input: $input) { ...HostingRouteCheckReviewFields }
}`);

export type Review = HostingRouteCheckReviewFieldsFragment;
export type SavedProof = NonNullable<SavedProofForReviewQuery['applicationRoute']>;

export function proofReviewApi(hub: Pick<Hub, 'request'>) {
  return {
    review: (id: string) => hub.request(REVIEW, { id }),
    saved: (id: string) => hub.request(PROOF, { id }),
    approve: (input: HostingRouteCheckApprovalInput) => hub.request(APPROVE, { input }),
  };
}

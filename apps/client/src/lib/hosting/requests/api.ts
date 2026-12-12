import { graphql } from '$lib/hub/generated';
import type { HostingApprovalInput, HostingReviewQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const REVIEW = graphql(`query HostingReview($id: ID!) {
  hostingReview(id: $id) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }
}`);

const APPROVE = graphql(`mutation ApproveHostingReview($input: HostingApprovalInput!) {
  approveHostingRequest(input: $input) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }
}`);

export type Review = NonNullable<HostingReviewQuery['hostingReview']>;

export function reviewApi(hub: Pick<Hub, 'request'>) {
  return {
    read: (id: string) => hub.request(REVIEW, { id }),
    approve: (input: HostingApprovalInput) => hub.request(APPROVE, { input }),
  };
}

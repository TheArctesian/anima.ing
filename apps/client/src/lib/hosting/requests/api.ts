import { graphql } from '$lib/hub/generated';
import type { HostingApprovalInput, HostingReviewQuery, HostingInstallObservationQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const REVIEW = graphql(`query HostingReview($id: ID!) {
  hostingReview(id: $id) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }
}`);

const APPROVE = graphql(`mutation ApproveHostingReview($input: HostingApprovalInput!) {
  approveHostingRequest(input: $input) { id entryId entryName entryVersion deviceId deviceName recipeRevision revision state blocker expiresAt needsOpenToNetwork jobId applicationId jobState }
}`);

const APPLY = graphql(`query HostingInstallObservation($id: ID!) {
  applicationApply(id: $id) { id applicationId deviceId state health }
}`);

export type Review = NonNullable<HostingReviewQuery['hostingReview']>;
export type InstallObservation = NonNullable<HostingInstallObservationQuery['applicationApply']>;

export function reviewApi(hub: Pick<Hub, 'request'>) {
  return {
    read: (id: string) => hub.request(REVIEW, { id }),
    approve: (input: HostingApprovalInput) => hub.request(APPROVE, { input }),
    install: async (target: Pick<Review, 'jobId' | 'applicationId' | 'deviceId'>): Promise<InstallObservation | null> => {
      if (target.jobId === null || target.applicationId === null) return null;
      const result = await hub.request(APPLY, { id: target.jobId });
      const apply = result.ok ? result.value.applicationApply : null;
      return apply?.id === target.jobId && apply.applicationId === target.applicationId && apply.deviceId === target.deviceId
        ? apply
        : null;
    },
  };
}

import { graphql } from '$lib/hub/generated';
import type { HostingRouteApprovalInput, HostingRouteRequestReviewFieldsFragment } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

graphql(`fragment HostingRouteRequestReviewFields on HostingRouteRequest {
  id revision expiresAt state blocker name applicationId deviceId deviceName
  publishedPort access sameSiteAsHub routeId waitsFor
}`);

const REVIEW = graphql(`query ReviewPrivateHostingRoute($id: ID!) {
  hostingRouteReview(id: $id) { ...HostingRouteRequestReviewFields }
}`);

const APPROVE = graphql(`mutation RegisterPrivateHostingRoute($input: HostingRouteApprovalInput!) {
  approveHostingRouteRequest(input: $input) { ...HostingRouteRequestReviewFields }
}`);

export type Review = HostingRouteRequestReviewFieldsFragment;

export function routeReviewApi(hub: Pick<Hub, 'request'>) {
  return {
    read: (id: string) => hub.request(REVIEW, { id }),
    approve: (input: HostingRouteApprovalInput) => hub.request(APPROVE, { input }),
  };
}

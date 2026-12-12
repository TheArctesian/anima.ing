import { graphql } from '$lib/hub/generated';
import type {
  DeviceThresholdApprovalForReviewMutation,
  DeviceThresholdMachineAlertsQuery,
  DeviceThresholdRequestReviewQuery,
} from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

// The Hub admits one bounded threshold root with no fragments in each operation.
const ALERTS = graphql(`query DeviceThresholdMachineAlerts($device: ID!) {
  deviceThresholdAlerts(deviceId: $device) {
    id revision metric thresholdBasisPoints muteUntil deliveryMuted
    incident { id openedWindowEnd }
    evidence { state windowEnd observedAt expectedSlots observedSlots minuteMeansPercent }
  }
}`);

const REVIEW = graphql(`query DeviceThresholdRequestReview($id: ID!) {
  deviceThresholdReview(requestId: $id) {
    request { id deviceId ruleId ruleRevision revision operation state expiresAt }
    metric previousThresholdBasisPoints proposedThresholdBasisPoints
    previousMuteUntil proposedMuteUntil destinationIds approvalIntent
  }
}`);

const APPROVE = graphql(`mutation DeviceThresholdApprovalForReview($id: ID!, $revision: ID!, $intent: String!) {
  approveDeviceThresholdChange(requestId: $id, expectedRevision: $revision, approvalIntent: $intent) {
    id deviceId ruleId ruleRevision revision operation state expiresAt
  }
}`);

export type DeviceThresholdAlert = DeviceThresholdMachineAlertsQuery['deviceThresholdAlerts'][number];
export type DeviceThresholdReview = DeviceThresholdRequestReviewQuery['deviceThresholdReview'];
export type DeviceThresholdReceipt = DeviceThresholdApprovalForReviewMutation['approveDeviceThresholdChange'];

export function thresholdApi(hub: Pick<Hub, 'request'>) {
  return {
    alerts: (device: string) => hub.request(ALERTS, { device }),
    review: (id: string) => hub.request(REVIEW, { id }),
    approve: (id: string, revision: string, intent: string) => hub.request(APPROVE, { id, revision, intent }),
  };
}

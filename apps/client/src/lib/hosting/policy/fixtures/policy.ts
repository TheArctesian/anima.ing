import type { HostingComputePoliciesQuery } from '../../../hub/generated/graphql';

type ComputePolicy = HostingComputePoliciesQuery['devicePolicies'][number];

export const POLICY_DEVICE = 'm-pop';

export const POLICY: ComputePolicy = {
  device: { id: POLICY_DEVICE },
  memorySharePercent: 70,
  diskSharePercent: 80,
  quietHours: { start: '22:00', end: '07:00', timeZone: 'America/Los_Angeles' },
  mainsOnly: true,
  idleOnly: true,
  localOnly: false,
  isDefault: false,
  takesModelWork: false,
  stopReason: 'SWITCH_OFF',
};

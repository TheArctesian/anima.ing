import { graphql } from '$lib/hub/generated';
import type { DevicePolicyInput, HostingComputePoliciesQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const POLICIES = graphql(`
  query HostingComputePolicies {
    devicePolicies {
      ...HostingComputePolicy
    }
  }
`);

const SET = graphql(`
  mutation HostingSetComputePolicy($deviceId: ID!, $input: DevicePolicyInput!) {
    setDevicePolicy(deviceId: $deviceId, input: $input) {
      ...HostingComputePolicy
    }
  }
`);

graphql(`
  fragment HostingComputePolicy on DevicePolicy {
    device { id }
    memorySharePercent
    diskSharePercent
    quietHours { start end timeZone }
    mainsOnly
    idleOnly
    localOnly
    isDefault
    takesModelWork
    stopReason
  }
`);

export type ComputePolicy = HostingComputePoliciesQuery['devicePolicies'][number];
export type ComputePolicyInput = DevicePolicyInput;

export interface ComputePolicyCalls {
  show(deviceId: string): Promise<HubResult<ComputePolicy | null>>;
  set(deviceId: string, input: ComputePolicyInput): Promise<HubResult<ComputePolicy>>;
}

export function computePolicyApi(hub: Pick<Hub, 'request'>): ComputePolicyCalls {
  return {
    show: async (deviceId) => {
      const result = await hub.request(POLICIES, {});
      return result.ok ? { ok: true, value: result.value.devicePolicies.find((policy) => policy.device.id === deviceId) ?? null } : result;
    },
    set: async (deviceId, input) => {
      const result = await hub.request(SET, { deviceId, input });
      return result.ok ? { ok: true, value: result.value.setDevicePolicy } : result;
    },
  };
}

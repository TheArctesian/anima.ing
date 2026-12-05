import { graphql } from '$lib/hub/generated';
import type { AdoptedApplyInput, HostingAdoptedApplyStatusQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const QUEUE = graphql(`
  mutation HostingQueueAdoptedApply($input: AdoptedApplyInput!) {
    queueAdoptedApply(input: $input) { id deviceId project action pull state reason health }
  }
`);
const STATUS = graphql(`
  query HostingAdoptedApplyStatus($id: ID!) {
    adoptedApply(id: $id) { id deviceId project action pull state reason health }
  }
`);

export type AdoptedStatus = NonNullable<HostingAdoptedApplyStatusQuery['adoptedApply']>;

/** Task H16 (HOST-031, K10 Section 6.4.7): the hub queues an up, stop or restart of a project adopted at the machine. */
export interface AdoptedCalls {
  queue(input: AdoptedApplyInput): Promise<HubResult<AdoptedStatus>>;
  status(id: string): Promise<HubResult<AdoptedStatus | null>>;
}

export function adoptedApi(hub: Pick<Hub, 'request'>): AdoptedCalls {
  return {
    queue: async (input) => {
      const result = await hub.request(QUEUE, { input });
      return result.ok ? { ok: true, value: result.value.queueAdoptedApply } : result;
    },
    status: async (id) => {
      const result = await hub.request(STATUS, { id });
      return result.ok ? { ok: true, value: result.value.adoptedApply ?? null } : result;
    },
  };
}

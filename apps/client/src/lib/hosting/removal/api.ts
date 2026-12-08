import { graphql } from '$lib/hub/generated';
import type { ApplicationRemoveInput, HostingRemovalStatusQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const QUEUE = graphql(`
  mutation HostingQueueRemoval($input: ApplicationRemoveInput!) {
    queueApplicationRemove(input: $input) {
      id applicationId deviceId state reason volumes images
      removed { containers { count } networks { count } volumes { count } images { count } }
    }
  }
`);
const STATUS = graphql(`
  query HostingRemovalStatus($id: ID!) {
    applicationRemove(id: $id) {
      id applicationId deviceId state reason volumes images
      removed { containers { count } networks { count } volumes { count } images { count } }
    }
  }
`);

export type RemovalStatus = NonNullable<HostingRemovalStatusQuery['applicationRemove']>;

/** Task H6 (K10 Section 6.4.8): the hub queues the removal of an application that Anima installed. */
export interface RemovalCalls {
  queue(input: ApplicationRemoveInput): Promise<HubResult<RemovalStatus>>;
  status(id: string): Promise<HubResult<RemovalStatus | null>>;
}

export function removalApi(hub: Pick<Hub, 'request'>): RemovalCalls {
  return {
    queue: async (input) => {
      const result = await hub.request(QUEUE, { input });
      return result.ok ? { ok: true, value: result.value.queueApplicationRemove } : result;
    },
    status: async (id) => {
      const result = await hub.request(STATUS, { id });
      return result.ok ? { ok: true, value: result.value.applicationRemove ?? null } : result;
    },
  };
}

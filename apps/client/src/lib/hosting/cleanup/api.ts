import { graphql } from '$lib/hub/generated';
import type { DockerPruneInput, HostingPruneStatusQuery } from '$lib/hub/generated/graphql';
import type { ContainerStorage } from '$lib/containers/api';
import type { Hub, HubResult } from '$lib/hub/hub';

const QUEUE = graphql(`
  mutation HostingQueuePrune($input: DockerPruneInput!) {
    queueDockerPrune(input: $input) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }
  }
`);
const STATUS = graphql(`
  query HostingPruneStatus($id: ID!) {
    dockerPrune(id: $id) { id deviceId state reason what removed { containers { count } networks { count } images { count } } }
  }
`);

export type PruneStatus = NonNullable<HostingPruneStatusQuery['dockerPrune']>;

/** The clean-up of a machine (HOST-023, task H11): only an operator session queues it. */
export interface CleanUpCalls {
  queue(input: DockerPruneInput): Promise<HubResult<PruneStatus>>;
  status(id: string): Promise<HubResult<PruneStatus | null>>;
  /** HOST-020: what Docker says each kind of thing takes and how much a clean-up can free. */
  storage(machineId: string): Promise<HubResult<ContainerStorage>>;
}

export function cleanUpApi(hub: Pick<Hub, 'request'>, storage: CleanUpCalls['storage']): CleanUpCalls {
  return {
    queue: async (input) => {
      const result = await hub.request(QUEUE, { input });
      return result.ok ? { ok: true, value: result.value.queueDockerPrune } : result;
    },
    status: async (id) => {
      const result = await hub.request(STATUS, { id });
      return result.ok ? { ok: true, value: result.value.dockerPrune ?? null } : result;
    },
    storage,
  };
}

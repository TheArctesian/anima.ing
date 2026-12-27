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

interface PendingCleanup {
  readonly what: DockerPruneInput['what'];
  readonly result: Promise<HubResult<PruneStatus>>;
}

// Machines and Storage share the shell's Hub. Signing in starts a new shell, even for the same address.
type Session = Pick<Hub, 'request'>;
const submissions = new WeakMap<Session, Map<string, PendingCleanup>>();

/** The clean-up of a machine (HOST-023, task H11): only an operator session queues it. */
export interface CleanUpCalls {
  pending(machineId: string): PendingCleanup | undefined;
  queue(input: DockerPruneInput): Promise<HubResult<PruneStatus>>;
  status(id: string): Promise<HubResult<PruneStatus | null>>;
  /** HOST-020: what Docker says each kind of thing takes and how much a clean-up can free. */
  storage(machineId: string): Promise<HubResult<ContainerStorage>>;
}

export function cleanUpApi(hub: Session, storage: CleanUpCalls['storage']): CleanUpCalls {
  const active = submissions.get(hub) ?? new Map<string, PendingCleanup>();
  submissions.set(hub, active);
  async function send(input: DockerPruneInput): Promise<HubResult<PruneStatus>> {
    const result = await hub.request(QUEUE, { input });
    return result.ok ? { ok: true, value: result.value.queueDockerPrune } : result;
  }
  return {
    pending: id => active.get(id),
    queue: async ({ deviceId, what }) => {
      if (active.has(deviceId)) {
        return { ok: false, error: { code: 'CONFLICT', message: 'A cleanup request is still pending for this machine.' } };
      }
      const result = send({ deviceId, what }).finally(() => active.delete(deviceId));
      active.set(deviceId, { what, result });
      return result;
    },
    status: async (id) => {
      const result = await hub.request(STATUS, { id });
      return result.ok ? { ok: true, value: result.value.dockerPrune ?? null } : result;
    },
    storage,
  };
}

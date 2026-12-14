import { SvelteMap } from 'svelte/reactivity';
import { graphql } from '$lib/hub/generated';
import type { ApplicationRemoveInput, HostingRemovalStatusQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';
import { observedMembers, type RemovalPlan } from './plan';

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

const MEMBERS = graphql(`
  query HostingRemovalMembers($deviceId: ID!) {
    containers(deviceId: $deviceId) { id name image managedApplicationId }
  }
`);

const ROUTES = graphql(`
  query HostingRemovalRoutes($applicationId: ID!) {
    applicationRoutes(applicationId: $applicationId) { id name applicationId deviceId }
  }
`);

export type RemovalStatus = NonNullable<HostingRemovalStatusQuery['applicationRemove']>;

export type RemovalTarget = Pick<RemovalStatus, 'applicationId' | 'deviceId' | 'volumes' | 'images'>;
export type RemovalSubmission =
  | { readonly kind: 'sending'; readonly target: RemovalTarget }
  | { readonly kind: 'unverified'; readonly target: RemovalTarget; readonly notice: string }
  | { readonly kind: 'known'; readonly target: RemovalTarget; readonly receipt: RemovalStatus };

/** Task H6 (K10 Section 6.4.8): the hub queues the removal of an application that Anima installed. */
export interface RemovalCalls {
  /** This Hub client session's current attempts, by the application ID the mutation accepts. */
  readonly submissions: Map<string, RemovalSubmission>;
  review(deviceId: string, applicationId: string): Promise<HubResult<RemovalPlan>>;
  queue(input: ApplicationRemoveInput): Promise<HubResult<RemovalStatus>>;
  status(id: string): Promise<HubResult<RemovalStatus | null>>;
}

export function removalApi(hub: Pick<Hub, 'request'>): RemovalCalls {
  return {
    submissions: new SvelteMap(),
    review: async (deviceId, applicationId) => {
      const members = await hub.request(MEMBERS, { deviceId });
      if (!members.ok) return members;
      const containers = observedMembers(members.value.containers, applicationId);
      if (containers.length === 0) {
        return { ok: false, error: { code: 'NOT_FOUND', message: 'No members of this managed application were observed on this device.' } };
      }
      const routes = await hub.request(ROUTES, { applicationId });
      if (!routes.ok) {
        return { ok: true, value: { containers, routeReferences: [], routeRead: 'unavailable' } };
      }
      const exact = routes.value.applicationRoutes.filter((item) => item.applicationId === applicationId && item.deviceId === deviceId);
      return { ok: true, value: {
        containers,
        routeReferences: exact.map(({ id, name }) => ({ id, name })),
        routeRead: exact.length === routes.value.applicationRoutes.length ? 'observed' : 'scope_mismatch',
      } };
    },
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

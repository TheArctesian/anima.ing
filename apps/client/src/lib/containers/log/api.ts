import { graphql } from '$lib/hub/generated';
import type { ContainerFollowPageMutation, StartContainerFollowMutation } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const START = graphql(`
  mutation StartContainerFollow($deviceId: ID!, $containerId: ID!, $requestId: ID!, $tail: Int!) {
    startContainerFollow(deviceId: $deviceId, containerId: $containerId, requestId: $requestId, tail: $tail) {
      followId deviceId containerId state expiresAt reason
    }
  }
`);

const STATUS = graphql(`
  query ContainerFollowStatus($requestId: ID!) {
    containerFollowStatus(requestId: $requestId) {
      followId deviceId containerId state expiresAt reason
    }
  }
`);

const PAGE = graphql(`
  mutation ContainerFollowPage($followId: ID!, $after: String) {
    pageContainerFollow(followId: $followId, after: $after) {
      receipt {
        followId
        deviceId
        containerId
        state
        expiresAt
        reason
      }
      entries {
        sequence
        text
        cut
      }
      gap {
        reason
        earliestSequence
      }
      nextCursor
    }
  }
`);

const STOP = graphql(`
  mutation StopContainerFollow($followId: ID!) {
    stopContainerFollow(followId: $followId) { followId state reason }
  }
`);

export type FollowReceipt = StartContainerFollowMutation['startContainerFollow'];
export type FollowPage = NonNullable<ContainerFollowPageMutation['pageContainerFollow']>;

export interface FollowCalls {
  readonly deviceId: string;
  start: (containerId: string, requestId: string, tail: number) => Promise<HubResult<FollowReceipt>>;
  status: (requestId: string) => Promise<HubResult<FollowReceipt | null>>;
  page: (followId: string, after: string | null) => Promise<HubResult<FollowPage | null>>;
  stop: (followId: string) => Promise<void>;
}

export function followApi(hub: Pick<Hub, 'request'>, deviceId: string): FollowCalls {
  return {
    deviceId,
    async start(containerId, requestId, tail) {
      const result = await hub.request(START, { deviceId, containerId, requestId, tail });
      return result.ok ? { ok: true, value: result.value.startContainerFollow } : result;
    },
    async status(requestId) {
      const result = await hub.request(STATUS, { requestId });
      return result.ok ? { ok: true, value: result.value.containerFollowStatus } : result;
    },
    async page(followId, after) {
      const result = await hub.request(PAGE, { followId, after });
      return result.ok ? { ok: true, value: result.value.pageContainerFollow } : result;
    },
    async stop(followId) {
      await hub.request(STOP, { followId });
    },
  };
}

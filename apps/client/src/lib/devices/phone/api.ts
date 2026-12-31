import { latestBeats, type Beat } from '$lib/checks/heartbeats';
import { graphql } from '$lib/hub/generated';
import type { Hub, HubResult } from '$lib/hub/hub';

const DeviceBeats = graphql(`
  query DeviceBeats($deviceId: ID!) {
    device(id: $deviceId) {
      id
      checks {
        id
        heartbeats(first: 50) {
          edges {
            node {
              at
              status
              responseTimeMs
            }
          }
        }
      }
    }
  }
`);

export async function deviceBeats(hub: Hub, deviceId: string): Promise<HubResult<readonly Beat[]>> {
  const result = await hub.request(DeviceBeats, { deviceId });
  return result.ok ? { ok: true, value: latestBeats(result.value.device?.checks ?? []) } : result;
}

export const requests = graphql(`
  query PhoneRequests($after: String) {
    agentThreads(state: "needs_you", after: $after) {
      nodes { id deviceId program title activityAt state }
      pageInfo { hasNextPage endCursor }
    }
  }
`);

export const problems = graphql(`
  query PhoneProblems($after: String) {
    devices(filter: { status: [DOWN, DEGRADED] }, after: $after) {
      edges { node { id name status expectedOfflineUntil checks { id name status paused lastHeartbeat { at } } } }
      pageInfo { hasNextPage endCursor }
    }
  }
`);

export const threadComputer = graphql(`
  query PhoneThreadComputer($thread: ID!, $device: ID!) {
    agentThread(id: $thread) { summary { id deviceId onHub } }
    device(id: $device) {
      id name kind os distribution
      ssh { enabled hostKey { fingerprintSha256 } }
      rdp { enabled }
      vnc { enabled }
    }
  }
`);

export const machines = graphql(`
  query PhoneMachines($after: String) {
    devices(after: $after) {
      edges { node { id name work { heldOffUntil } } }
      pageInfo { hasNextPage endCursor }
    }
  }
`);

export const failures = graphql(`
  query PhoneFailedJobs($after: String) {
    jobs(state: FAILED, first: 10, after: $after) {
      nodes { id deviceId type attempt endedAt changedAt }
      pageInfo { hasNextPage endCursor }
    }
  }
`);

export const failureDetail = graphql(`
  query PhoneFailedJob($id: ID!) {
    job(id: $id) {
      job { id state deviceId attempt type repository reason endedAt changedAt }
    }
  }
`);

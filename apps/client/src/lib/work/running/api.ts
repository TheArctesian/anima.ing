import { graphql } from '$lib/hub/generated';
import type { RunningWorkQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The fragment is only read by codegen, which inlines it into the document that spreads it.
void graphql(`
  fragment RunningJob on WorkJob {
    id
    type
    kind
    projectId
    repository
    state
    deviceId
    createdAt
    claimedAt
    placement
  }
`);

/**
 * Each work item that waits or runs, from the hub's one queue (PRO-052). K1 filters `jobs` by one state, so the
 * document asks once for each state that is not an end; the hub answers all five in one request.
 */
const RunningWork = graphql(`
  query RunningWork($first: Int) {
    queued: jobs(state: QUEUED, first: $first) {
      nodes {
        ...RunningJob
      }
    }
    claimed: jobs(state: CLAIMED, first: $first) {
      nodes {
        ...RunningJob
      }
    }
    preparing: jobs(state: PREPARING, first: $first) {
      nodes {
        ...RunningJob
      }
    }
    running: jobs(state: RUNNING, first: $first) {
      nodes {
        ...RunningJob
      }
    }
    finishing: jobs(state: FINISHING, first: $first) {
      nodes {
        ...RunningJob
      }
    }
  }
`);

/** One work item that waits or runs; `placement` and `repository` are untrusted text (SF-010, MCP-008). */
export type RunningJob = RunningWorkQuery['queued']['nodes'][number];

/** The most of each state that the bar asks for; K1 allows 1 to 100. */
const EACH_STATE = 20;

export interface RunningWorkApi {
  list(): Promise<HubResult<readonly RunningJob[]>>;
}

export function runningWorkApi(hub: Hub): RunningWorkApi {
  return {
    list: async () => {
      const result = await hub.request(RunningWork, { first: EACH_STATE });
      if (!result.ok) return result;
      const { queued, claimed, preparing, running, finishing } = result.value;
      return { ok: true, value: [queued, claimed, preparing, running, finishing].flatMap((page) => page.nodes) };
    },
  };
}

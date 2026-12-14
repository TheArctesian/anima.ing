import { graphql } from '$lib/hub/generated';
import type { HostingApplicationWorkQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const WORK = graphql(`
  query HostingApplicationWork($applicationId: ID!, $first: Int) {
    applicationWork(applicationId: $applicationId, first: $first, includeBack: true) {
      nodes { id kind state reason queuedAt endedAt actorName }
      pageInfo { hasNextPage }
    }
  }
`);

export type WorkEntry = HostingApplicationWorkQuery['applicationWork']['nodes'][number];

/** HOST-036: the applies, rollbacks and removals of one application, newest first, with the person who queued each. */
export interface HistoryCalls {
  work(applicationId: string): Promise<HubResult<readonly WorkEntry[]>>;
}

export function historyApi(hub: Pick<Hub, 'request'>): HistoryCalls {
  return {
    work: async (applicationId) => {
      const result = await hub.request(WORK, { applicationId, first: 10 });
      return result.ok ? { ok: true, value: result.value.applicationWork.nodes } : result;
    },
  };
}

import type { ThreadSummary } from '$lib/agent-threads/hub/api';
import type { Agents } from '../home';

export interface ThreadList {
  readonly nodes: readonly Pick<ThreadSummary, 'deviceId' | 'state'>[];
  readonly pageInfo: { readonly hasNextPage: boolean };
}

const WORKING: readonly string[] = ['starting', 'working'];
const RESTING: readonly string[] = ['idle', 'stopped'];

/** The threads of one machine. `complete` is false when a page is missing or a state is not one of K8. */
export function agents(list: ThreadList, deviceId: string): Agents {
  const states = list.nodes.filter((thread) => thread.deviceId === deviceId).map((thread) => thread.state);
  const working = states.filter((state) => WORKING.includes(state)).length;
  const waiting = states.filter((state) => state === 'needs_you').length;
  const resting = states.filter((state) => RESTING.includes(state)).length;
  return { working, waiting, complete: !list.pageInfo.hasNextPage && working + waiting + resting === states.length };
}

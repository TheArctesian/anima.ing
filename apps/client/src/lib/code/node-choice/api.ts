import { graphql } from '$lib/hub/generated';
import { readThisMachine } from '$lib/desktop/this-machine';
import type { Hub, HubResult } from '$lib/hub/hub';
import { osOfPlatform, type HereNode, type NodeDevice } from './nodes';

// The devices of the hub with their system and state, for the node chooser of the start question (TH182).
const CODE_NODES = graphql(`
  query CodeNodes {
    devices(first: 200) {
      edges {
        node {
          id
          name
          os
          status
        }
      }
    }
  }
`);

export interface NodeList {
  readonly here: HereNode;
  readonly devices: readonly NodeDevice[];
}

/** How the chooser reads the nodes; the page gives it, so a page with no hub shows no chooser. */
export type NodesRead = () => Promise<HubResult<NodeList>>;

/** The devices of the hub, and this computer's name when the shell has it (R-060). */
export async function readNodes(hub: Hub, platform: string): Promise<HubResult<NodeList>> {
  const [result, machine] = await Promise.all([hub.request(CODE_NODES, {}), readThisMachine(hub)]);
  if (!result.ok) return result;
  const here: HereNode = { name: machine?.name ?? null, os: machine?.os ?? osOfPlatform(platform) };
  return { ok: true, value: { here, devices: result.value.devices.edges.map((edge) => edge.node) } };
}

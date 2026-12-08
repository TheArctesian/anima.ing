import type { Connection, Hub, HubResult } from '$lib/hub/hub';
import { mobileCodeApi, type MobileCodeApi } from '../../mobile/api';
import { readInboxNodes } from '../../nodes/api';
import type { ListedNode } from './tag';

/** How the Code inbox reads the other nodes: the hub's threads and devices, and which device is this computer. */
export interface NodesRead {
  readonly api: MobileCodeApi;
  readonly nodes: () => Promise<HubResult<readonly ListedNode[]>>;
  /** The hub's ID of this computer's device; `null` while it is not found. */
  readonly here: () => string | null;
  readonly connection: () => Connection;
}

export function nodesRead(hub: Hub, here: () => string | null): NodesRead {
  return {
    api: mobileCodeApi(hub),
    nodes: async () => {
      const result = await readInboxNodes(hub);
      return result.ok ? { ok: true, value: result.value.map((node) => ({ ...node, distribution: node.distribution ?? null, here: node.id === here() })) } : result;
    },
    here,
    connection: () => hub.status.current.connection,
  };
}

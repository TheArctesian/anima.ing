import type { OperatingSystem, Status } from '$lib/hub/generated/graphql';

/** The node a thread runs on: its ID on the hub, its name, and whether it is this computer (TH183). */
export interface NodeTag {
  readonly id: string;
  readonly name: string;
  readonly here: boolean;
}

/** A node as the grouped list shows it: its mark and whether the hub sees it up. */
export interface ListedNode extends NodeTag {
  readonly os: OperatingSystem | null;
  readonly distribution: string | null;
  readonly status: Status | null;
}

/** The hub counts a node as down when its checks say so; any other state is not "down". */
export function isDown(node: Pick<ListedNode, 'status'>): boolean {
  return node.status === 'DOWN';
}

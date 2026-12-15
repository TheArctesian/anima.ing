import type { ClonePair } from "./pairs.ts";

export const LANES = ["hub", "client", "cli", "machine", "workspace"] as const;
export type Lane = (typeof LANES)[number];

const LANE_PREFIXES: [Lane, string[]][] = [
  ["hub", ["crates/hub/", "crates/anima-database/", "crates/anima-gateway/", "crates/guac-protocol/"]],
  ["client", ["apps/client/", "apps/desktop/", "design/"]],
  ["cli", ["crates/anima-cli/"]],
  ["machine", ["crates/daemon/", "crates/daemon-core/", "crates/anima-os-", "link/"]],
];

export function laneOf(path: string): Lane {
  const found = LANE_PREFIXES.find(([, prefixes]) => prefixes.some((prefix) => path.startsWith(prefix)));
  return found?.[0] ?? "workspace";
}

/** A pair belongs to the lane of the path that sorts first. */
export function pairLane(pair: ClonePair): Lane {
  return laneOf(pair.a);
}

export type LaneCounts = Record<Lane, number>;

export function countByLane(pairs: ClonePair[]): LaneCounts {
  const counts: LaneCounts = { hub: 0, client: 0, cli: 0, machine: 0, workspace: 0 };
  for (const pair of pairs) counts[pairLane(pair)]++;
  return counts;
}

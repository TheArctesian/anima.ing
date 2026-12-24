import { laneOf as countedLaneOf } from "../bench/count/counter.ts";
import type { ClonePair } from "./pairs.ts";

export const LANES = ["hub", "client", "cli", "machine", "workspace"] as const;
export type Lane = (typeof LANES)[number];

/** The lane owner is the counter of the run; its harness folder belongs to the workspace lane. */
export function laneOf(path: string): Lane {
  const lane = countedLaneOf(path);
  return lane === "harness" ? "workspace" : lane;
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

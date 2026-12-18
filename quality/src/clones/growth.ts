import { isRecord } from "../record.ts";
import type { Violation } from "../report.ts";
import { countByLane, LANES, pairLane, type LaneCounts } from "./lanes.ts";
import type { ClonePair } from "./pairs.ts";

const MAX_LISTED = 20;

const pairKey = (pair: ClonePair): string => `${pair.a}\0${pair.b}`;

function describe(pair: ClonePair): Violation {
  const share = Math.round(pair.overlap * 100);
  return {
    path: pair.a,
    signal: "clone-pair",
    detail: `and ${pair.b} are clones (${pair.shared} shared fingerprints, ${share}% of the smaller file): give the behaviour one owner`,
  };
}

/** FAS-014: a lane that holds more pairs than at the base fails, and the new pairs of that lane are named. */
export function cloneGrowth(base: ClonePair[], head: ClonePair[]): Violation[] {
  const before = countByLane(base);
  const after = countByLane(head);
  const known = new Set(base.map(pairKey));
  const violations: Violation[] = [];
  for (const lane of LANES) {
    if (after[lane] <= before[lane]) continue;
    const fresh = head.filter((pair) => pairLane(pair) === lane && !known.has(pairKey(pair)));
    violations.push(...fresh.slice(0, MAX_LISTED).map(describe));
    if (fresh.length > MAX_LISTED) {
      violations.push({ path: lane, signal: "clone-pair", detail: `and ${fresh.length - MAX_LISTED} more new pairs` });
    }
    violations.push({ path: lane, signal: "clone-lane", detail: `${after[lane]} pairs of changed files > ${before[lane]} at the merge base` });
  }
  return violations;
}

export class CloneRecordError extends Error {
  constructor(message: string) {
    super(`clones.json: ${message}`);
    this.name = "CloneRecordError";
  }
}

export function parseCloneRecord(text: string): LaneCounts {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new CloneRecordError("not valid JSON");
  }
  if (!isRecord(parsed)) throw new CloneRecordError("top level must be an object");
  const counts = { hub: 0, client: 0, cli: 0, machine: 0, workspace: 0 };
  for (const lane of LANES) {
    const value = parsed[lane];
    if (typeof value !== "number" || !Number.isInteger(value) || value < 0) {
      throw new CloneRecordError(`${lane} must be a non-negative integer`);
    }
    counts[lane] = value;
  }
  return counts;
}

/** The record only shrinks: a lane may not hold more than the record of the base. */
export function recordGrowth(base: LaneCounts, current: LaneCounts): Violation[] {
  return LANES.filter((lane) => current[lane] > base[lane]).map((lane) => ({
    path: "quality/clones.json",
    signal: "clone-record",
    detail: `${lane} ${current[lane]} > ${base[lane]}`,
  }));
}

export type RecordUpdate = { kind: "write"; next: LaneCounts } | { kind: "unchanged" } | { kind: "refused"; lanes: Violation[] };

/** `--update` writes the counts only when none went up and one went down; with no record yet it writes the first one. */
export function updatedRecord(record: LaneCounts | undefined, counts: LaneCounts): RecordUpdate {
  if (record === undefined) return { kind: "write", next: counts };
  const raised = recordGrowth(record, counts);
  if (raised.length > 0) return { kind: "refused", lanes: raised };
  return LANES.some((lane) => counts[lane] < record[lane]) ? { kind: "write", next: counts } : { kind: "unchanged" };
}

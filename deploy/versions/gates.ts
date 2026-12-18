// The checks of the version gates (U9) and how their results decide the gate. Pure.
import type { Cluster, Passwords } from "./database.ts";
import type { Programs } from "./programs.ts";

export interface Check {
  id: string;
  /** The requirements that the check proves, first in each message of the gate. */
  requirements: string;
  title: string;
}

export const CHECKS = {
  migration: { id: "rol-069", requirements: "ROL-069, ROL-064", title: "the previous hub answers within 1 s while the candidate migrates its database" },
  previousStarts: { id: "rol-034", requirements: "ROL-034", title: "the previous hub starts on the database that the candidate migrated: health, a read, and a push of a previous daemon" },
  previousHub: { id: "rol-037-previous-hub", requirements: "ROL-037", title: "the previous hub enrols a candidate daemon and accepts its push" },
  candidateHub: { id: "rol-037-candidate-hub", requirements: "ROL-037", title: "the candidate hub enrols a previous daemon, accepts its push, and accepts the push of a previous daemon enrolled before the update" },
  previousAgain: { id: "rol-070", requirements: "ROL-070", title: "the previous hub migrates and starts again on the database that the candidate migrated (the way back of R-189)" },
  dump: { id: "fnd-016-dump", requirements: "FND-016", title: "a dump of the previous release restores into an empty setup of the Compose layout; the candidate migrates it, starts and answers health" },
  copy: { id: "fnd-016-copy", requirements: "FND-016, ROL-054", title: "a copy of a stopped previous local hub passes the candidate check-copy, and the candidate local hub starts on it and answers health" },
} as const satisfies Record<string, Check>;

/**
 * A check whose failure on the code of today waits for the operator, because it would stop each
 * merge: it runs and reports, and the gate does not fail on it. The question is in the U9 row of
 * docs/plans/daemon-and-hub-update-plan.md. When it passes, remove it from this list.
 */
export const WAITING: ReadonlyMap<string, string> = new Map([
  [CHECKS.previousAgain.id, "ROL-070 is not built (task U30 of docs/plans/daemon-and-hub-update-plan.md): `anima-hub migrate` of the previous release refuses each ledger row that it does not know (U21 record, M13); decided (A): required when U30 is released"],
]);

export interface Verdict {
  check: Check;
  /** Undefined when the check passed. */
  failure?: string;
}

export interface Summary {
  lines: string[];
  exitCode: number;
}

function line(verdict: Verdict, waiting: ReadonlyMap<string, string>): string {
  const { check, failure } = verdict;
  const reason = waiting.get(check.id);
  if (failure === undefined) {
    const note = reason === undefined ? "" : ` (it passes now: remove ${check.id} from WAITING in deploy/versions/gates.ts)`;
    return `PASS ${check.requirements}: ${check.title}${note}`;
  }
  if (reason !== undefined) return `FAIL, NOT REQUIRED ${check.requirements}: ${check.title}: ${failure} (${reason})`;
  return `FAIL ${check.requirements}: ${check.title}: ${failure}`;
}

/** Each check of `CHECKS` must have a verdict: a check that did not run is a failure (CQ-024). */
export function summary(verdicts: readonly Verdict[], waiting: ReadonlyMap<string, string> = WAITING): Summary {
  const all: Verdict[] = Object.values(CHECKS).map((check) => {
    const found = verdicts.filter((verdict) => verdict.check.id === check.id);
    if (found.length === 0) return { check, failure: "the check did not run" };
    return found.find((verdict) => verdict.failure !== undefined) ?? { check };
  });
  const required = all.filter((verdict) => !waiting.has(verdict.check.id));
  const failed = required.filter((verdict) => verdict.failure !== undefined);
  const lines = all.map((verdict) => line(verdict, waiting));
  const passed = required.length - failed.length;
  lines.push(
    failed.length === 0
      ? `versions: ${passed} of ${required.length} required checks pass`
      : `versions: ${failed.length} of ${required.length} required checks fail: ${failed.map((verdict) => verdict.check.id).join(", ")}`,
  );
  return { lines, exitCode: failed.length === 0 ? 0 : 1 };
}

/** What each part of the gate shares: the server, the two sets of programs and the report. */
export interface GateRun {
  cluster: Cluster;
  passwords: Passwords;
  previous: Programs;
  candidate: Programs;
  /** A private folder of this run, below a short path: a socket path has at most 103 bytes. */
  folder: string;
  report: (check: Check, failure?: string) => void;
}

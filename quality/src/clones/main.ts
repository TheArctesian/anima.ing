import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { BaseRefError, baseRefFrom } from "../baseline.ts";
import { cloneGrowth, parseCloneRecord, recordGrowth, updatedRecord } from "./growth.ts";
import { countByLane, LANES, type LaneCounts } from "./lanes.ts";
import { changedPaths, clonePairsOf, type PrintCache } from "./scan.ts";
import { headSources, MergeBaseError, mergeBase, sourcesAt } from "./tree.ts";
import { readFileAtRef, readRepoFile, REPO_ROOT } from "../repository.ts";
import { report } from "../report.ts";

const RECORD = "quality/clones.json";
let ref: string;
try {
  ref = baseRefFrom(process.argv, process.env["BASE_REF"] || "origin/dev");
} catch (error) {
  if (!(error instanceof BaseRefError)) throw error;
  console.error(`clones: ${error.message}`);
  process.exit(2);
}

const cache: PrintCache = new Map();
const headFiles = headSources(REPO_ROOT);

const wholeCounts = (): LaneCounts => countByLane(clonePairsOf(headFiles, cache));

if (process.argv.includes("--counts")) {
  const counts = wholeCounts();
  for (const lane of LANES) console.log(`${lane}: ${counts[lane]}`);
  process.exit(0);
}

if (process.argv.includes("--update")) {
  const counts = wholeCounts();
  const recordPath = join(REPO_ROOT, RECORD);
  const update = updatedRecord(existsSync(recordPath) ? parseCloneRecord(readRepoFile(REPO_ROOT, RECORD)) : undefined, counts);
  if (update.kind === "write") writeFileSync(join(REPO_ROOT, RECORD), `${JSON.stringify(update.next, null, 2)}\n`);
  console.log(`clones: record ${update.kind}`);
  process.exit(report("clones", update.kind === "refused" ? update.lanes : []));
}

let baseFiles: ReturnType<typeof sourcesAt>;
try {
  baseFiles = sourcesAt(REPO_ROOT, mergeBase(REPO_ROOT, ref));
} catch (error) {
  if (!(error instanceof MergeBaseError)) throw error;
  console.error(`clones: ${error.message}`);
  process.exit(2);
}
const touching = changedPaths(baseFiles, headFiles);
const base = clonePairsOf(baseFiles, cache, touching);
const touchedHead = clonePairsOf(headFiles, cache, touching);
const baseRecord = readFileAtRef(REPO_ROOT, ref, RECORD);
const record = recordGrowth(
  baseRecord === undefined ? parseCloneRecord(readRepoFile(REPO_ROOT, RECORD)) : parseCloneRecord(baseRecord),
  parseCloneRecord(readRepoFile(REPO_ROOT, RECORD)),
);
process.exit(report("clones", [...cloneGrowth(base, touchedHead), ...record]));

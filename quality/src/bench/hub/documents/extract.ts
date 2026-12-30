// One-off: freeze the documents that the heavy screens send, printed from the generated client documents.
// Run: bun quality/src/bench/hub/documents/extract.ts   (writes documents.json beside this file).
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parse, print, separateOperations } from "../../../../../apps/client/node_modules/graphql/index.js";
import * as generated from "../../../../../apps/client/src/lib/hub/generated/graphql.ts";
import { commitOf } from "../../count/tree.ts";
import { documentNames } from "../operations.ts";

const root = join(import.meta.dir, "..", "..", "..", "..", "..");
const table = generated as unknown as Record<string, Parameters<typeof print>[0] | undefined>;
/** What no screen reads whole: the documents of `anima`, by their file under its `src`. */
const COMMAND_LINE: Record<string, string | undefined> = {
  AuditList: "events/audit.graphql",
  AuditChain: "events/verify.graphql",
  TimelineList: "timeline/list.graphql",
  SessionList: "sessions/list.graphql",
  DeliveryList: "notifications/deliveries.graphql",
  MaintenanceList: "maintenance/list.graphql",
  OsUpdateFleet: "devices/os_update/reports.graphql",
  HubThreads: "agents/hub_threads.graphql",
  AgentSessions: "agents/sessions.graphql",
  PlaceList: "places/documents/list.graphql",
  LocationList: "locations/list.graphql",
  QueueApplicationApply: "containers/apply.graphql",
};
const documents: Record<string, string> = {};
for (const name of documentNames()) {
  const file = COMMAND_LINE[name];
  if (file !== undefined) {
    const text = readFileSync(join(root, "crates", "anima-cli", "src", file), "utf8").trimEnd();
    // A request names no operation, so a file with more than one gives only the one of this name.
    const apart = separateOperations(parse(text));
    const one = apart[name];
    documents[name] = Object.keys(apart).length > 1 && one !== undefined ? print(one) : text;
    continue;
  }
  const node = table[`${name}Document`];
  if (node === undefined) throw new Error(`bench: no generated document for ${name}`);
  documents[name] = print(node);
}
const frozen = { commit: commitOf(root, "HEAD"), source: "apps/client/src/lib/hub/generated/graphql.ts", documents };
writeFileSync(join(import.meta.dir, "documents.json"), JSON.stringify(frozen, null, 2) + "\n");
console.log(`bench: ${Object.keys(documents).length} documents frozen at ${frozen.commit}`);

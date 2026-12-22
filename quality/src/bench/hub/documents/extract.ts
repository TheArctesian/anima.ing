// One-off: freeze the documents that the heavy screens send, printed from the generated client documents.
// Run: bun quality/src/bench/hub/documents/extract.ts   (writes documents.json beside this file).
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { print } from "../../../../../apps/client/node_modules/graphql/index.js";
import * as generated from "../../../../../apps/client/src/lib/hub/generated/graphql.ts";
import { commitOf } from "../../count/tree.ts";
import { documentNames } from "../operations.ts";

const root = join(import.meta.dir, "..", "..", "..", "..", "..");
const table = generated as unknown as Record<string, Parameters<typeof print>[0] | undefined>;
/** The audit log has no screen; `anima audit list` and `anima audit verify` read it. */
const COMMAND_LINE: Record<string, string | undefined> = { AuditList: "audit.graphql", AuditChain: "verify.graphql" };
const documents: Record<string, string> = {};
for (const name of documentNames()) {
  const file = COMMAND_LINE[name];
  if (file !== undefined) {
    documents[name] = readFileSync(join(root, "crates", "anima-cli", "src", "events", file), "utf8").trimEnd();
    continue;
  }
  const node = table[`${name}Document`];
  if (node === undefined) throw new Error(`bench: no generated document for ${name}`);
  documents[name] = print(node);
}
const frozen = { commit: commitOf(root, "HEAD"), source: "apps/client/src/lib/hub/generated/graphql.ts", documents };
writeFileSync(join(import.meta.dir, "documents.json"), JSON.stringify(frozen, null, 2) + "\n");
console.log(`bench: ${Object.keys(documents).length} documents frozen at ${frozen.commit}`);

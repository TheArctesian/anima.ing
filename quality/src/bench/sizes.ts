// The sub-command `sizes` (G4): the size of each release binary and of the client bundle of a measuring tree.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { commitOf } from "./count/tree.ts";
import { record } from "./run-record.ts";
import { valueOf } from "./arguments.ts";

const BINARIES = ["anima-hub", "anima", "anima-daemon"];

function filesUnder(dir: string): string[] {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));
}

export function sizes(root: string, args: string[]): number {
  const tree = valueOf(args, "--tree") ?? root;
  const commit = commitOf(tree, "HEAD");
  const counts: Record<string, number> = {};
  for (const name of BINARIES) {
    const path = join(tree, "target", "release", name);
    if (existsSync(path)) counts[`${name}_bytes`] = statSync(path).size;
  }
  const bundle = join(tree, "apps", "client", "build");
  if (existsSync(bundle)) {
    const files = filesUnder(bundle);
    const scripts = files.filter((path) => /\.(m?js)$/.test(path));
    counts["client_bundle_bytes"] = files.reduce((sum, path) => sum + statSync(path).size, 0);
    counts["client_js_bytes"] = scripts.reduce((sum, path) => sum + statSync(path).size, 0);
    counts["client_js_gzip_bytes"] = scripts.reduce((sum, path) => sum + Bun.gzipSync(readFileSync(path)).length, 0);
    counts["client_files"] = files.length;
  }
  const path = record({
    metric: "G4-sizes", commit, unit: "bytes", samples: [counts["anima-hub_bytes"] ?? 0], counts,
    clock: { start: "none (a count)", stop: "none (a count)", where: `${tree}/target/release and apps/client/build` },
  });
  console.log(JSON.stringify(counts, null, 2));
  console.log(`bench: wrote ${path}`);
  return 0;
}

// S88: the scripts that each route of the build needs before it can start, compressed with gzip: what all routes share, and what a route adds to that. A count, no browser.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { valueOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { commitOf } from "../../count/tree.ts";
import { record } from "../../run-record.ts";

/** One module of the manifest of vite. */
export interface Module {
  file: string;
  imports?: string[];
}
export type Manifest = Record<string, Module>;

const ROUTE = /"(\/[^"]*)": \[(\d+)(?:,\[([\d,]*)\])?\]/g;
const NODES = ".svelte-kit/generated/client-optimized/nodes/";
const APP = ".svelte-kit/generated/client-optimized/app.js";

/** The nodes of each route in the `dictionary` that SvelteKit generates: its page and its layouts (pure). */
export function routesOf(app: string): Map<string, string[]> {
  const listed = [...app.matchAll(ROUTE)].map(([, route = "", page = "", layouts = ""]) => [route, [page, ...layouts.split(",")].filter((node) => node !== "")] as const);
  return new Map(listed);
}

/** The files of these modules and of all that they import, without what is loaded later (pure). */
export function filesOf(manifest: Manifest, from: string[]): Set<string> {
  const seen = new Set<string>();
  const next = [...from];
  for (let key = next.pop(); key !== undefined; key = next.pop()) {
    if (seen.has(key)) continue;
    seen.add(key);
    const module = manifest[key];
    if (module === undefined) throw new Error(`bench: the manifest has no ${key}`);
    next.push(...(module.imports ?? []));
  }
  return new Set([...seen].map((key) => manifest[key]?.file ?? ""));
}

const nodeOf = (node: string): string => `${NODES}${node}.js`;

export const s88RouteScripts: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const client = join(tree, "apps", "client");
  const manifest = JSON.parse(readFileSync(join(client, ".svelte-kit/output/client/.vite/manifest.json"), "utf8")) as Manifest;
  const start = Object.keys(manifest).find((key) => key.endsWith("/runtime/client/entry.js"));
  if (start === undefined) throw new Error("bench: the manifest has no start of SvelteKit");
  const shell = filesOf(manifest, [start, APP, nodeOf("0")]);
  // From the folder that is shipped: a manifest of another build fails here.
  const kilobytes = (files: string[]): number => files.reduce((sum, file) => sum + Bun.gzipSync(readFileSync(join(client, "build", file))).length, 0) / 1000;
  const counts: Record<string, number> = { shell: kilobytes([...shell]) };
  const own = [...routesOf(readFileSync(join(client, APP), "utf8"))].map(([route, nodes]): [string, number] => {
    const files = [...filesOf(manifest, nodes.map(nodeOf))].filter((file) => !shell.has(file));
    return [route, kilobytes(files)];
  }).sort(([, one], [, other]) => other - one);
  const [largest] = own;
  if (largest === undefined) throw new Error("bench: the build has no route");
  for (const [route, size] of own) counts[route] = size;
  const path = record({
    metric: "s88-route-scripts", commit: commitOf(tree, "HEAD"), unit: "kB", samples: own.map(([, size]) => size), counts,
    clock: { start: "none (a count)", stop: "none (a count)", where: join(client, "build") },
    notes: ["gzip of each file by itself; shell is what each route needs, a route is what it adds; scripts that a page imports later are not inside"],
  });
  console.log(`bench: ${path}`);
  console.log(`METRIC route_scripts ${largest[1].toFixed(3)} kB`);
  for (const [name, size] of Object.entries(counts)) console.log(`METRIC route_scripts.${name} ${size.toFixed(3)} kB`);
  return 0;
};

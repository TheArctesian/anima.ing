// The sub-command `count`: the counter at one commit, as JSON and as a table.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { globToRegExp, parseGeneratedList } from "../glob.ts";
import { addFile, emptyCount, isCounted as isCountedPath, table, totals } from "./counter.ts";
import { commitOf, readTree } from "./tree.ts";

export function count(root: string, args: string[]): number {
  const ref = valueOf(args, "--ref") ?? "HEAD";
  const generated = parseGeneratedList(readFileSync(join(import.meta.dir, "generated-at-start.txt"), "utf8")).map(globToRegExp);
  const commit = commitOf(root, ref);
  const result = emptyCount();
  const counted: string[] = [];
  for (const file of readTree(root, commit, (path) => isCountedPath(path, generated))) {
    addFile(result, file.path, file.text);
    counted.push(file.path);
  }
  const report = { commit, ref, counted_at: new Date().toISOString(), lanes: result, total: totals(result) };
  const text = `counter at ${commit} (${ref})\n${table(result)}\n`;
  const out = valueOf(args, "--out");
  if (out !== undefined) {
    writeFileSync(`${out}.json`, JSON.stringify(report, null, 2) + "\n");
    writeFileSync(`${out}.txt`, text);
    if (args.includes("--files")) writeFileSync(`${out}.files.txt`, counted.join("\n") + "\n");
  }
  process.stdout.write(args.includes("--json") ? JSON.stringify(report, null, 2) + "\n" : text);
  return 0;
}



export function valueOf(args: string[], flag: string): string | undefined {
  const at = args.indexOf(flag);
  return at === -1 ? undefined : args[at + 1];
}

import { git, listMeasurableFiles, readRepoFile } from "../repository.ts";
import type { SourceFile } from "../source.ts";
import { parseGeneratedList, withoutGenerated } from "../glob.ts";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isCloneSource } from "./scan.ts";

export class MergeBaseError extends Error {
  constructor(ref: string) {
    super(`no merge base with ${ref}: fetch it (git fetch origin) and run again`);
    this.name = "MergeBaseError";
  }
}

export function mergeBase(root: string, ref: string): string {
  const found = git(root, ["merge-base", "HEAD", ref]);
  if (!found.ok || found.stdout.trim() === "") throw new MergeBaseError(ref);
  return found.stdout.trim();
}

export function headSources(root: string): SourceFile[] {
  return listMeasurableFiles(root)
    .filter(isCloneSource)
    .map((path) => ({ path, text: readRepoFile(root, path) }));
}

/** The blobs of one commit, read in one `git cat-file --batch` process. */
export function sourcesAt(root: string, commit: string): SourceFile[] {
  const tree = git(root, ["ls-tree", "-r", "-z", commit]);
  if (!tree.ok) throw new MergeBaseError(commit);
  const generatedPath = join(root, "quality", "generated.txt");
  const generated = existsSync(generatedPath) ? parseGeneratedList(readFileSync(generatedPath, "utf8")) : [];
  const blobs = new Map<string, string>();
  for (const entry of tree.stdout.split("\0")) {
    const tab = entry.indexOf("\t");
    if (tab !== -1) blobs.set(entry.slice(tab + 1), entry.slice(0, tab).split(" ")[2] ?? "");
  }
  const paths = withoutGenerated([...blobs.keys()], generated).filter(isCloneSource);
  const run = Bun.spawnSync(["git", "cat-file", "--batch"], {
    cwd: root,
    stdin: new TextEncoder().encode(paths.map((path) => `${blobs.get(path)}\n`).join("")),
    maxBuffer: 1 << 30,
  });
  return readBatch(run.stdout, paths);
}

/** `<sha> blob <size>\n<content>\n` for each blob, in the order asked. */
function readBatch(output: Uint8Array, paths: string[]): SourceFile[] {
  const buffer = Buffer.from(output);
  const files: SourceFile[] = [];
  let at = 0;
  for (const path of paths) {
    const lineEnd = buffer.indexOf(10, at);
    const size = Number(buffer.subarray(at, lineEnd).toString().split(" ")[2]);
    files.push({ path, text: buffer.subarray(lineEnd + 1, lineEnd + 1 + size).toString("utf8") });
    at = lineEnd + 1 + size + 1;
  }
  return files;
}

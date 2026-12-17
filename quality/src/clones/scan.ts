import { extensionOf, type SourceFile } from "../source.ts";
import { fingerprints } from "./fingerprint.ts";
import { findClonePairs, type ClonePair } from "./pairs.ts";

const EXTENSIONS = new Set([".rs", ".ts", ".js", ".svelte", ".go"]);
const SKIPPED_FOLDERS = new Set(["node_modules", "target", "build", "dist", "migrations", "vendor", "bin", "out"]);
const GENERATED_MARKERS = [".min.", ".bundle.", ".generated.", ".d.ts"];

/** The files that the clone report reads: source of the five languages, not build output, not a migration. */
export function isCloneSource(path: string): boolean {
  const parts = path.split("/");
  if (parts.slice(0, -1).some((part) => SKIPPED_FOLDERS.has(part) || part.startsWith("."))) return false;
  if (GENERATED_MARKERS.some((marker) => path.includes(marker))) return false;
  return EXTENSIONS.has(extensionOf(path));
}

/** A cache of fingerprints by text: a file that is the same at the base and at the head is read once. */
export type PrintCache = Map<string, Set<number>>;

/** The paths that exist in one tree only, or hold other text in the other. */
export function changedPaths(base: SourceFile[], head: SourceFile[]): Set<string> {
  const before = new Map(base.map(({ path, text }) => [path, text]));
  const after = new Map(head.map(({ path, text }) => [path, text]));
  const changed = new Set<string>();
  for (const [path, text] of after) if (before.get(path) !== text) changed.add(path);
  for (const path of before.keys()) if (!after.has(path)) changed.add(path);
  return changed;
}

/** With `touching`, only the pairs that hold one of those paths. */
export function clonePairsOf(files: SourceFile[], cache: PrintCache = new Map(), touching?: ReadonlySet<string>): ClonePair[] {
  const prints = new Map<string, Set<number>>();
  for (const { path, text } of files) {
    const extension = extensionOf(path);
    const key = `${extension}\0${text}`;
    let found = cache.get(key);
    if (!found) {
      found = fingerprints(text, extension);
      cache.set(key, found);
    }
    prints.set(path, found);
  }
  return findClonePairs(prints, touching);
}

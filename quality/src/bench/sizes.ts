// The sub-command `sizes` (G4): the size of each release binary and of the client bundle of a measuring tree.
// `--program <name>` takes one release binary instead: as built, stripped, and each of them compressed. `--folder <path>` takes a folder,
// such as the PostgreSQL tree that apps/desktop/src-tauri/database-tree/build.sh makes: its files, those of each part, and an archive of it.
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { commitOf } from "./count/tree.ts";
import { record } from "./run-record.ts";
import { valueOf } from "./arguments.ts";

const BINARIES = ["anima-hub", "anima", "anima-daemon"];
// The level that .github/workflows/hub-image.yml gives to zstd.
const ZSTD_LEVEL = 10;

function filesUnder(dir: string): string[] {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));
}

function strippedCopy(path: string): Buffer {
  const folder = mkdtempSync(join(tmpdir(), "anima-sizes-"));
  try {
    const copy = join(folder, "program");
    const strip = Bun.spawnSync(["strip", "-o", copy, path]);
    if (!strip.success) throw new Error(`strip ${path}: ${strip.stderr.toString()}`);
    return readFileSync(copy);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

function programSizes(tree: string, name: string): number {
  const path = join(tree, "target", "release", name);
  const built = readFileSync(path);
  const stripped = strippedCopy(path);
  const counts = {
    raw: built.length,
    stripped: stripped.length,
    "raw.zstd": Bun.zstdCompressSync(built, { level: ZSTD_LEVEL }).length,
    "stripped.zstd": Bun.zstdCompressSync(stripped, { level: ZSTD_LEVEL }).length,
  };
  for (const [form, bytes] of Object.entries(counts)) console.log(`METRIC ProgramSize.${form} ${(bytes / 1e6).toFixed(3)} MB`);
  const written = record({
    metric: `G4-sizes-${name}`, commit: commitOf(tree, "HEAD"), unit: "bytes", samples: [counts.raw], counts,
    clock: { start: "none (a count)", stop: "none (a count)", where: path },
  });
  console.log(`bench: wrote ${written}`);
  return 0;
}

function folderSizes(tree: string, folder: string): number {
  const files = filesUnder(folder);
  if (files.length === 0) throw new Error(`bench: ${folder} holds no file`);
  const sum = (paths: string[]): number => paths.reduce((total, path) => total + statSync(path).size, 0);
  const tar = Bun.spawnSync(["tar", "-cf", "-", "-C", folder, "."]);
  if (!tar.success) throw new Error(`tar ${folder}: ${tar.stderr.toString()}`);
  const counts: Record<string, number> = { installed: sum(files), "tar.zstd": Bun.zstdCompressSync(tar.stdout, { level: ZSTD_LEVEL }).length };
  for (const part of readdirSync(folder, { withFileTypes: true })) {
    if (part.isDirectory()) counts[`installed.${part.name}`] = sum(filesUnder(join(folder, part.name)));
  }
  for (const [form, bytes] of Object.entries(counts)) console.log(`METRIC FolderSize.${form} ${(bytes / 1e6).toFixed(3)} MB`);
  console.log(`METRIC FolderSize.files ${files.length} count`);
  const written = record({
    metric: "G4-sizes-folder", commit: commitOf(tree, "HEAD"), unit: "bytes", samples: [sum(files)], counts: { ...counts, files: files.length },
    clock: { start: "none (a count)", stop: "none (a count)", where: folder },
  });
  console.log(`bench: wrote ${written}`);
  return 0;
}

export function sizes(root: string, args: string[]): number {
  const tree = valueOf(args, "--tree") ?? root;
  const program = valueOf(args, "--program");
  if (program) return programSizes(tree, program);
  const folder = valueOf(args, "--folder");
  if (folder) return folderSizes(tree, folder);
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

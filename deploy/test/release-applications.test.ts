import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

const ROOT = join(import.meta.dir, "..", "..");
const MAP = readFileSync(join(ROOT, "deploy", "release", "applications.txt"), "utf8");

interface Package {
  name: string;
  manifest_path: string;
  dependencies: { name: string; kind: string | null; path?: string; target: string | null }[];
}

function cratesOf(program: string, includes: (dependency: Package["dependencies"][number]) => boolean = () => true): string[] {
  const ran = Bun.spawnSync(["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"], { cwd: ROOT, stdout: "pipe", stderr: "pipe" });
  if (ran.exitCode !== 0) throw new Error(`cargo metadata failed: ${ran.stderr.toString()}`);
  const packages = (JSON.parse(ran.stdout.toString()) as { packages: Package[] }).packages;
  const folderOf = (one: Package): string => join(one.manifest_path, "..");
  const byFolder = new Map(packages.map((one) => [folderOf(one), one]));
  const start = packages.find((one) => one.name === program);
  if (start === undefined) throw new Error(`the workspace has no package ${program}`);
  const used = new Set<string>();
  const waiting = [folderOf(start)];
  for (let folder = waiting.pop(); folder !== undefined; folder = waiting.pop()) {
    if (used.has(folder)) continue;
    used.add(folder);
    for (const dependency of byFolder.get(folder)?.dependencies ?? []) {
      if (dependency.kind !== "dev" && dependency.path !== undefined && byFolder.has(dependency.path) && includes(dependency)) {
        waiting.push(dependency.path);
      }
    }
  }
  return [...used].map((folder) => `${relative(ROOT, folder).replaceAll("\\", "/")}/`).sort();
}

function cratesIn(application: string): string[] {
  const out = MAP.split("\n")
    .map((line) => line.split(" "))
    .filter(([name, kind]) => name === application && kind === "out")
    .map(([, , path]) => path ?? "");
  return readdirSync(join(ROOT, "crates"), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => `crates/${entry.name}/`)
    .filter((folder) => !out.includes(folder))
    .sort();
}

describe("the map of `anima` alone (task B8h)", () => {
  test.skipIf(Bun.which("cargo") === null)("the crates that affect it are the crates that the program is built from", () => {
    expect(cratesIn("cli")).toEqual(cratesOf("anima-cli"));
  });
});

describe("the map of the iOS application (task B8i)", () => {
  test.skipIf(Bun.which("cargo") === null)("the crates that affect it are the crates below `crates/` that the shell is built from", () => {
    // The release map includes the desktop shell's shared crates, while code for Android or for a Mac only cannot affect iOS.
    const elsewhere = ['cfg(target_os = "android")', 'cfg(target_os = "macos")'];
    const crates = cratesOf("anima-app", (dependency) => !elsewhere.includes(dependency.target ?? ""));
    expect(cratesIn("ios")).toEqual(crates.filter((folder) => folder.startsWith("crates/")));
  });
});

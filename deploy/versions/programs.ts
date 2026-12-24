// The two sets of programs of the version gates (U9): the previous release, built from the source
// of its tag, and the candidate, built from this tree. No secret and no download: the source is in
// the repository, and `git archive` of the tag gives the tree that the release built (R-201).
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { previousRelease, type Release, type Tag } from "./release.ts";
import { run } from "./processes.ts";

/** Each program that a gate starts; `anima-local-hub` needs the next three beside it. */
export const PROGRAM_NAMES = ["anima-hub", "anima-daemon", "anima-local-hub", "anima-database", "anima-gateway"] as const;
export type ProgramName = (typeof PROGRAM_NAMES)[number];

export interface Programs {
  side: "previous" | "candidate";
  version: string;
  commit: string;
  /** The folder of the five programs. */
  folder: string;
  /** deploy/backup of the same tree: the backup of a release is made by the scripts of that release. */
  backup: string;
}

export function program(programs: Programs, name: ProgramName): string {
  return join(programs.folder, name);
}

async function git(root: string, args: string[]): Promise<string> {
  const outcome = await run(["git", ...args], { env: { PATH: process.env["PATH"] ?? "" }, cwd: root });
  if (outcome.code !== 0) throw new Error(`git ${args.join(" ")} failed: ${outcome.stderr.trim()}`);
  return outcome.stdout.trim();
}

/** The previous release (ROL-034): the newest tag `hub-<version>` that is not this commit. */
export async function findPrevious(root: string): Promise<Release> {
  const names = (await git(root, ["tag", "--list", "hub-*"])).split("\n").filter((name) => name !== "");
  const tags: Tag[] = [];
  for (const name of names) tags.push({ name, commit: await git(root, ["rev-parse", `${name}^{commit}`]) });
  const head = await git(root, ["rev-parse", "HEAD"]);
  const release = previousRelease(tags, head);
  if (release === undefined) throw new Error("no tag hub-<version> names a previous release: fetch the tags (git fetch --tags origin)");
  return release;
}

async function cargoBuild(tree: string, version: string, targetDir: string): Promise<void> {
  const packages = PROGRAM_NAMES.flatMap((name) => ["-p", name]);
  const child = Bun.spawn(["cargo", "build", "--locked", ...packages], {
    cwd: tree,
    env: { ...process.env, ANIMA_VERSION: version, CARGO_TARGET_DIR: targetDir },
    stdin: "ignore",
    stdout: "inherit",
    stderr: "inherit",
  });
  if ((await child.exited) !== 0) throw new Error(`cargo build of the ${version} programs failed in ${tree}`);
}

interface Stamp {
  version: string;
  commit: string;
}

/** The previous programs below `cache`, built when the folder does not hold them already. */
export async function previousPrograms(root: string, release: Release, cache: string): Promise<Programs> {
  const folder = join(cache, release.commit);
  const programs: Programs = { side: "previous", version: release.version, commit: release.commit, folder: join(folder, "bin"), backup: join(folder, "backup") };
  const stampFile = join(folder, "programs.json");
  if (existsSync(stampFile)) {
    const stamp = JSON.parse(readFileSync(stampFile, "utf8")) as Stamp;
    if (stamp.version === release.version && stamp.commit === release.commit && PROGRAM_NAMES.every((name) => existsSync(program(programs, name)))) return programs;
  }
  rmSync(folder, { recursive: true, force: true });
  const tree = join(folder, "source");
  mkdirSync(tree, { recursive: true });
  const unpacked = Bun.spawn(["sh", "-c", 'git archive "$1" | tar -x -C "$2"', "archive", release.commit, tree], { cwd: root, stdout: "inherit", stderr: "inherit" });
  if ((await unpacked.exited) !== 0) throw new Error(`git archive of ${release.tag} failed`);
  console.log(`versions: building the programs of ${release.tag} (${release.commit}) from its source`);
  await cargoBuild(tree, release.version, join(folder, "target"));
  mkdirSync(programs.folder, { recursive: true });
  for (const name of PROGRAM_NAMES) cpSync(join(folder, "target", "debug", name), program(programs, name));
  cpSync(join(tree, "deploy", "backup"), programs.backup, { recursive: true });
  // The cache keeps the programs, not the tree and its build of some GB.
  rmSync(tree, { recursive: true, force: true });
  rmSync(join(folder, "target"), { recursive: true, force: true });
  writeFileSync(stampFile, JSON.stringify({ version: release.version, commit: release.commit } satisfies Stamp));
  return programs;
}

/** The candidate programs of this tree, built with `version` so that the hub tells them apart. */
export async function candidatePrograms(root: string, version: string): Promise<Programs> {
  const targetDir = process.env["CARGO_TARGET_DIR"] || join(root, "target");
  console.log(`versions: building the candidate programs as ${version}`);
  await cargoBuild(root, version, targetDir);
  const commit = await git(root, ["rev-parse", "HEAD"]);
  return { side: "candidate", version, commit, folder: join(targetDir, "debug"), backup: join(root, "deploy", "backup") };
}

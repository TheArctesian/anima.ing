import { changed } from "../merge/carry.ts";
import { isDocument } from "./tier.ts";

export interface Jobs {
  rust: boolean;
  rustCrates?: string[];
  go: boolean;
  browsers: boolean;
  documentsOnly: boolean;
}

export const EACH_JOB: Jobs = { rust: true, go: true, browsers: true, documentsOnly: false };
const QUALITY_ONLY: Jobs = { rust: false, go: false, browsers: false, documentsOnly: true };

const RUNNERS = [
  ".github/",
  "quality/bin/gates.ts",
  "quality/src/gates/",
  "quality/bin/with-postgres.ts",
  "quality/bin/go-format.ts",
  "quality/bin/rustc-cache.sh",
];

// Rust tests read `link/hublink/`, `deploy/postgres/roles.sql`, `contracts/` and the logo that `anima mcp` gives (MCP-061).
// The desktop shell embeds `apps/client/build`, but no Rust job builds the client.
const NOT_RUST = ["apps/client/", "apps/desktop/", "link/", "deploy/", "quality/"];
const RUST_INSIDE = ["apps/client/static/favicon.png", "apps/desktop/src-tauri/", "link/hublink/", "deploy/postgres/"];

function readByRust(path: string): boolean {
  if (RUST_INSIDE.some((prefix) => path.startsWith(prefix))) return true;
  return !NOT_RUST.some((prefix) => path.startsWith(prefix));
}

// The client build reads `contracts/` and `design/`; its browser tests also read fixtures of the command line.
const NOT_BROWSERS = ["crates/", "apps/desktop/", "link/", "deploy/", "quality/", "os/"];
const BROWSERS_INSIDE = ["crates/anima-cli/tests/"];

function readByBrowsers(path: string): boolean {
  if (BROWSERS_INSIDE.some((prefix) => path.startsWith(prefix))) return true;
  return !NOT_BROWSERS.some((prefix) => path.startsWith(prefix));
}

export type TestOwner = (path: string) => string | undefined;

export function jobsFor(paths: string[], owner: TestOwner = () => undefined): Jobs {
  if (paths.some((path) => RUNNERS.some((runner) => path.startsWith(runner)))) return EACH_JOB;
  const code = paths.filter((path) => !isDocument(path));
  if (code.length === 0) return QUALITY_ONLY;
  const rust = code.filter(readByRust);
  const owners = rust.map(owner);
  const jobs = { rust: rust.length > 0, go: code.some((path) => path.startsWith("link/")), browsers: code.some(readByBrowsers), documentsOnly: false };
  if (rust.length === 0 || owners.some((crate) => crate === undefined)) return jobs;
  return { ...jobs, rustCrates: [...new Set(owners as string[])].sort() };
}

/** The initial train policy only knows paths that native Mac tools do not read. */
export function trainMacos(paths: string[] | undefined): "optional" | "required" {
  const independent = paths !== undefined && paths.every((path) =>
    isDocument(path) || (path.startsWith("apps/client/src/") && path.endsWith(".test.ts")),
  );
  return independent ? "optional" : "required";
}

/** `proved` maps each tree whose gates passed as it is to the number of that run. */
export interface DevPush {
  tree: string;
  before?: { tree: string; changed: string[] };
  proved: ReadonlyMap<string, number>;
  carriedProof?: number;
}

export interface DevJobs {
  jobs: Jobs;
  provedBy?: number;
  reason: string;
}

export function devPushJobs({ tree, before, proved, carriedProof }: DevPush): DevJobs {
  const same = proved.get(tree);
  if (same !== undefined) return { jobs: QUALITY_ONLY, provedBy: same, reason: `run ${String(same)} passed for this tree` };
  const parent = before === undefined ? undefined : proved.get(before.tree);
  const documents = before !== undefined && before.changed.length > 0 && before.changed.every(isDocument);
  if (parent !== undefined && documents) {
    return { jobs: QUALITY_ONLY, reason: `only documents changed on the tree that run ${String(parent)} proved` };
  }
  if (carriedProof !== undefined && documents) {
    return {
      jobs: QUALITY_ONLY,
      provedBy: carriedProof,
      reason: `only documents differ from the tree tested by train run ${String(carriedProof)}`,
    };
  }
  return { jobs: EACH_JOB, reason: parent === undefined ? "no run proved the tree before this push" : "the push changed more than documents" };
}

export function jobLines(jobs: Jobs, proved?: number): string[] {
  const lines = [`rust=${String(jobs.rust)}`, `go=${String(jobs.go)}`, `browsers=${String(jobs.browsers)}`, `documents_only=${String(jobs.documentsOnly)}`, `rust_crates=${jobs.rustCrates?.join(",") ?? ""}`];
  return proved === undefined ? lines : [...lines, `proved=${String(proved)}`];
}

interface GateRun {
  databaseId: number;
  headBranch: string;
  headSha: string;
  status: string;
  conclusion: string | null;
  event: string;
}

function treeOf(root: string, commit: string): string | undefined {
  const result = Bun.spawnSync(["git", "rev-parse", "--verify", "--quiet", `${commit}^{tree}`], { cwd: root });
  return result.exitCode === 0 ? result.stdout.toString().trim() : undefined;
}

// These runs can satisfy dev integration. Stable reads full staging qualification separately.
function successfulRuns(root: string): GateRun[] {
  const fields = "databaseId,headBranch,headSha,status,conclusion,event";
  const listed = Bun.spawnSync(["gh", "run", "list", "--workflow", "gates.yml", "--limit", "400", "--json", fields], { cwd: root });
  if (listed.exitCode !== 0) return [];
  const runs = JSON.parse(listed.stdout.toString()) as GateRun[];
  return runs.filter((run) => (run.headBranch === "dev" || run.headBranch.startsWith("train/"))
    && run.status === "completed" && run.conclusion === "success" && /^[0-9a-f]{40}$/.test(run.headSha));
}

function equivalentTrain(root: string, before: string, runs: GateRun[]): number | undefined {
  // A carried landing has a new tree. The tested train may already have lost its remote ref.
  const candidates = runs.filter((run) => run.headBranch.startsWith("train/") && run.event === "workflow_dispatch").slice(0, 3);
  for (const run of candidates) {
    if (treeOf(root, run.headSha) === undefined) {
      Bun.spawnSync(["git", "fetch", "--no-tags", "--no-write-fetch-head", "origin", run.headSha], {
        cwd: root, timeout: 5000, env: { ...process.env, GIT_TERMINAL_PROMPT: "0" },
      });
    }
    const paths = changed(root, run.headSha, before);
    if (paths !== undefined && paths.every(isDocument)) return run.databaseId;
  }
  return undefined;
}

export function devJobs(root: string, before: string): DevJobs {
  const runs = successfulRuns(root);
  const proved = new Map(runs.flatMap((run) => {
    const tree = treeOf(root, run.headSha);
    return tree === undefined ? [] : [[tree, run.databaseId] as const];
  }));
  const tree = treeOf(root, "HEAD") ?? "";
  const beforeTree = before === "" ? undefined : treeOf(root, before);
  const paths = beforeTree === undefined ? undefined : changed(root, before, "HEAD");
  if (beforeTree === undefined || paths === undefined) return devPushJobs({ tree, proved });
  const push = { tree, proved, before: { tree: beforeTree, changed: paths } };
  if (proved.has(tree) || proved.has(beforeTree) || paths.length === 0 || !paths.every(isDocument)) return devPushJobs(push);
  return devPushJobs({ ...push, carriedProof: equivalentTrain(root, before, runs) });
}

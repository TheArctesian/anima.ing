import { changed } from "../merge/carry.ts";
import { devPushJobs, type DevJobs } from "./jobs.ts";
import { isDocument } from "./tier.ts";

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

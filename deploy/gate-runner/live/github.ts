import { api, record, revision, verifyRepo } from "./access.ts";

export type Scenario = "smoke" | "failure" | "interrupt";
export interface Child { run: number; ticket: string; target: string }

export function dispatch(ticket: string, target: string, scenario: Scenario): Child {
  if (!/^(macos-15|anima-lab-[a-f0-9]{24})$/.test(target)) throw new Error("Invalid runner target");
  verifyRepo();
  const detail = api("/actions/workflows/test.yml/dispatches", { ref: "main", inputs: { ticket, target, scenario } });
  if (!record(detail) || typeof detail.workflow_run_id !== "number" || !Number.isSafeInteger(detail.workflow_run_id))
    throw new Error("Dispatch receipt missing. Reconcile before retrying");
  return { run: detail.workflow_run_id, ticket, target };
}

export function reconcile(ticket: string, target: string): Child | null {
  const list = api("/actions/workflows/test.yml/runs?event=workflow_dispatch&per_page=100");
  if (!record(list) || !Array.isArray(list.workflow_runs)) throw new Error("Unknown dispatch state");
  const matches = (list.workflow_runs as unknown[]).filter(r => record(r) && r.display_title === "Anima test " + ticket);
  if (matches.length !== 1 || !record(matches[0]) || typeof matches[0].id !== "number") return null;
  return { run: matches[0].id, ticket, target };
}

function path(child: Child) { return "/actions/runs/" + String(child.run); }

export function inspect(child: Child) {
  const run = api(path(child));
  if (!record(run) || run.head_sha !== revision || run.run_attempt !== 1 || run.event !== "workflow_dispatch"
    || run.display_title !== "Anima test " + child.ticket || run.head_branch !== "main"
    || run.path !== ".github/workflows/test.yml") throw new Error("Unverified isolated child");
  return { complete: run.status === "completed", result: run.conclusion, job: readJob(child) };
}

function readJob(child: Child) {
  const response = api(path(child) + "/jobs");
  if (!record(response) || !Array.isArray(response.jobs) || response.jobs.length > 1) throw new Error("Unexpected jobs");
  const job: unknown = response.jobs[0];
  if (job !== undefined && (!record(job) || job.name !== "test" || !Array.isArray(job.labels)
    || job.labels.length !== 1 || job.labels[0] !== child.target)) throw new Error("Child placement mismatch");
  return record(job) ? job : null;

}

export function grant(child: Child) {
  api("/git/refs", { ref: "refs/tags/admit-" + String(child.run), sha: revision });
}

export async function cancel(child: Child) {
  if (inspect(child).complete) return false;
  api(path(child) + "/cancel", {});
  const until = Date.now() + 385_000;
  for (let i = 0; Date.now() < until; i++) {
    await Bun.sleep(i < 4 ? 2000 : 7500);
    const status = inspect(child);
    if (status.complete) return status.result === "cancelled";
    if (i === 3) {
      try { api(path(child) + "/force-cancel", {}); }
      catch {
        // A race with terminal cancellation is safe only if we verify the actual result.
        const current = inspect(child);
        if (current.complete) return current.result === "cancelled";
      }
    }
  }
  return false;
}

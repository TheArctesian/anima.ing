import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { PriorRun, RunProof } from "./proof.ts";

interface Run {
  id: number;
  attempt: number;
  sha: string;
}

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function sha(value: unknown): value is string {
  return typeof value === "string" && /^[a-f0-9]{40}$/.test(value);
}

function command(args: string[]): string | undefined {
  const result = Bun.spawnSync(["gh", ...args], { timeout: 10000, stderr: "pipe" });
  if (result.exitCode === 0) return result.stdout.toString();
  console.error("branch proof: GitHub did not return the requested run or artifact");
  return undefined;
}

function parse(source: string): unknown {
  return JSON.parse(source) as unknown;
}

function runs(value: unknown, repository: string, ref: string): Run[] {
  if (!record(value) || !Array.isArray(value.workflow_runs)) return [];
  return (value.workflow_runs as unknown[]).flatMap((run) => {
    if (!record(run) || !namesRun(run, repository, ref) || !sha(run.head_sha)
        || typeof run.id !== "number" || !Number.isSafeInteger(run.id)) return [];
    return [{ id: run.id, attempt: 1, sha: run.head_sha }];
  });
}

function namesRun(run: Record<string, unknown>, repository: string, ref: string): boolean {
  // A rerun can inherit completed jobs from another attempt. Keep original job timings and provenance.
  return run.event === "push" && run.status === "completed" && run.conclusion === "success" && run.run_attempt === 1
    && run.path === ".github/workflows/gates.yml" && run.head_branch === ref
    && String(record(run.repository) ? run.repository.id : "") === repository
    && String(record(run.head_repository) ? run.head_repository.id : "") === repository;
}

function readProof(repo: string, run: Run): RunProof | undefined {
  const directory = mkdtempSync(join(tmpdir(), "anima-branch-proof-"));
  try {
    const downloaded = command(["run", "download", String(run.id), "--repo", repo,
      "--name", `branch-proof-${String(run.attempt)}`, "--dir", directory]);
    if (downloaded === undefined) return undefined;
    const proof = parse(readFileSync(join(directory, "branch-proof.json"), "utf8"));
    if (!record(proof) || proof.version !== 1 || !sha(proof.branch) || !sha(proof.dev)
        || !sha(proof.tree) || typeof proof.fingerprint !== "string" || !record(proof.groups)) return undefined;
    return { branch: proof.branch, dev: proof.dev, fingerprint: proof.fingerprint, groups: proof.groups };
  } catch (error) {
    console.error("branch proof: cannot read the prior artifact", String(error));
    return undefined;
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

export function* priorRuns(repo: string, repository: string, ref: string): Iterable<PriorRun> {
  try {
    const listed = command(["api", "--method", "GET", `repos/${repo}/actions/workflows/gates.yml/runs`,
      "-f", `branch=${ref}`, "-f", "event=push", "-f", "status=success", "-f", "per_page=5"]);
    if (listed === undefined) return;
    for (const run of runs(parse(listed), repository, ref)) {
      const proof = readProof(repo, run);
      if (proof !== undefined) yield { sha: run.sha, proof, url: `https://github.com/${repo}/actions/runs/${String(run.id)}/attempts/${String(run.attempt)}` };
    }
  } catch (error) {
    console.error("branch proof: cannot list successful gates runs", String(error));
  }
}

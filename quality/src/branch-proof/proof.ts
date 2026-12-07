import { inputs, mockupPush } from "./inputs.ts";

export const REUSABLE = ["rust-lint", "rust-test", "go", "bun"] as const;
export type Group = typeof REUSABLE[number];
export type Coverage = Record<Group | "quality" | "macos", string>;
export type Sources = Partial<Record<Group, string>>;

export interface BranchProof {
  branch: string;
  dev: string;
  tree: string;
  fingerprint: string | undefined;
  coverage: Coverage;
}

export interface RunProof {
  branch: string;
  dev: string;
  fingerprint: string;
  groups: Record<string, unknown>;
}

export interface PriorRun {
  url: string;
  sha: string;
  proof: RunProof;
}

function ran(group: unknown, coverage: string): boolean {
  return typeof group === "object" && group !== null && "coverage" in group && group.coverage === coverage
    && "result" in group && group.result === "success" && "source" in group && group.source === null;
}

function sameInputs(root: string, first: string, second: string): boolean {
  const firstInputs = inputs(root, first);
  return firstInputs !== undefined && firstInputs === inputs(root, second);
}

export function reuse(root: string, before: string, current: BranchProof, prior: () => Iterable<PriorRun>): Sources {
  const sources: Sources = {};
  if (current.fingerprint === undefined || !mockupPush(root, before, current.branch)) return sources;
  for (const { url, sha, proof } of prior()) {
    if (proof.branch !== sha || proof.fingerprint !== current.fingerprint
        || !sameInputs(root, current.branch, sha) || !sameInputs(root, current.dev, proof.dev)) continue;
    for (const group of REUSABLE) {
      const coverage = current.coverage[group];
      if (coverage !== "none" && sources[group] === undefined && ran(proof.groups[group], coverage)) sources[group] = url;
    }
    if (REUSABLE.every((group) => current.coverage[group] === "none" || sources[group] !== undefined)) break;
  }
  return sources;
}

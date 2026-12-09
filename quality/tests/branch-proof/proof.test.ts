import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { inputs } from "../../src/branch-proof/inputs.ts";
import { reuse, type BranchProof, type PriorRun } from "../../src/branch-proof/proof.ts";

const URL = "https://example.invalid/actions/runs/123";
const RECORD = "docs/mockup/records/device.md";
let root: string;
let before: string;
let dev: string;

function git(...args: string[]): string {
  const result = Bun.spawnSync(["git", "-C", root, ...args], { stderr: "pipe" });
  if (result.exitCode !== 0) throw new Error(result.stderr.toString());
  return result.stdout.toString().trim();
}

function commit(path: string, content: string): string {
  const target = join(root, path);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, content);
  git("add", path);
  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", path);
  return git("rev-parse", "HEAD");
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "branch-proof-test-"));
  git("init", "-qb", "dev");
  dev = commit("Cargo.lock", "initial dependencies");
  git("switch", "-qc", "branch");
  before = commit("crates/sample/src/lib.rs", "branch code");
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

function current(): BranchProof {
  return {
    branch: commit(RECORD, "Compared with the current branch."),
    dev,
    tree: git("rev-parse", "HEAD^{tree}"),
    fingerprint: inputs(root, "HEAD"),
    coverage: { "rust-lint": "workspace", "rust-test": "workspace", go: "none", bun: "workspace", quality: "repository", macos: "none" },
  };
}

function prior(): PriorRun {
  return {
    url: URL,
    sha: before,
    proof: {
      branch: before, dev, fingerprint: inputs(root, before) ?? "",
      groups: Object.fromEntries(["rust-lint", "rust-test", "bun"].map((group) =>
        [group, { coverage: "workspace", source: null, result: "success" }])),
    },
  };
}

test("a mockup record fix reuses completed code checks and leaves repository quality to run", () => {
  expect(reuse(root, before, current(), () => [prior()])).toEqual({ "rust-lint": URL, "rust-test": URL, bun: URL });
});

test.each(["crates/sample/src/dev.rs", ".github/workflows/gates.yml", "rust-toolchain.toml", "Cargo.lock"])(
  "a different merged %s requires fresh checks even for a mockup-only push",
  (path) => {
    const proof = current();
    const previous = prior();
    git("switch", "dev");
    const moved = commit(path, "new dev input");
    git("switch", "branch");
    git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "merge", "--no-edit", moved);
    expect(reuse(root, before, {
      ...proof, dev: moved, tree: git("rev-parse", "HEAD^{tree}"), fingerprint: inputs(root, "HEAD"),
    }, () => [previous])).toEqual({});
  },
);

test("missing proof leaves all selected checks to run", () => {
  expect(reuse(root, before, current(), () => [])).toEqual({});
});

test("reuse requires success at exactly the selected coverage for each group", () => {
  const previous = prior();
  previous.proof.groups["rust-lint"] = { coverage: "crates:sample", source: null, result: "success" };
  previous.proof.groups["rust-test"] = { coverage: "workspace", source: null, result: "failure" };
  expect(reuse(root, before, current(), () => [previous])).toEqual({ bun: URL });
});

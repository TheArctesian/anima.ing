import { describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// The job rust-test of gates.yml in parts (B8x): rust-build compiles one archive, each part runs a share.

interface Step {
  id?: string;
  uses?: string;
  run?: string;
  env?: Record<string, string>;
  with?: Record<string, string | number>;
}
interface Job {
  outputs?: Record<string, string>;
  strategy?: unknown;
  steps: Step[];
}

const ROOT = join(import.meta.dir, "..", "..");
const jobs = (Bun.YAML.parse(readFileSync(join(ROOT, ".github", "workflows", "gates.yml"), "utf8")) as { jobs: Record<string, Job> }).jobs;
const base = jobs["base"];
const build = jobs["rust-build"]?.steps ?? [];
const parts = jobs["rust-test"];
const ARCHIVE = '--archive "$RUNNER_TEMP/rust-tests.tar.zst"';

function shards(crates: string): string {
  const dir = mkdtempSync(join(tmpdir(), "gates-shards-"));
  try {
    const output = join(dir, "output");
    writeFileSync(output, "");
    const script = base?.steps.find((step) => step.id === "shards")?.run ?? "exit 9";
    const done = Bun.spawnSync(["bash", "-c", script], { env: { ...process.env, RUST_CRATES: crates, GITHUB_OUTPUT: output }, stdout: "pipe" });
    expect(done.exitCode).toBe(0);
    return readFileSync(output, "utf8");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

describe("the gates workflow: the Rust tests in parts (B8x)", () => {
  test.skipIf(process.platform === "win32")("each run has six parts; a branch that changed only tests of some crates has one", () => {
    expect(shards("")).toBe("rust_shards=[1,2,3,4,5,6]\n");
    expect(shards("anima-hub,anima-cli")).toBe("rust_shards=[1]\n");
  });

  test("the parts come from the job base, and one failed part stops no other part", () => {
    expect(base?.outputs?.["rust_shards"]).toBe("${{ steps.shards.outputs.rust_shards }}");
    expect(parts?.strategy).toEqual({ "fail-fast": false, matrix: { shard: "${{ fromJSON(needs.base.outputs.rust_shards) }}" } });
  });

  test("rust-build uploads the archive that it compiles", () => {
    expect(build.find((step) => step.run?.includes("--archive"))?.run).toContain(ARCHIVE);
    expect(build.find((step) => step.uses?.startsWith("actions/upload-artifact@"))?.with?.["name"]).toBe("rust-tests");
  });

  test("each part downloads that archive and runs its own share of it", () => {
    const steps = parts?.steps ?? [];
    expect(steps.find((step) => step.uses?.startsWith("actions/download-artifact@"))?.with).toEqual({ name: "rust-tests", path: "${{ runner.temp }}" });
    const run = steps.find((step) => step.run?.includes("--shard"));
    expect(run?.run).toContain(`${ARCHIVE} --shard "$SHARD/$SHARDS"`);
    expect(run?.env).toMatchObject({ SHARD: "${{ matrix.shard }}", SHARDS: "${{ strategy.job-total }}" });
  });
});

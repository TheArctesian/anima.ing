import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

interface Step { id?: string; run?: string; env?: Record<string, string> }
interface Workflow { jobs: Record<string, { outputs?: Record<string, string>; steps: Step[] }> }
const workflow = Bun.YAML.parse(readFileSync(join(import.meta.dir, "../../.github/workflows/gates.yml"), "utf8")) as Workflow;

test.skipIf(process.platform === "win32")("CQ-011 CI pins dev for candidates and the previous tip for a push to dev", () => {
  const root = mkdtempSync(join(tmpdir(), "anima-gates-baseline-"));
  const git = (...args: string[]): string => {
    const result = Bun.spawnSync(["git", "-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: root });
    expect(result.exitCode).toBe(0);
    return result.stdout.toString().trim();
  };
  try {
    git("init", "-q", "-b", "dev");
    git("commit", "--allow-empty", "-qm", "before");
    const before = git("rev-parse", "HEAD");
    git("commit", "--allow-empty", "-qm", "current");
    const current = git("rev-parse", "HEAD");
    git("remote", "add", "origin", root);
    git("update-ref", "refs/remotes/origin/dev", current);
    const output = join(root, "output");
    const step = workflow.jobs["base"]?.steps.find((each) => each.id === "dev");
    for (const [event, ref, calledRef, expected] of [
      ["push", "feature", "", current],
      ["push", "dev", "", before],
      ["workflow_dispatch", "train/test", "", current],
      ["push", "dev", current, current],
    ]) {
      writeFileSync(output, "");
      const result = Bun.spawnSync(["sh", "-c", step?.run ?? "exit 9"], {
        cwd: root,
        env: { ...process.env, EVENT: event, REF_NAME: ref, CALLED_REF: calledRef, BEFORE: before, GITHUB_OUTPUT: output, RUNNER_TEMP: root },
        stdout: "pipe", stderr: "pipe",
      });
      expect(result.exitCode).toBe(0);
      expect(readFileSync(output, "utf8").split("\n")).toContain(`baseline_sha=${expected}`);
    }
    expect(step?.env?.["BEFORE"]).toBe("${{ github.event.before }}");
    expect(workflow.jobs["base"]?.outputs?.["baseline_sha"]).toBe("${{ steps.dev.outputs.baseline_sha }}");
    const gate = workflow.jobs["bun"]?.steps.find((each) => each.run?.includes("--group bun,quality"));
    expect(gate?.env?.["BASE_REF"]).toBe("${{ inputs.base_ref || needs.base.outputs.baseline_sha }}");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const script = join(import.meta.dir, "..", "bin", "queue-staging-releases");
const repo = "owner/anima";

test.skipIf(process.platform === "win32")("only a qualified staging commit is dispatched to the enabled publishers", () => {
  const root = mkdtempSync(join(tmpdir(), "staging-distribution-"));
  const git = (...args: string[]): string => {
    const result = Bun.spawnSync(["git", "-c", "user.name=t", "-c", "user.email=t@test.invalid", ...args], { cwd: root });
    if (result.exitCode !== 0) throw new Error(result.stderr.toString());
    return result.stdout.toString().trim();
  };
  try {
    git("init", "-q", "-b", "main");
    const workflow = ".github/workflows/gates.yml";
    mkdirSync(join(root, ".github/workflows"), { recursive: true });
    writeFileSync(join(root, workflow), "name: gates\n");
    git("add", workflow);
    git("commit", "-qm", "staging candidate");
    const source = git("rev-parse", "HEAD");
    const tree = git("rev-parse", "HEAD^{tree}");
    const policy = git("rev-parse", `HEAD:${workflow}`);
    git("update-ref", "refs/remotes/origin/staging", source);
    const bin = join(root, ".git");
    writeFileSync(join(bin, "gh"), `#!/bin/sh
case "$*" in
  'api repos/owner/anima/actions/workflows/staging.yml/runs?branch=main&status=success&per_page=15') printf '%s\\n' "$TEST_RUNS" ;;
  'api repos/owner/anima/actions/runs/7/attempts/2/jobs?per_page=100') printf '%s\\n' "$TEST_JOBS" ;;
  'run list '*testflight.yml*) printf '%s\\n' "$TESTFLIGHT_RUNS" ;;
  'run list '*) echo 0 ;;
  'workflow run '*) printf '%s\\n' "$*" ;;
  *) exit 9 ;;
esac
`, { mode: 0o755 });
    const workflow_runs = [{
      id: 7, run_attempt: 2, path: ".github/workflows/staging.yml", head_branch: "main",
      event: "schedule", status: "completed", conclusion: "success",
      repository: { full_name: repo }, head_repository: { full_name: repo },
    }];
    const names = ["gates / base", "gates / rust-lint", "gates / rust-test", "gates / go", "gates / bun",
      "gates / macos", "gates / passed", `Qualified ${tree} ${policy}`];
    const jobs = names.map((name) => ({ name, status: "completed", conclusion: "success" }));
    function queue(overrides: Record<string, string> = {}): string[] {
      const result = Bun.spawnSync(["sh", script], {
        cwd: root,
        env: {
          ...process.env, PATH: `${bin}:${process.env["PATH"] ?? ""}`, GITHUB_REPOSITORY: repo,
          TESTFLIGHT_STAGING: "on", OS_RELEASES: "on", TESTFLIGHT_RUNS: "0",
          TEST_RUNS: JSON.stringify({ workflow_runs }), TEST_JOBS: JSON.stringify({ jobs }), ...overrides,
        },
      });
      expect(result.exitCode).toBe(0);
      return result.stdout.toString().trim().split("\n").filter(Boolean);
    }
    const expected = (workflowName: string) => `workflow run ${workflowName} --repo ${repo} --ref staging -f source=${source}`;
    expect(queue()).toEqual([expected("testflight.yml"), expected("os-release.yml")]);
    expect(queue({ TESTFLIGHT_RUNS: "1" })).toEqual([expected("os-release.yml")]);
    expect(queue({ OS_RELEASES: "off" })).toEqual([expected("testflight.yml")]);
    expect(queue({ TEST_JOBS: JSON.stringify({ jobs: jobs.filter(({ name }) => name !== "gates / macos") }) })).toEqual([]);
    git("update-ref", "-d", "refs/remotes/origin/staging");
    expect(queue()).toEqual([]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

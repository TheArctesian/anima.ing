import { describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const script = join(import.meta.dir, "..", "bin", "dispatch-hosted-hub");
const revision = "a".repeat(40);

// The handoff script runs in an Ubuntu release job and this fixture uses a POSIX Bash path.
describe.skipIf(process.platform === "win32")("the POSIX hosted release handoff", () => {
  test.each(["canary", "rollout"])("the %s handoff prints the exact private dispatch without a token", (stage) => {
    const folder = mkdtempSync(join(tmpdir(), "hosted-hub-handoff-"));
    try {
      const summary = join(folder, "summary");
      const result = Bun.spawnSync({
        cmd: ["/bin/bash", script, stage, "0.8.25", revision, "1234"],
        env: { PATH: folder, GH_TOKEN: "", GITHUB_STEP_SUMMARY: summary },
      });
      expect(result.exitCode).toBe(0);
      const handoff = readFileSync(summary, "utf8");
      expect(handoff).toContain(`Manual hosted ${stage} dispatch required.`);
      expect(handoff).toContain(
        `gh workflow run hosted-hub-release.yml --repo TheArctesian/anima-cloud --ref main -f stage=${stage} -f version=0.8.25 -f commit=${revision} -f source_run=1234`,
      );
      if (stage === "canary") expect(handoff).toContain("before approving the hosted-hub-production review");
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });

  test("a malformed release run fails before the manual handoff", () => {
    const result = Bun.spawnSync({
      cmd: ["/bin/bash", script, "canary", "0.8.25", revision, "not-a-run"],
      env: { PATH: "", GH_TOKEN: "" },
    });
    expect(result.exitCode).toBe(2);
    expect(result.stdout.toString()).toBe("");
  });
});

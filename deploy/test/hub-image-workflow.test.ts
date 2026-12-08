import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..", "..");
const RAW = readFileSync(join(ROOT, ".github", "workflows", "hub-image.yml"), "utf8");

interface Step {
  uses?: string;
  run?: string;
  with?: Record<string, string | boolean | number>;
}
interface Job {
  "runs-on": string;
  environment?: string;
  if?: string;
  needs?: string;
  permissions?: Record<string, string>;
  steps: Step[];
}
interface Workflow {
  on: Record<string, unknown>;
  permissions: Record<string, string>;
  jobs: Record<string, Job>;
}

const workflow = Bun.YAML.parse(RAW) as Workflow;
const jobs = Object.entries(workflow.jobs);
const steps = jobs.flatMap(([, job]) => job.steps);

describe("the hub image workflow (hub-image.yml)", () => {
  test("image branches and the stable release can use the same build", () => {
    expect(workflow.on["push"]).toEqual({ branches: ["image/**"] });
    expect(Object.keys(workflow.on).sort()).toEqual(["push", "workflow_call"]);
  });

  test("only the protected main publisher may write release assets", () => {
    expect(RAW).not.toContain("secrets.");
    expect(workflow.permissions).toEqual({});
    for (const [name, job] of jobs) {
      if (name === "publish") {
        expect(job.permissions).toEqual({ contents: "write" });
        expect(job.environment).toBe("release-publish");
        expect(job.needs).toBe("image");
        for (const guard of ["github.event_name == 'push'", "github.ref == 'refs/heads/main'",
          "inputs.release_version != ''", "vars.ANIMA_PUBLIC_RELEASES == 'on'"]) {
          expect(job.if).toContain(guard);
        }
      } else {
        expect(job.permissions, name).toEqual({ contents: "read" });
        expect(job.environment, name).toBeUndefined();
      }
      expect(job["runs-on"], name).toBe("ubuntu-24.04");
    }
    for (const step of steps.filter((each) => each.uses?.startsWith("actions/checkout@"))) {
      expect(step.with?.["persist-credentials"]).toBe(false);
    }
  });

  test("the build uploads a short-lived artifact without a registry", () => {
    const scripts = steps.map((step) => step.run ?? "").join("\n");
    expect(scripts).not.toMatch(/docker (login|push)|--push\b|ghcr\.io/);
    const upload = steps.find((step) => step.uses?.startsWith("actions/upload-artifact@"));
    expect(upload?.with?.["retention-days"]).toBe(3);
  });

  test("each action is pinned to a commit, and no run script holds an expression", () => {
    for (const step of steps) {
      if (step.uses !== undefined) expect(step.uses).toMatch(/^[\w.-]+\/[\w.-]+@[0-9a-f]{40}$/);
      expect(step.run ?? "").not.toContain("${{");
    }
  });
});

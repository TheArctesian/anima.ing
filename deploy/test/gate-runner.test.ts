import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

// The job `macos` of the workflow `gates` on a Mac of the operator (task B8y, deploy/gate-runner/).
const ROOT = join(import.meta.dir, "..", "..");
const WORKFLOWS = join(ROOT, ".github", "workflows");
const RAW = readFileSync(join(WORKFLOWS, "gates.yml"), "utf8");

interface Workflow {
  on: Record<string, unknown>;
  jobs: Record<string, { "runs-on"?: string }>;
}

const workflow = Bun.YAML.parse(RAW) as Workflow;

/**
 * Reads the one form of `runs-on` that the job macos may have, and gives the runner that GitHub
 * selects for a value of the variable ANIMA_MAC_RUNNER. GitHub compares strings with no case.
 */
function macRunner(runsOn: string): (value: string) => string | string[] {
  const form = /^\$\{\{ vars\.ANIMA_MAC_RUNNER == '(\w+)' && fromJSON\('(\[[^']*\])'\) \|\| '([\w.-]+)' \}\}$/.exec(runsOn);
  if (form === null) throw new Error(`unexpected runs-on of the job macos: ${runsOn}`);
  const [, switchOn = "", labels = "[]", hosted = ""] = form;
  return (value) => (value.toLowerCase() === switchOn.toLowerCase() ? (JSON.parse(labels) as string[]) : hosted);
}

describe("the gates workflow on the operator's Mac (R-NEW-gaterunners)", () => {
  test("R-NEW-gaterunners the job macos runs on macos-15 unless ANIMA_MAC_RUNNER is on", () => {
    const label = macRunner(workflow.jobs["macos"]?.["runs-on"] ?? "");
    for (const value of ["", "off", "yes", "true", "1"]) expect(label(value)).toBe("macos-15");
    expect(label("on")).toEqual(["self-hosted", "macOS", "ARM64", "anima-vm"]);
    // The labels of the operator's Mac appear nowhere else.
    expect(RAW.split("anima-vm").length - 1).toBe(1);
  });

  test("R-NEW-gaterunners neither the gates nor a workflow that calls them has a pull request trigger", () => {
    const callers = readdirSync(WORKFLOWS)
      .filter((file) => /\.ya?ml$/.test(file))
      .map((file) => [file, readFileSync(join(WORKFLOWS, file), "utf8")] as const)
      .filter(([file, text]) => file === "gates.yml" || text.includes("uses: ./.github/workflows/gates.yml"));
    expect(callers.length).toBeGreaterThan(1);
    for (const [file, text] of callers) {
      const triggers = Object.keys((Bun.YAML.parse(text) as Workflow).on);
      expect(triggers.filter((trigger) => trigger.startsWith("pull_request")), file).toEqual([]);
    }
  });
});

// The Mac build of the nightly on the same Mac, behind its own switch (R-NEW-gaterunners, point 5).
const NIGHTLY_RAW = readFileSync(join(WORKFLOWS, "nightly.yml"), "utf8");

interface NightlyBuild {
  "runs-on"?: string;
  strategy?: { matrix?: { include?: { target: string; runner: string }[] } };
}

/**
 * Reads the one form of `runs-on` that the job build of the nightly may have, and gives the runner that GitHub
 * selects for a target of the matrix and a value of the variable ANIMA_MAC_NIGHTLY_RUNNER.
 */
function nightlyRunner(runsOn: string): (target: string, runner: string, value: string) => string | string[] {
  const form =
    /^\$\{\{ matrix\.target == '([\w-]+)' && vars\.ANIMA_MAC_NIGHTLY_RUNNER == '(\w+)' && fromJSON\('(\[[^']*\])'\) \|\| matrix\.runner \}\}$/.exec(
      runsOn,
    );
  if (form === null) throw new Error(`unexpected runs-on of the nightly build: ${runsOn}`);
  const [, mac = "", switchOn = "", labels = "[]"] = form;
  return (target, runner, value) =>
    target === mac && value.toLowerCase() === switchOn.toLowerCase() ? (JSON.parse(labels) as string[]) : runner;
}

describe("the nightly Mac build on the operator's Mac (R-NEW-gaterunners)", () => {
  const build = (Bun.YAML.parse(NIGHTLY_RAW) as { jobs: Record<string, NightlyBuild> }).jobs["build"];
  const include = build?.strategy?.matrix?.include ?? [];

  test("R-NEW-gaterunners only the Mac build moves, and only while ANIMA_MAC_NIGHTLY_RUNNER is on", () => {
    const label = nightlyRunner(build?.["runs-on"] ?? "");
    expect(include.map((each) => each.target).sort()).toEqual(["darwin-universal", "linux-x86_64"]);
    for (const { target, runner } of include) {
      for (const value of ["", "off", "yes", "true", "1"]) expect(label(target, runner, value)).toBe(runner);
    }
    expect(label("darwin-universal", "macos-15", "on")).toEqual(["self-hosted", "macOS", "ARM64", "anima-vm"]);
    expect(label("linux-x86_64", "ubuntu-22.04", "on")).toBe("ubuntu-22.04");
    // The switch of the gates does not move the nightly, and the labels of the Mac appear only in the switch.
    expect(NIGHTLY_RAW).not.toContain("vars.ANIMA_MAC_RUNNER ");
    expect(NIGHTLY_RAW.split("anima-vm").length - 1).toBe(1);
  });

  test("R-NEW-gaterunners no workflow that calls the nightly has a pull request trigger", () => {
    const callers = readdirSync(WORKFLOWS)
      .filter((file) => /\.ya?ml$/.test(file))
      .map((file) => [file, readFileSync(join(WORKFLOWS, file), "utf8")] as const)
      .filter(([, text]) => text.includes("uses: ./.github/workflows/nightly.yml"));
    expect(callers.length).toBeGreaterThan(0);
    for (const [file, text] of [["nightly.yml", NIGHTLY_RAW] as const, ...callers]) {
      const triggers = Object.keys((Bun.YAML.parse(text) as Workflow).on);
      expect(triggers.filter((trigger) => trigger.startsWith("pull_request")), file).toEqual([]);
    }
  });
});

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

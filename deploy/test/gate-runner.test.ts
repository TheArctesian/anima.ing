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

describe("the gates workflow on the operator's Mac (R-805)", () => {
  test("R-805 the job macos runs on macos-15 unless ANIMA_MAC_RUNNER is on", () => {
    const label = macRunner(workflow.jobs["macos"]?.["runs-on"] ?? "");
    for (const value of ["", "off", "yes", "true", "1"]) expect(label(value)).toBe("macos-15");
    expect(label("on")).toEqual(["self-hosted", "macOS", "ARM64", "anima-vm"]);
    // The labels of the operator's Mac appear nowhere else.
    expect(RAW.split("anima-vm").length - 1).toBe(1);
  });

  test("R-805 neither the gates nor a workflow that calls them has a pull request trigger", () => {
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

// The Mac build of the nightly on the same Mac, behind its own switch (R-805, point 5).
const NIGHTLY_RAW = readFileSync(join(WORKFLOWS, "nightly.yml"), "utf8");

interface NightlyBuild {
  "runs-on"?: string;
  strategy?: { matrix?: { include?: { target: string; runner: string; environment: string }[] } };
}

const mac = `fromJSON('["self-hosted","macOS","ARM64","anima-vm"]')`;
const linux = `fromJSON('["self-hosted","Linux","X64","anima-linux-vm"]')`;

describe("disposable desktop builders (R-805, B8z)", () => {
  test("the nightly routes each platform independently with the matrix as fallback", () => {
    const build = (Bun.YAML.parse(NIGHTLY_RAW) as { jobs: Record<string, NightlyBuild> }).jobs["build"];
    expect(build?.strategy?.matrix?.include).toEqual([
      { target: "darwin-universal", runner: "macos-15", environment: "release" },
      { target: "linux-x86_64", runner: "ubuntu-22.04", environment: "nightly-linux" },
    ]);
    expect(build?.["runs-on"]).toBe(
      "${{ matrix.target == 'darwin-universal' && vars.ANIMA_MAC_NIGHTLY_RUNNER == 'on' && " +
        mac + " || matrix.target == 'linux-x86_64' && vars.ANIMA_LINUX_NIGHTLY_RUNNER == 'on' && " + linux + " || matrix.runner }}",
    );
    expect(NIGHTLY_RAW).not.toContain("vars.ANIMA_MAC_RUNNER ");
  });

  test("stable builders require a main push and never route publishing or updater signing", () => {
    const raw = readFileSync(join(WORKFLOWS, "release.yml"), "utf8");
    const release = Bun.YAML.parse(raw) as Workflow;
    const guard = "${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && vars.ANIMA_";
    expect(release.jobs["macos"]?.["runs-on"]).toBe(guard + "MAC_RELEASE_RUNNER == 'on' && " + mac + " || 'macos-15' }}");
    expect(release.jobs["linux"]?.["runs-on"]).toBe(guard + "LINUX_RELEASE_RUNNER == 'on' && " + linux + " || 'ubuntu-22.04' }}");
    expect(raw.match(/self-hosted/g)).toHaveLength(2);
    expect(NIGHTLY_RAW.match(/self-hosted/g)).toHaveLength(2);
  });

  test("R-805 no workflow that calls the nightly has a pull request trigger", () => {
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

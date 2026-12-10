import { describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gateList } from "../../quality/src/gates/gates.ts";

const ROOT = join(import.meta.dir, "..", "..");
const RAW = readFileSync(join(ROOT, ".github", "workflows", "gates.yml"), "utf8");

interface Step {
  id?: string;
  name?: string;
  uses?: string;
  run?: string;
  env?: Record<string, string>;
  with?: Record<string, string | boolean | number>;
}
interface Job {
  uses?: string;
  "runs-on": string;
  if?: string;
  needs?: string[];
  environment?: string;
  permissions?: Record<string, string>;
  steps: Step[];
}
interface Workflow {
  on: Record<string, unknown>;
  permissions: Record<string, string>;
  jobs: Record<string, Job>;
}

const workflow = Bun.YAML.parse(RAW) as Workflow;
const jobs = Object.entries(workflow.jobs).map(([name, job]) => [name, { ...job, steps: job.steps ?? [] }] as const);
const steps = jobs.flatMap(([, job]) => job.steps);
// The Mac job runs deploy/bin/macos-tests in addition to the shared list.
const gateJobs = jobs.filter(([name]) => !["passed", "base", "macos"].includes(name));

/** Mirrors the gate selection of `quality/bin/gates.ts`. */
function gatesThatRun(): string[] {
  const full = gateList("x");
  return steps.flatMap((step) => {
    const command = /quality\/bin\/gates\.ts(.*)/.exec(step.run ?? "")?.[1];
    // These modes run no gate of the list.
    if (command === undefined || /^\s*--(alone|jobs|dev-push|train-macos|windows-lint)\b/.test(command)) return [];
    const groups = /--group (\S+)/.exec(command)?.[1]?.split(",");
    const named = /--gate (\S+)/.exec(command)?.[1]?.split(",");
    return full
      .filter((gate) => groups === undefined || groups.includes(gate.group))
      .filter((gate) => named === undefined || named.includes(gate.name))
      .map((gate) => gate.name);
  });
}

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

describe("the gates workflow (gates.yml)", () => {
  test("CQ-010 the jobs together run each gate of the list one time", () => {
    const all = gateList("x").map((gate) => gate.name);
    expect(gatesThatRun().sort()).toEqual([...all].sort());
  });

  test("it holds no secret, no environment and no token that can write", () => {
    expect(RAW).not.toContain("secrets.");
    expect(RAW).not.toContain("secrets:");
    expect(workflow.permissions).toEqual({});
    for (const [name, job] of jobs) {
      expect(job.environment, name).toBeUndefined();
      expect(Object.values(job.permissions ?? {}).filter((value) => value !== "read"), name).toEqual([]);
      // Only the job base reads the runs of the gates, to find the trees of dev that already passed.
      const readable = name === "base" ? ["contents", "actions"] : ["contents"];
      expect(Object.keys(job.permissions ?? {}).filter((key) => !readable.includes(key)), name).toEqual([]);
    }
    for (const step of steps.filter((each) => each.uses?.startsWith("actions/checkout@"))) {
      expect(step.with?.["persist-credentials"]).toBe(false);
    }
  });

  test("PRO-044 no pull request starts it, and only the job macos can leave the machines of GitHub", () => {
    expect(Object.keys(workflow.on).sort()).toEqual(["push", "workflow_call", "workflow_dispatch"]);
    // A branch image/* only starts the hub image (hub-image.yml) at a commit that passed already.
    expect(workflow.on["push"]).toEqual({ "branches-ignore": ["main", "staging", "train/**", "image/**", "platform/windows-desktop"] });
    for (const [name, job] of jobs) {
      expect(job.uses, name).toBeUndefined();
      if (name !== "macos") expect(job["runs-on"], name).toBe("ubuntu-24.04");
    }
  });

  test("R-NEW-gaterunners the job macos runs on macos-15 unless ANIMA_MAC_RUNNER is on", () => {
    const label = macRunner(workflow.jobs["macos"]?.["runs-on"] ?? "");
    for (const value of ["", "off", "yes", "true", "1"]) expect(label(value)).toBe("macos-15");
    expect(label("on")).toEqual(["self-hosted", "macOS", "ARM64", "anima-vm"]);
    // The labels of the operator's Mac appear nowhere else.
    expect(RAW.split("anima-vm").length - 1).toBe(1);
  });

  test("R-NEW-gaterunners no workflow that calls the gates has a pull request trigger", () => {
    const folder = join(ROOT, ".github", "workflows");
    const callers = readdirSync(folder)
      .filter((file) => /\.ya?ml$/.test(file))
      .map((file) => [file, readFileSync(join(folder, file), "utf8")] as const)
      .filter(([, text]) => text.includes("uses: ./.github/workflows/gates.yml"));
    expect(callers.length).toBeGreaterThan(0);
    for (const [file, text] of callers) {
      const triggers = Object.keys((Bun.YAML.parse(text) as Workflow).on);
      expect(triggers.filter((trigger) => trigger.startsWith("pull_request")), file).toEqual([]);
    }
  });

  test("each action is pinned to a commit, and no run script holds an expression", () => {
    for (const step of steps) {
      if (step.uses !== undefined) expect(step.uses).toMatch(/^[\w.-]+\/[\w.-]+@[0-9a-f]{40}$/);
      expect(step.run ?? "").not.toContain("${{");
    }
  });

  test("R-252 each job of the gates tests the branch as merged with the dev that the job `base` read", () => {
    expect(workflow.jobs["base"]?.steps.some((step) => step.with?.["name"] === "tested-base")).toBe(true);
    // The file stays out of the checkout: `--jobs` counts an untracked file as a change of the branch.
    expect(workflow.jobs["base"]?.steps.find((step) => step.with?.["name"] === "tested-base")?.with?.["path"]).toBe("${{ runner.temp }}/tested-base");
    expect(workflow.jobs["base"]?.steps.find((step) => step.id === "dev")?.run).toContain('> "$RUNNER_TEMP/tested-base"');
    for (const [name, job] of gateJobs) {
      expect(job.needs, name).toEqual("base" as unknown as string[]);
      const merge = job.steps.find((step) => step.run?.includes("gates-merge.sh"));
      expect(merge?.env?.["DEV_SHA"], name).toBe("${{ needs.base.outputs.dev_sha }}");
      const checkout = job.steps.find((step) => step.uses?.startsWith("actions/checkout@"));
      expect(checkout?.with?.["fetch-depth"], name).toBe(0);
      const order = job.steps.map((step) => step.run ?? "");
      expect(order.findIndex((run) => run.includes("gates-merge.sh")), name).toBeLessThan(
        order.findIndex((run) => run.includes("quality/bin/gates.ts")),
      );
    }
  });

  test("the jobs of the gates read the Rust cache and never write it: only the workflow rust-cache does", () => {
    for (const step of steps.filter((each) => each.uses?.startsWith("Swatinem/rust-cache@"))) {
      expect(step.with?.["save-if"]).toBe(false);
    }
  });
});


describe("the gates workflow: each crate alone", () => {
  test("the job rust-lint checks each crate alone, as the release builds `anima` and the application", () => {
    const lint = workflow.jobs["rust-lint"]?.steps.map((step) => step.run ?? "") ?? [];
    const merged = lint.findIndex((run) => run.includes("gates-merge.sh"));
    const alone = lint.findIndex((run) => run.includes("quality/bin/gates.ts --alone"));
    expect(merged).toBeGreaterThan(-1);
    expect(alone).toBeGreaterThan(merged);
  });
});

describe("the gates workflow: the tests that only a Mac runs", () => {
  const job = workflow.jobs["macos"];

  test("it runs deploy/bin/macos-tests on the common native gate after the merge step", () => {
    expect(job?.needs).toEqual("base" as unknown as string[]);
    const runs = job?.steps.map((step) => step.run ?? "") ?? [];
    const merged = runs.findIndex((run) => run.includes("gates-merge.sh"));
    expect(job?.steps.find((step) => step.run?.includes("gates-merge.sh"))?.env?.["DEV_SHA"]).toBe("${{ needs.base.outputs.dev_sha }}");
    expect(job?.steps.find((step) => step.uses?.startsWith("actions/checkout@"))?.with?.["ref"]).toBe("${{ inputs.ref }}");
    expect(merged).toBeGreaterThan(-1);
    expect(runs.findIndex((run) => run.includes("sh deploy/bin/macos-tests"))).toBeGreaterThan(merged);
  });
});

test("the job `passed` waits for each job and fails when one did not pass", () => {
  const passed = workflow.jobs["passed"];
  expect(passed?.needs?.sort()).toEqual(["base", "macos", ...gateJobs.map(([name]) => name)].sort());
  expect(passed?.if).toBe("always()");
  expect(steps.some((step) => step.run?.includes("--windows-lint"))).toBe(false);
});

test.skipIf(process.platform === "win32")("the train rejects failed native checks and accepts only the allowed skips", () => {
  const script = workflow.jobs["passed"]?.steps[0]?.run ?? "exit 9";
  const gate = (rust: string, results: object, macos = "false"): number =>
    Bun.spawnSync(["sh", "-c", script], {
      env: { ...process.env, RUST_NEEDED: rust, MACOS_NEEDED: macos, RESULTS: JSON.stringify(results) },
      stdout: "pipe", stderr: "pipe",
    }).exitCode;
  expect(gate("true", { macos: { result: "success" }, "rust-test": { result: "success" } })).toBe(0);
  expect(gate("false", { macos: { result: "skipped" }, "rust-test": { result: "skipped" }, "rust-lint": { result: "skipped" } })).toBe(0);
  for (const result of ["failure", "cancelled"]) {
    expect(gate("true", { macos: { result }, "rust-test": { result: "success" } })).not.toBe(0);
  }
  expect(gate("true", { "rust-test": { result: "skipped" } })).not.toBe(0);
  expect(gate("false", { bun: { result: "skipped" } })).not.toBe(0);
  expect(gate("true", { macos: { result: "skipped" }, "rust-test": { result: "success" } }, "true")).not.toBe(0);
  expect(gate("true", { "rust-test": { result: "success" } }, "true")).not.toBe(0);
  expect(gate("true", { macos: { result: "skipped" } }, "")).not.toBe(0);
});

describe("the gates workflow: a branch that changed only tests", () => {
  test("each step of the Rust jobs that runs the gates takes the crates that the job `base` named", () => {
    const base = workflow.jobs["base"] as unknown as { outputs?: Record<string, string> };
    expect(base.outputs?.["rust_crates"]).toBe("${{ steps.jobs.outputs.rust_crates }}");
    for (const name of ["rust-lint", "rust-test"]) {
      const runs = workflow.jobs[name]?.steps.filter((step) => step.run?.includes("quality/bin/gates.ts")) ?? [];
      expect(runs.length, name).toBeGreaterThan(0);
      for (const step of runs) expect(step.env?.["GATES_RUST_CRATES"], `${name}: ${step.name ?? ""}`).toBe("${{ needs.base.outputs.rust_crates }}");
    }
  });
});

describe("the gates workflow: a push to dev", () => {
  const script = workflow.jobs["base"]?.steps.find((step) => step.id === "jobs")?.run ?? "exit 9";
  const FALLBACK = "rust=true\ngo=true\ndocuments_only=false\n";

  /** Runs the step under bash, as GitHub does, with a stub `bun` that logs its arguments and FAST_BASE. */
  function choose(env: { EVENT: string; REF_NAME: string; CALLED_REF: string; DEV_SHA: string }, bunExit = 0) {
    const dir = mkdtempSync(join(tmpdir(), "gates-jobs-"));
    try {
      const log = join(dir, "bun.log");
      const output = join(dir, "output");
      writeFileSync(output, "");
      writeFileSync(join(dir, "bun"), `#!/bin/sh\nprintf '%s|%s\\n' "$FAST_BASE" "$*" >> '${log}'\necho chosen=yes\nexit ${bunExit}\n`, { mode: 0o755 });
      const result = Bun.spawnSync(["bash", "-c", script], {
        env: { ...process.env, ...env, PATH: `${dir}:${process.env["PATH"] ?? ""}`, BEFORE: "b4f0re", GITHUB_OUTPUT: output, FAST_BASE: "" },
        stderr: "pipe",
      });
      return { exit: result.exitCode, bun: existsSync(log) ? readFileSync(log, "utf8") : "", output: readFileSync(output, "utf8") };
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }

  test("only a push to dev itself, not a branch, a train or a call, chooses its jobs by the trees that passed", () => {
    const none = { CALLED_REF: "", DEV_SHA: "" };
    expect(choose({ EVENT: "push", REF_NAME: "dev", ...none })).toEqual({ exit: 0, bun: "|quality/bin/gates.ts --dev-push b4f0re\n", output: "chosen=yes\n" });
    expect(choose({ EVENT: "push", REF_NAME: "feature", ...none })).toEqual({ exit: 0, bun: "", output: FALLBACK });
    expect(choose({ EVENT: "workflow_dispatch", REF_NAME: "dev", ...none })).toEqual({ exit: 0, bun: "", output: FALLBACK });
    expect(choose({ EVENT: "push", REF_NAME: "dev", CALLED_REF: "refs/heads/x", DEV_SHA: "" })).toEqual({ exit: 0, bun: "", output: FALLBACK });
    expect(choose({ EVENT: "push", REF_NAME: "feature", CALLED_REF: "", DEV_SHA: "abc" })).toEqual({ exit: 0, bun: "abc|quality/bin/gates.ts --jobs\n", output: "chosen=yes\n" });
    expect(choose({ EVENT: "push", REF_NAME: "dev", ...none }, 1).exit).not.toBe(0);
  });

  test("a push to dev waits for the run of dev before it; each other branch stops its older run", () => {
    const concurrency = (Bun.YAML.parse(RAW) as { concurrency: { group: string; "cancel-in-progress": string } }).concurrency;
    expect(concurrency.group).toBe("gates-${{ github.workflow }}-${{ inputs.ref || github.ref }}");
    // The same ref as the group, both of its spellings: the push of dev, and a call or dispatch that names it.
    expect(concurrency["cancel-in-progress"]).toBe("${{ (inputs.ref || github.ref) != 'refs/heads/dev' && (inputs.ref || github.ref) != 'dev' }}");
  });

  test("the Mac job and the aggregate verdict read the same required flag", () => {
    expect(workflow.jobs["macos"]?.if).toBe("needs.base.outputs.macos_required == 'true'");
    expect(workflow.jobs["passed"]?.steps[0]?.env?.["MACOS_NEEDED"]).toBe("${{ needs.base.outputs.macos_required }}");
  });
});

describe("the workflow that merges into dev (merge-to-dev.yml; R-252)", () => {
  const raw = readFileSync(join(ROOT, ".github", "workflows", "merge-to-dev.yml"), "utf8");
  const merge = (Bun.YAML.parse(raw) as Workflow).jobs["merge"];
  const script = readFileSync(join(ROOT, ".github", "workflows", "merge-to-dev.sh"), "utf8");

  test("for a push it takes only a branch of this repository whose gates passed, and never dev, main or a fork", () => {
    for (const part of [
      "github.event.workflow_run.conclusion == 'success'",
      "github.event.workflow_run.event == 'push'",
      "github.event.workflow_run.head_repository.full_name == github.repository",
      "github.event.workflow_run.head_branch != 'dev'",
      "github.event.workflow_run.head_branch != 'main'",
    ]) {
      expect(merge?.if).toContain(part);
    }
    expect(merge?.["runs-on"]).toBe("ubuntu-24.04");
    expect(merge?.steps.find((each) => each.uses?.startsWith("actions/checkout@"))?.with?.["ref"]).toBe("dev");
    expect(raw).not.toContain("refs/heads/main");
    expect(script).not.toContain("main");
  });

  test("the end of the gates of a train starts it too, with each conclusion, so that a failed train is split", () => {
    expect(merge?.if).toContain("github.event.workflow_run.event == 'workflow_dispatch'");
    expect(merge?.if).toContain("startsWith(github.event.workflow_run.head_branch, 'train/')");
    expect(merge?.if).toContain("!startsWith(github.event.workflow_run.head_branch, 'train/')");
  });

  test("it reads the rule of dev first, then runs one step of the train; it starts no gates of a branch and none of dev", () => {
    const rule = script.indexOf("quality/merge-rule.json");
    const train = script.indexOf("bun quality/bin/train.ts");
    expect(rule).toBeGreaterThan(-1);
    expect(train).toBeGreaterThan(rule);
    expect(script).not.toContain("gh run rerun");
    expect(script.match(/gh workflow run.*/g)).toEqual(["gh workflow run merge-to-dev.yml"]);
  });

  test("each action is pinned to a commit, and no run script holds an expression", () => {
    for (const step of merge?.steps ?? []) {
      if (step.uses !== undefined) expect(step.uses).toMatch(/^[\w.-]+\/[\w.-]+@[0-9a-f]{40}$/);
      expect(step.run ?? "").not.toContain("${{");
    }
  });
});

describe.skipIf(process.platform === "win32")("while a train is on the way, nothing else wakes it: the script stays, then starts the workflow again", () => {
  /** `trains` says, for each step, if a train exists after it. */
  function steps(trains: boolean[], seconds: number, rule = '{"mergeWithoutCheck": true, "fullGates": "github"}'): string[] {
    const dir = mkdtempSync(join(tmpdir(), "merge-to-dev-"));
    mkdirSync(join(dir, "bin"));
    mkdirSync(join(dir, "quality"));
    writeFileSync(join(dir, "quality", "merge-rule.json"), rule);
    writeFileSync(join(dir, "trains"), trains.map((each) => (each ? "sha\trefs/heads/train/a" : "")).join("\n"));
    const log = `echo "$(basename "$0") $*" >> "${dir}/log"`;
    const stand: Record<string, string> = {
      bun: log,
      gh: log,
      sleep: log,
      git: `[ "$1" = ls-remote ] || exit 0\nn=$(grep -c '^bun' "${dir}/log")\nsed -n "\${n}p" "${dir}/trains"`,
    };
    for (const [name, body] of Object.entries(stand)) writeFileSync(join(dir, "bin", name), `#!/bin/sh\n${body}\n`, { mode: 0o755 });
    const env = { PATH: `${join(dir, "bin")}:/usr/bin:/bin`, TRAIN_WATCH_SECONDS: String(seconds), TRAIN_WATCH_PAUSE: "0" };
    const done = Bun.spawnSync(["/bin/sh", join(ROOT, ".github", "workflows", "merge-to-dev.sh")], { cwd: dir, env });
    expect(done.exitCode).toBe(0);
    const said = existsSync(join(dir, "log")) ? readFileSync(join(dir, "log"), "utf8").trim().split("\n") : [];
    rmSync(dir, { recursive: true });
    return said.filter((line) => !line.startsWith("sleep"));
  }
  const step = "bun quality/bin/train.ts";

  test("no train after the step: one step, and nothing is started", () => {
    expect(steps([false], 600)).toEqual([step]);
  });

  test("a train on the way: it does a step again until no train is left, so the train lands with no event", () => {
    expect(steps([true, true, false], 600)).toEqual([step, step, step]);
  });

  test("the train is still on the way when the time ends: it starts the workflow again, one time", () => {
    expect(steps([true], 0)).toEqual([step, "gh workflow run merge-to-dev.yml"]);
  });

  test("the rule of dev is off: no step and no start", () => {
    expect(steps([true], 600, '{"mergeWithoutCheck": false, "fullGates": "github"}')).toEqual([]);
  });
});

describe("the workflow rust-cache (rust-cache.yml)", () => {
  const cacheRaw = readFileSync(join(ROOT, ".github", "workflows", "rust-cache.yml"), "utf8");
  const cache = Bun.YAML.parse(cacheRaw) as { on: Record<string, unknown>; jobs: Record<string, Job> };
  const cacheSteps = Object.values(cache.jobs).flatMap((job) => job.steps ?? []);
  const keysOf = (all: Step[]) => all.filter((step) => step.uses?.startsWith("Swatinem/rust-cache@")).map((step) => step.with?.["shared-key"]);

  test("it writes the caches only on main, the one branch whose caches each branch can read", () => {
    for (const step of cacheSteps.filter((each) => each.uses?.startsWith("Swatinem/rust-cache@"))) {
      expect(step.with?.["save-if"]).toBe("${{ github.ref == 'refs/heads/main' }}");
    }
    expect(Object.keys(cache.on).sort()).toEqual(["push", "schedule", "workflow_dispatch"]);
  });

  test("it warms the keys of the Rust jobs of the gates, from the tree of dev", () => {
    expect(keysOf(cacheSteps).sort()).toEqual(["gates-lint", "gates-test", "windows-gates"]);
    const windows = Bun.YAML.parse(readFileSync(join(ROOT, ".github", "workflows", "windows-trial.yml"), "utf8")) as { jobs: Record<string, Job> };
    const windowsSteps = Object.values(windows.jobs).flatMap((job) => job.steps ?? []);
    for (const step of windowsSteps.filter((each) => each.uses?.startsWith("Swatinem/rust-cache@"))) expect(step.with?.["save-if"]).toBe(false);
    for (const key of keysOf(cacheSteps)) expect([...keysOf(steps), ...keysOf(windowsSteps)]).toContain(key);
    for (const step of cacheSteps.filter((each) => each.uses?.startsWith("actions/checkout@"))) expect(step.with?.["ref"]).toBe("dev");
  });

  test("it holds no secret, writes nothing but the cache, and pins each action", () => {
    expect(cacheRaw).not.toMatch(/secrets\.|:\s*write\b/);
    for (const step of cacheSteps) {
      if (step.uses !== undefined) expect(step.uses).toMatch(/@[0-9a-f]{40}\b/);
      expect(step.run ?? "").not.toContain("${{");
    }
  });
});

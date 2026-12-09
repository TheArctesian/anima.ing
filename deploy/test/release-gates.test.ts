// BLD-042, R-190.
import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { ownCondition } from "./release-waits.ts";

const ROOT = join(import.meta.dir, "..", "..");
const GATED_RUN = join(ROOT, "deploy", "bin", "gated-run");
const REPOSITORY = "owner/anima";

interface Job {
  needs?: string | string[];
  if?: string;
  uses?: string;
  with?: Record<string, string>;
  permissions?: Record<string, string>;
  steps?: { id?: string; if?: string; run?: string; uses?: string; env?: Record<string, string>; with?: Record<string, unknown> }[];
}
const read = (...path: string[]): string => readFileSync(join(ROOT, ...path), "utf8");
const jobs = (Bun.YAML.parse(read(".github", "workflows", "release.yml")) as { jobs: Record<string, Job> }).jobs;
const job = (name: string): Job => {
  const found = jobs[name];
  if (found === undefined) throw new Error(`the workflow has no job ${name}`);
  return found;
};
const needs = (name: string): string[] => [job(name).needs ?? []].flat();
const text = (name: string): string => (job(name).steps ?? []).map((step) => step.run ?? "").join("\n");
const WHEN = "needs.commit.outputs.release == 'true' || (needs.commit.outputs.release_ios == 'true' && vars.ANIMA_PUBLIC_TESTFLIGHT == 'on')";

describe("the gates jobs of the release", () => {
  test("the 21 gates are the workflow `gates` of this commit of the repository, called for the release commit", () => {
    const linux = job("gates-linux");
    expect(linux.uses).toBe("./.github/workflows/gates.yml");
    expect(linux.with).toEqual({ ref: "${{ needs.commit.outputs.sha }}" });
    // The called workflow reads the list of the runs (its first job), so the caller must grant it.
    expect(linux.permissions).toEqual({ contents: "read", actions: "read" });
    expect(linux.steps).toBeUndefined();
    const called = Bun.YAML.parse(read(".github", "workflows", "gates.yml")) as { on: { workflow_call: { inputs: Record<string, unknown> } }; jobs: Record<string, unknown> };
    expect(Object.keys(called.on.workflow_call.inputs)).toContain("ref");
    expect(Object.keys(called.jobs)).toContain("passed");
  });

  test("they are skipped only when the first job found a run for the same content", () => {
    expect(job("gates-linux").if).toBe(`(${WHEN}) && needs.commit.outputs.gated != 'true'`);
    expect(job("gates-macos").if).toBe(`(${WHEN}) && needs.commit.outputs.gated != 'true'`);
    expect(text("gates-macos")).toContain("sh deploy/bin/macos-tests");
  });

  test("only `gates` runs whatever came before it; each job after it names the result of each job that it waits for", () => {
    const after = (name: string): boolean => needs(name).some((one) => one === "gates" || after(one));
    const waiting = Object.keys(jobs).filter(after);
    expect(waiting.sort()).toEqual(["cli-publish", "crate", "daemon-publish", "hosted-hub", "hosted-hub-rollout", "hub-image", "ios-record", "ios-upload", "publish", "sign", "tap", "trial"]);
    for (const name of waiting) expect(() => ownCondition(job(name).if, needs(name))).not.toThrow();
    for (const [name, found] of Object.entries(jobs)) {
      if (name !== "gates") expect(found.if ?? "").not.toContain("always()");
    }
    expect(ownCondition(job("sign").if, needs("sign"))).toBe("");
    expect(needs("sign")).toContain("gates");
  });

  test("the first job asks GitHub, and any fault means that the gates run", () => {
    const step = job("commit").steps?.find((one) => one.id === "gated");
    expect(step?.env?.["GH_TOKEN"]).toBe("${{ github.token }}");
    expect(job("commit").permissions).toEqual({ contents: "read", actions: "read" });
    const run = step?.run ?? "";
    expect(run).toContain('sh deploy/bin/staging-proof "$REPOSITORY" "$SHA"');
    expect(run).toContain('if [ "$TRIAL_GATES" != run ]; then');
  });
});

test("hub publication and deployment receive the stable version after the app release", () => {
  const image = job("hub-image");
  expect(image.uses).toBe("./.github/workflows/hub-image.yml");
  expect(needs("hub-image")).toContain("publish");
  expect(image.with?.["release_version"]).toBe("${{ needs.commit.outputs.version }}");

  expect(needs("hosted-hub")).toContain("hub-image");
  expect(needs("hosted-hub-rollout")).toContain("hosted-hub");
  for (const name of ["hosted-hub", "hosted-hub-rollout"]) {
    const condition = ownCondition(job(name).if, needs(name));
    expect(condition).toContain("github.event_name == 'push'");
    expect(condition).toContain("github.ref == 'refs/heads/main'");
    expect(job(name).steps?.find((step) => step.env?.["GH_TOKEN"])?.env).toMatchObject({
      SHA: "${{ needs.commit.outputs.sha }}",
      VERSION: "${{ needs.commit.outputs.version }}",
    });
  }
});

describe.skipIf(process.platform === "win32")("full staging evidence", () => {
  function proof(args: string[], input: unknown) {
    return Bun.spawnSync(["sh", GATED_RUN, ...args], { stdin: Buffer.from(JSON.stringify(input)) });
  }

  test("only a successful staging run from this repository and main can qualify a release", () => {
    const candidate = {
      id: 7, run_attempt: 2, path: ".github/workflows/staging.yml", head_branch: "main",
      event: "schedule", status: "completed", conclusion: "success",
      repository: { full_name: REPOSITORY }, head_repository: { full_name: REPOSITORY },
    };
    const runs = (workflow_runs: unknown[]) => proof(["--runs", REPOSITORY], { workflow_runs }).stdout.toString().trim();
    expect(runs([candidate])).toBe("7\t2");
    expect(runs([
      { ...candidate, head_branch: "dev" },
      { ...candidate, path: ".github/workflows/gates.yml" },
      { ...candidate, event: "pull_request" },
      { ...candidate, head_repository: { full_name: "fork/anima" } },
      { ...candidate, conclusion: "failure" },
    ])).toBe("");
  });

  test("a matching tree needs every full qualification job to pass", () => {
    const tree = "a".repeat(40);
    const policy = "b".repeat(40);
    const names = ["gates / base", "gates / rust-lint", "gates / rust-test", "gates / go", "gates / bun", "gates / macos", "gates / passed", `Qualified ${tree} ${policy}`];
    const jobs = names.map((name) => ({ name, status: "completed", conclusion: "success" }));
    const passed = (jobsOf: unknown, wanted = tree, rules = policy) => proof(["--passed", wanted, rules], { jobs: jobsOf }).exitCode;
    expect(passed(jobs)).toBe(0);
    expect(passed(jobs, "c".repeat(40))).not.toBe(0);
    expect(passed(jobs, tree, "c".repeat(40))).not.toBe(0);
    expect(passed(jobs.filter(({ name }) => name !== "gates / macos"))).not.toBe(0);
    expect(passed(jobs.map((job) => job.name === "gates / macos" ? { ...job, conclusion: "skipped" } : job))).not.toBe(0);
    expect(passed([...jobs, jobs[0]])).not.toBe(0);
    // B8x: the Rust tests in parts after the job rust-build; each part that ran must pass.
    const unsharded = jobs.filter(({ name }) => name !== "gates / rust-test");
    const parts = ["gates / rust-build", "gates / rust-test (1)", "gates / rust-test (2)"].map((name) => ({ name, status: "completed", conclusion: "success" }));
    expect(passed([...unsharded, ...parts])).toBe(0);
    expect(passed(unsharded)).not.toBe(0);
    expect(passed([...unsharded, ...parts.slice(0, 1)])).not.toBe(0);
    expect(passed([...unsharded, ...parts.map((job) => job.name === "gates / rust-test (2)" ? { ...job, conclusion: "failure" } : job)])).not.toBe(0);
    expect(passed([...unsharded, ...parts.map((job) => job.name === "gates / rust-build" ? { ...job, conclusion: "cancelled" } : job)])).not.toBe(0);
    expect(passed([...unsharded, ...parts, parts[1]])).not.toBe(0);
  });
});

test.skipIf(process.platform === "win32")("a rehearsal keeps main as the first parent and refuses an untested merge tree", () => {
  const folder = mkdtempSync(join(tmpdir(), "promotion-"));
  const git = (...args: string[]): string => {
    const result = Bun.spawnSync(["git", "-c", "user.name=t", "-c", "user.email=t@t.invalid", ...args], { cwd: folder });
    if (result.exitCode !== 0) throw new Error(result.stderr.toString());
    return result.stdout.toString().trim();
  };
  const rehearse = () => Bun.spawnSync(["sh", join(ROOT, "deploy", "bin", "rehearse-promotion"), "main", "staging"], { cwd: folder });
  try {
    git("init", "-q", "-b", "main");
    git("commit", "--allow-empty", "-m", "stable");
    const main = git("rev-parse", "main");
    git("switch", "-c", "staging");
    writeFileSync(join(folder, "candidate"), "qualified content");
    git("add", "candidate");
    git("commit", "-m", "qualified candidate");
    const source = git("rev-parse", "staging");
    const tree = git("rev-parse", "staging^{tree}");
    const preview = rehearse();
    expect(preview.exitCode).toBe(0);
    expect(preview.stdout.toString().trim()).toBe(`main=${main}\nsource=${source}\ntree=${tree}\nversion=0.0.2`);
    expect(git("rev-parse", "main")).toBe(main);
    git("init", "--bare", "remote");
    git("remote", "add", "origin", "remote");
    git("push", "origin", "main", "staging");
    const promote = (env = process.env) => Bun.spawnSync(["sh", join(ROOT, "deploy", "bin", "promote-staging"), main, source, tree, "0.0.2"], { cwd: folder, env });
    const bin = join(folder, "bin");
    mkdirSync(bin);
    writeFileSync(join(bin, "git"), `#!/bin/sh
case "\${2:-}" in
  core.hooksPath=*) "$REAL_GIT" --git-dir=remote update-ref refs/heads/main "$MOVED_MAIN" ;;
esac
exec "$REAL_GIT" "$@"
`, { mode: 0o755 });
    const moved = promote({ ...process.env, PATH: `${bin}:${process.env.PATH ?? ""}`, REAL_GIT: Bun.which("git") ?? "", MOVED_MAIN: source });
    expect(moved.exitCode).not.toBe(0);
    expect(git("--git-dir=remote", "rev-parse", "main")).toBe(source);
    git("--git-dir=remote", "update-ref", "refs/heads/main", main);
    expect(promote().exitCode).toBe(0);
    expect(git("--git-dir=remote", "show", "-s", "--format=%P", "main")).toBe(`${main} ${source}`);
    expect(git("--git-dir=remote", "rev-parse", "main^{tree}")).toBe(tree);
    expect(promote().exitCode).not.toBe(0);
    git("switch", "main");
    writeFileSync(join(folder, "main-only"), "stable-only content");
    git("add", "main-only");
    git("commit", "-m", "main changed independently");
    expect(rehearse().exitCode).not.toBe(0);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

function packagesWithMacCode(): string[] {
  const holds = (folder: string): boolean =>
    readdirSync(folder, { withFileTypes: true }).some((entry) => {
      if (entry.name === "target" || entry.name === "node_modules" || entry.name === "gen") return false;
      const path = join(folder, entry.name);
      if (entry.isDirectory()) return holds(path);
      return entry.name.endsWith(".rs") && /target_os = "macos"|target_vendor = "apple"/.test(readFileSync(path, "utf8"));
    });
  const crates = readdirSync(join(ROOT, "crates"), { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => join(ROOT, "crates", entry.name));
  return [...crates, join(ROOT, "apps", "desktop", "src-tauri")]
    .filter((folder) => holds(folder))
    .map((folder) => /^name = "([^"]+)"/m.exec(readFileSync(join(folder, "Cargo.toml"), "utf8"))?.[1] ?? folder)
    .sort();
}

describe("macos-tests: what only a Mac runs", () => {
  const script = read("deploy", "bin", "macos-tests");

  test("it tests each package that holds Rust code for macOS only", () => {
    const listed = /^PACKAGES="([^"]+)"$/m.exec(script)?.[1]?.split(" ") ?? [];
    expect(listed).toEqual(packagesWithMacCode());
  });

  test("it runs the bun tests that skip off macOS, the access lists of the link, and the pinning test", () => {
    const skipping = readdirSync(join(ROOT, "deploy", "test")).filter((name) => name.endsWith(".test.ts") && /skipIf\(process\.platform !== "darwin"\)/.test(read("deploy", "test", name)));
    expect(skipping.length).toBeGreaterThan(0);
    for (const name of skipping) expect(script).toContain(`deploy/test/${name}`);
    expect(script).toContain("go -C link test -race ./statedir/...");
    expect(script).toContain("cargo test -p anima-app --test pinning");
    expect(script).toContain("unset DATABASE_URL");
  });
});

test("the release requires its Mac and Linux proof and requires Windows proof when enabled", () => {
  const gates = job("gates");
  const windows = job("gates-windows");
  expect(windows.uses).toBe("./.github/workflows/windows-trial.yml");
  expect(windows.if).toBe("needs.commit.outputs.release_windows == 'true'");
  expect(windows.with).toEqual({ ref: "${{ needs.commit.outputs.sha }}" });
  expect(needs("gates").sort()).toEqual(["commit", "gates-linux", "gates-macos", "gates-windows"]);
  expect(gates.if).toBe(`always() && (${WHEN})`);
  const run = text("gates");
  expect(run).toMatch(/case "\$LINUX:\$GATED" in\n\s*success:\*\) ;;\n\s*skipped:true\) ;;\n\s*\*\) echo "::error::The gates did not pass\."; exit 1 ;;/);
  expect(gates.steps?.[0]?.env).toEqual({
    GATED: "${{ needs.commit.outputs.gated }}",
    LINUX: "${{ needs.gates-linux.result }}",
    MACOS: "${{ needs.gates-macos.result }}",
    RELEASE_WINDOWS: "${{ needs.commit.outputs.release_windows }}",
    WINDOWS_GATES: "${{ needs.gates-windows.result }}",
  });
  const gate = (releaseWindows: string, windowsGates: string, reuse = false, macos = "success"): number =>
    Bun.spawnSync(["sh", "-c", run], {
      env: { ...process.env, GATED: String(reuse), LINUX: "success", MACOS: macos, RELEASE_WINDOWS: releaseWindows, WINDOWS_GATES: windowsGates },
    }).exitCode;
  expect(gate("false", "skipped")).toBe(0);
  expect(gate("true", "success")).toBe(0);
  expect(gate("true", "skipped")).not.toBe(0);
  expect(gate("true", "failure")).not.toBe(0);
  expect(gate("false", "skipped", false, "skipped")).not.toBe(0);
  expect(gate("false", "skipped", true, "skipped")).toBe(0);
});

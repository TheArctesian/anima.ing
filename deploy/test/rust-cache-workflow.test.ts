import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..", "..");

interface Step {
  uses?: string;
  run?: string;
  env?: Record<string, string>;
  with?: Record<string, string | boolean | number>;
}

interface Workflow {
  on: Record<string, unknown>;
  jobs: Record<string, { env?: Record<string, string>; steps?: Step[] }>;
  env?: Record<string, string>;
}

const workflow = Bun.YAML.parse(readFileSync(join(ROOT, ".github", "workflows", "gates.yml"), "utf8")) as Workflow;

function cacheEnvironments(source: Workflow): [unknown, Record<string, string>][] {
  return Object.values(source.jobs).flatMap((job) => (job.steps ?? [])
    .filter((step) => step.uses?.startsWith("Swatinem/rust-cache@"))
    .map((step): [unknown, Record<string, string>] => {
      const env = { ...source.env, ...job.env, ...step.env };
      return [step.with?.["shared-key"], Object.fromEntries(
        Object.entries(env).filter(([name]) => /^(CARGO_|RUST)/.test(name)),
      )];
    }));
}

describe("the workflow rust-cache (rust-cache.yml)", () => {
  const cacheRaw = readFileSync(join(ROOT, ".github", "workflows", "rust-cache.yml"), "utf8");
  const cache = Bun.YAML.parse(cacheRaw) as Workflow;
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
    const windows = Bun.YAML.parse(readFileSync(join(ROOT, ".github", "workflows", "windows-trial.yml"), "utf8")) as Workflow;
    const windowsSteps = Object.values(windows.jobs).flatMap((job) => job.steps ?? []);
    for (const step of windowsSteps.filter((each) => each.uses?.startsWith("Swatinem/rust-cache@"))) expect(step.with?.["save-if"]).toBe(false);
    const readers = [workflow, windows].flatMap(cacheEnvironments);
    for (const [key, env] of cacheEnvironments(cache)) expect(readers).toContainEqual([key, env]);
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

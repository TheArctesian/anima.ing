import { expect, test } from "bun:test";
import { failedGate, runnerDisconnected, type GateJob } from "../../src/merge/train-gates.ts";

const lint: GateJob = { name: "rust-lint", databaseId: 42, status: "completed", conclusion: "failure", steps: [] };
const macos: GateJob = { name: "macos", databaseId: 43, status: "in_progress", conclusion: null, steps: [] };
const aggregate: GateJob = { ...lint, name: "passed", databaseId: 44, steps: [{ conclusion: "failure" }] };

test("an interrupted gate can wait for macOS and retry even after the aggregate failed because of it", () => {
  expect(failedGate([macos, lint])).toEqual({ failedJob: "rust-lint", interruptedJob: 42 });
  expect(failedGate([{ ...macos, status: "completed", conclusion: "success" }, lint, aggregate])).toEqual({
    failedJob: "rust-lint",
    interruptedJob: 42,
  });
});

test("a runner lost inside a step still leaves the retry to the annotations of the job", () => {
  expect(failedGate([{ ...lint, steps: [{ conclusion: "failure" }] }, macos])).toEqual({ failedJob: "rust-lint", interruptedJob: 42 });
});

test("a macOS job that GitHub cancelled without a runner is the one candidate for a retry", () => {
  const unstarted: GateJob = { ...macos, status: "completed", conclusion: "cancelled" };
  expect(failedGate([unstarted, { ...lint, conclusion: "success" }, aggregate])).toEqual({ failedJob: "macos", interruptedJob: 43 });
});

test("a failed base, a lone aggregate failure, or another unsuccessful gate disallows a targeted retry", () => {
  expect(failedGate([{ ...lint, name: "base" }])).toEqual({ failedJob: "base" });
  expect(failedGate([{ ...lint, conclusion: "success" }, aggregate])).toEqual({ failedJob: "passed" });
  for (const conclusion of ["failure", "cancelled", "timed_out"]) {
    expect(failedGate([lint, { ...macos, status: "completed", conclusion }, aggregate])).toEqual({ failedJob: "rust-lint" });
  }
});

test("only a GitHub runner fault qualifies, including across annotation pages", () => {
  const lost = {
    annotation_level: "failure",
    path: ".github",
    title: "",
    message: "The hosted runner lost communication with the server. Anything in your workflow that terminates the runner process, starves it for CPU/Memory, or blocks its network access can cause this error.",
  };
  expect(runnerDisconnected([[{ ...lost, annotation_level: "warning", message: "deprecated input" }], [lost]])).toBe(true);
  for (const failure of [
    { ...lost, path: "quality/bin/gates.ts" },
    { ...lost, message: "Process completed with exit code 143." },
    { ...lost, message: "The runner has received a shutdown signal." },
  ]) {
    expect(runnerDisconnected([[failure]])).toBe(false);
  }
  expect(runnerDisconnected([[]])).toBe(false);
  const unacquired = { ...lost, message: "The job was not acquired by Runner of type hosted even after multiple attempts" };
  const capacity = { ...lost, annotation_level: "notice", message: "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times." };
  expect(runnerDisconnected([[unacquired, capacity]])).toBe(true);
  const hung = { ...lost, message: "The job running on runner GitHub Actions 1000001234 has exceeded the maximum execution time of 30 minutes." };
  expect(runnerDisconnected([[hung]])).toBe(true);
  const limit = { ...lost, message: "The job has exceeded the maximum execution time of 30m0s" };
  const cancelled = { ...lost, message: "The operation was canceled." };
  expect(runnerDisconnected([[limit, cancelled]])).toBe(true);
  expect(runnerDisconnected([[cancelled]])).toBe(false);
  expect(runnerDisconnected([[{ ...hung, message: `${hung.message} Compilation failed.` }]])).toBe(false);
  expect(runnerDisconnected([[lost], [{ ...lost, message: "Compilation failed." }]])).toBe(false);
});

test("each part of the matrix job rust-test is a required job of its own (B8x)", () => {
  const shard: GateJob = { name: "rust-test (3)", databaseId: 45, status: "completed", conclusion: "failure", steps: [] };
  const done = { ...macos, status: "completed", conclusion: "success" };
  expect(failedGate([done, { ...shard, name: "rust-test (1)", databaseId: 46, conclusion: "success" }, shard])).toEqual({ failedJob: "rust-test (3)", interruptedJob: 45 });
  expect(failedGate([done, { ...shard, name: "rust-build" }])).toEqual({ failedJob: "rust-build", interruptedJob: 45 });
  expect(failedGate([done, { ...shard, name: "deploy (3)" }])).toBeUndefined();
});

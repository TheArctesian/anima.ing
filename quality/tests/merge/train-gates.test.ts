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

test("a failed step, a failed base, or another unsuccessful gate disallows a targeted retry", () => {
  expect(failedGate([{ ...lint, steps: [{ conclusion: "failure" }] }, macos])).toEqual({ failedJob: "rust-lint" });
  expect(failedGate([{ ...lint, name: "base" }])).toEqual({ failedJob: "base" });
  for (const conclusion of ["failure", "cancelled", "timed_out"]) {
    expect(failedGate([lint, { ...macos, status: "completed", conclusion }, aggregate])).toEqual({ failedJob: "rust-lint" });
  }
});

test("only the GitHub disconnect annotation qualifies, including across annotation pages", () => {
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
  expect(runnerDisconnected([[lost], [{ ...lost, message: "Compilation failed." }]])).toBe(false);
});

test("each part of the matrix job rust-test is a required job of its own (B8x)", () => {
  const shard: GateJob = { name: "rust-test (3)", databaseId: 45, status: "completed", conclusion: "failure", steps: [] };
  const done = { ...macos, status: "completed", conclusion: "success" };
  expect(failedGate([done, { ...shard, name: "rust-test (1)", databaseId: 46, conclusion: "success" }, shard])).toEqual({ failedJob: "rust-test (3)", interruptedJob: 45 });
  expect(failedGate([done, { ...shard, name: "rust-build" }])).toEqual({ failedJob: "rust-build", interruptedJob: 45 });
  expect(failedGate([done, { ...shard, name: "deploy (3)" }])).toBeUndefined();
});

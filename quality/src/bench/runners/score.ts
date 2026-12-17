// C3-RUNNERS, FIT-005, FIT-024. Offline evidence only. No engine is enabled by this command.
import { readFileSync, statSync } from "node:fs";
import { summarise } from "../samples.ts";

export interface Report {
  version: 1;
  engine: string;
  release: string;
  artifact: string;
  profile: string;
  device: string;
  context: number;
  drafts: number;
  draftsVerified: boolean;
  hostMiB: number;
  gpuMiB: number;
  peakHostMiB: number;
  peakGpuMiB: number;
  /** Start through completion of the first generation. */
  coldMs: number;
  checks: { correct: boolean; tools: boolean; cancel: boolean; parallel: boolean };
  /** Warm requests only. The prompt field is a synthetic scenario label. */
  samples: { prompt: string; tokens: number; firstMs: number; totalMs: number; tokensPerSecond: number }[];
}

class InvalidReport extends Error {}

function fields(value: unknown, keys: string): asserts value is Record<string, unknown> {
  const names = keys.split(" ");
  if (!value || typeof value !== "object" || Array.isArray(value)
    || Object.keys(value).length !== names.length || !names.every((name) => Object.hasOwn(value, name))) {
    throw new InvalidReport("Missing or unexpected report field");
  }
}

function label(value: unknown) {
  if (typeof value !== "string" || !/^[a-z0-9][a-z0-9 ._():+@/-]{0,191}$/i.test(value) || value.trim() !== value) {
    throw new InvalidReport("Invalid runner or device identifier");
  }
  return value;
}

function engineName(value: unknown, drafts: number) {
  if (value === "llama.cpp" || value === "exl3") {
    if (drafts !== 0) throw new InvalidReport("Drafts unavailable for this runner");
  } else if (value === "rustingstrata" || value === "ninfer") {
    if (drafts !== 0 && drafts !== 2) throw new InvalidReport("Expected zero or two drafts");
  } else throw new InvalidReport("Unknown pilot runner");
  return value;
}

function digest(value: unknown) {
  if (typeof value !== "string" || !/^(?:sha256:)?[a-f0-9]{64}$/i.test(value)) {
    throw new InvalidReport("Expected an artifact SHA-256");
  }
  return value.slice(-64).toLowerCase();
}

function flag(value: unknown) {
  if (typeof value !== "boolean") throw new InvalidReport("Expected a boolean check");
  return value;
}

function count(value: unknown, min = 1) {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < min) throw new InvalidReport("Invalid count");
  return value;
}

function measured(value: unknown, allowZero = false) {
  if (typeof value !== "number" || !Number.isFinite(value) || value < 0 || (!allowZero && value === 0)
    || value > Number.MAX_SAFE_INTEGER) throw new InvalidReport("Invalid measurement");
  return value;
}

function sample(value: unknown, context: number) {
  fields(value, "prompt tokens firstMs totalMs tokensPerSecond");
  const { prompt } = value;
  if (typeof prompt !== "string" || !/^(short|long)-[1-9][0-9]{0,8}$/.test(prompt)) {
    throw new InvalidReport("Expected a synthetic prompt label");
  }
  const tokens = count(value.tokens, 2);
  const firstMs = measured(value.firstMs);
  const totalMs = measured(value.totalMs);
  if (tokens >= context || firstMs >= totalMs) throw new InvalidReport("Impossible token count or timing");
  return { prompt, tokens, firstMs, totalMs, tokensPerSecond: measured(value.tokensPerSecond) };
}

function parse(value: unknown): Report {
  fields(value, "version engine release artifact profile device context drafts draftsVerified hostMiB gpuMiB peakHostMiB peakGpuMiB coldMs checks samples");
  const { checks, samples } = value;
  fields(checks, "correct tools cancel parallel");
  if (value.version !== 1 || !Array.isArray(samples) || !samples.length || samples.length > 10000) {
    throw new InvalidReport("Unsupported version or invalid warm sample count");
  }
  const context = count(value.context);
  const drafts = count(value.drafts, 0);
  return {
    version: 1, engine: engineName(value.engine, drafts), release: label(value.release), artifact: digest(value.artifact),
    profile: label(value.profile), device: label(value.device), context,
    drafts, draftsVerified: flag(value.draftsVerified),
    hostMiB: count(value.hostMiB), gpuMiB: count(value.gpuMiB, 0),
    peakHostMiB: measured(value.peakHostMiB), peakGpuMiB: measured(value.peakGpuMiB, true),
    coldMs: measured(value.coldMs),
    checks: { correct: flag(checks.correct), tools: flag(checks.tools), cancel: flag(checks.cancel), parallel: flag(checks.parallel) },
    samples: Array.from(samples, (row: unknown) => sample(row, context)),
  };
}

const matched = ["artifact", "profile", "device", "context", "hostMiB", "gpuMiB"] as const;

function collect(inputs: readonly unknown[]) {
  const groups = new Map<string, Report[]>();
  const seen = new Set<string>();
  let duplicates = 0;
  for (const input of inputs) {
    const report = parse(input);
    // Canonical field order and request order prevent a copied report from inflating evidence.
    const signature = JSON.stringify({ ...report, samples: report.samples.map((row) => JSON.stringify(row)).sort() });
    if (seen.has(signature)) {
      duplicates++;
      continue;
    }
    seen.add(signature);
    const key = JSON.stringify([report.engine, report.release, report.drafts, ...matched.map((k) => report[k])]);
    const group = groups.get(key) ?? [];
    group.push(report);
    groups.set(key, group);
  }
  return { groups: [...groups.values()], duplicates };
}

function workload(runs: Report[], tokens: boolean) {
  return JSON.stringify(runs.map((run) => run.samples.map((s) => tokens ? [s.prompt, s.tokens] : [s.prompt]).sort()).sort());
}

function mismatches(base: Report[], runs: Report[]): string[] {
  const reasons: string[] = matched.filter((k) => base[0][k] !== runs[0][k]);
  if (workload(base, false) !== workload(runs, false)) reasons.push("prompt_or_run_count");
  else if (workload(base, true) !== workload(runs, true)) reasons.push("output_tokens");
  return reasons;
}

function refusals(runs: Report[]) {
  const reasons: string[] = [];
  for (const key of ["correct", "tools", "parallel", "cancel"] as const) {
    if (!runs.every((run) => run.checks[key])) reasons.push(key);
  }
  if (!runs.every((run) => run.draftsVerified)) reasons.push("drafts_unverified");
  if (runs.some((run) => run.peakHostMiB > run.hostMiB)) reasons.push("host_limit");
  if (runs.some((run) => run.peakGpuMiB > run.gpuMiB)) reasons.push("gpu_limit");
  if (runs.some((run) => run.peakGpuMiB === 0)) reasons.push("missing_gpu_peak");
  return reasons;
}

function summary(runs: Report[], requests: number) {
  const { engine, release, artifact, profile, device, context, drafts, hostMiB, gpuMiB } = runs[0];
  const coldMs = runs.map((r) => r.coldMs);
  const warm = runs.flatMap((r) => r.samples);
  const prompts = new Set(warm.map((s) => s.prompt)).size;
  const totalMs = summarise(warm.map((s) => s.totalMs));
  const cold = summarise(coldMs);
  const issues = refusals(runs);
  if (warm.length < 3 || prompts < 2) issues.push("insufficient_screen");
  const screen = issues.length === 0;
  if (warm.length < 20) issues.push("insufficient_warm");
  if (runs.length < 3) issues.push("insufficient_cold");
  return {
    engine, release, drafts, artifact, profile, device, context, hostMiB, gpuMiB, issues, screen,
    peakHostMiB: Math.max(...runs.map((r) => r.peakHostMiB)), peakGpuMiB: Math.max(...runs.map((r) => r.peakGpuMiB)),
    coldMs, cold, prompts,
    warm: { totalMs, firstMs: summarise(warm.map((s) => s.firstMs)), tokensPerSecond: summarise(warm.map((s) => s.tokensPerSecond)) },
    sessionMs: cold.median + (requests - 1) * totalMs.median,
    runsMs: runs.map((r) => r.coldMs + (requests - 1) * summarise(r.samples.map((s) => s.totalMs)).median),
  };
}

type Summary = ReturnType<typeof summary>;

function compare(base: Summary, other: Summary) {
  const withinGuard = other.warm.firstMs.p95 * 10 <= base.warm.firstMs.p95 * 11;
  const clearsThreshold = other.sessionMs * 10 < base.sessionMs * 9;
  // There are no pairing IDs in v1. A reversal relative to the other arm's
  // median warrants more measurements, even if the aggregate looks faster.
  const consistent = other.runsMs.every((ms) => ms < base.sessionMs) && base.runsMs.every((ms) => ms > other.sessionMs);
  return { reductionPct: 100 * (1 - other.sessionMs / base.sessionMs), withinGuard, clearsThreshold, consistent };
}

export function score(sessionRequests: number, inputs: readonly unknown[]) {
  if (count(sessionRequests) > 1000000 || !inputs.length || inputs.length > 128) throw new InvalidReport("Bad session or report count");
  const { groups, duplicates } = collect(inputs);
  const base = summary(groups[0], sessionRequests);
  const reference = base.engine === "llama.cpp";
  const entries = groups.map((runs, index) => {
    const runner = index === 0 ? base : summary(runs, sessionRequests);
    const mismatch = mismatches(groups[0], runs);
    const paired = reference && base.screen && runner.screen && !mismatch.length;
    const comparison = paired && index > 0 ? compare(base, runner) : null;
    const eligible = paired && !base.issues.length && !runner.issues.length && (comparison?.withinGuard ?? true);
    return { index, ...runner, mismatch, eligible, comparison };
  });
  const ranking = entries.filter((e) => e.eligible)
    .sort((a, b) => a.sessionMs - b.sessionMs).map((e) => e.index);
  const wins = ranking.filter((i) => entries[i].comparison?.clearsThreshold && entries[i].comparison?.consistent);
  const tied = wins.length > 1 && entries[wins[0]].sessionMs === entries[wins[1]].sessionMs;
  const pilotWinner = !tied && wins.length ? wins[0] : null;
  return {
    version: 1, sessionRequests, duplicates, entries, ranking, pilotWinner,
    baseline: reference ? 0 : null, tied,
    scope: "pilot", productionRouting: false, qualityParity: "unverified", independentColdStarts: "unverified",
  };
}

const usage = "bun quality/src/bench/runners/score.ts <sessionRequests> <llama-baseline.json> [challenger.json ...]";

function load(path: string) {
  const file = statSync(path);
  if (!file.isFile() || file.size > 2 ** 21) throw new InvalidReport("Expected a report file of at most 2 MiB");
  const parsed: unknown = JSON.parse(readFileSync(path, "utf8"));
  return parsed;
}

if (import.meta.main) {
  const [requests, ...paths] = Bun.argv.slice(2);
  if (requests === "--help") console.log(`${usage}

Provide one file per cold start, with the non-drafting llama.cpp baseline first.
A single runner produces a summary. Session cost counts the first generation in
coldMs and adds median warm latency for each remaining request. Compare only
matching artifact, profile, device, budgets, context, prompt labels and token counts.

Screening requires three warm requests across distinct prompts. Ranking needs 20
warm requests and three distinct cold reports per runner. Verify independence
separately. A pilot winner saves over 10% consistently without a warm p95 time to
first token regression above 10%. Ranking and winner refer to entry indices.
The results establish neither quality parity nor approval for automatic routing.`);
  else if (!/^[1-9][0-9]*$/.test(requests ?? "") || !paths.length || paths.length > 128) {
    console.error(usage);
    process.exitCode = 2;
  } else {
    try {
      console.log(JSON.stringify(score(Number(requests), paths.map(load)), null, 2));
    } catch (error) {
      // Never include file paths, raw JSON or model output in CLI diagnostics.
      console.error(error instanceof InvalidReport ? error.message : "Cannot read a runner report");
      process.exitCode = 1;
    }
  }
}

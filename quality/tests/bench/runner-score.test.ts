import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { score, type Report } from "../../src/bench/runners/score.ts";

function report(engine: string, warm: number, first = 10): Report {
  return {
    version: 1, engine, release: "v1.0", profile: "a".repeat(64), artifact: "b".repeat(64),
    device: "GPU-1", context: 4096, hostMiB: 8192, gpuMiB: 4096,
    peakHostMiB: 8000, peakGpuMiB: 4000, drafts: 0, draftsVerified: true, coldMs: 1000,
    checks: { correct: true, tools: true, cancel: true, parallel: true },
    samples: Array.from({ length: 7 }, (_, i) => ({
      prompt: `${i % 2 ? "long" : "short"}-${i + 1}`, tokens: 32, firstMs: first, totalMs: warm,
      tokensPerSecond: 31000 / (warm - first),
    })),
  };
}

function runs(engine = "llama.cpp", warm = 100, first = 10, cold = 1000) {
  return [cold + 1, cold - 1, cold].map((coldMs) => ({ ...report(engine, warm, first), coldMs }));
}

describe("C3-RUNNERS session comparisons (FIT-005, FIT-024)", () => {
  test("ranks multiple engines by complete service time, with cold generation counted once", () => {
    const reports = [...runs(), ...runs("rustingstrata", 40, 10, 1600), ...runs("ninfer", 80, 10, 690)];
    const single = score(1, reports);
    expect(single.pilotWinner).toBe(2);
    expect(single.entries.map((r) => r.sessionMs)).toEqual([1000, 1600, 690]);
    const chat = score(100, reports);
    expect(chat.entries[1].sessionMs).toBe(1600 + 99 * 40);
    expect(chat.entries[1].coldMs).toEqual([1601, 1599, 1600]);
    expect(chat.ranking).toEqual([1, 2, 0]);
    expect(chat.pilotWinner).toBe(1);
    expect(chat.productionRouting).toBe(false);
    expect(chat.qualityParity).toBe("unverified");
    expect(chat.independentColdStarts).toBe("unverified");
  });

  test("a single runner reports the observed range without inventing a baseline", () => {
    const one = report("rustingstrata", 50);
    one.samples[0].tokensPerSecond = 123;
    one.samples[1].tokensPerSecond = 900;
    const result = score(4, [one]);
    expect(result.entries[0].warm.tokensPerSecond).toMatchObject({ n: 7, min: 123, median: 775, max: 900 });
    expect(result.baseline).toBeNull();
    expect(result.pilotWinner).toBeNull();
    expect(result.ranking).toEqual([]);
    expect(result.entries[0].issues).toContain("insufficient_cold");
  });

  test("requires strictly over 10% faster, allows exactly 10% slower first token, and uses warm p95", () => {
    const result = score(1, [...runs(), ...runs("rustingstrata", 90, 11, 900),
      ...runs("ninfer", 50, 11, 899), ...runs("exl3", 50, 11.01, 400)]);
    expect(result.entries[1].comparison?.clearsThreshold).toBe(false);
    expect(result.entries[2].comparison?.withinGuard).toBe(true);
    expect(result.entries[3].comparison?.withinGuard).toBe(false);
    expect(result.ranking).toEqual([2, 1, 0]);
    expect(result.pilotWinner).toBe(2);
    const tail = runs("rustingstrata", 50, 10, 500);
    tail[0].samples[0].firstMs = 20;
    tail[0].samples[1].firstMs = 21;
    const checked = score(1, [...runs(), ...tail]);
    expect(checked.entries[1].warm.firstMs).toMatchObject({ median: 10, p95: 20 });
    expect(checked.pilotWinner).toBeNull();
  });

  test("preserves an inconclusive result for reversals or tied leaders", () => {
    const inconsistent = runs("rustingstrata", 50, 10, 600);
    inconsistent[2].coldMs = 1200;
    const result = score(1, [...runs(), ...inconsistent]);
    expect(result.entries[1].comparison).toMatchObject({ clearsThreshold: true, consistent: false });
    expect(result.pilotWinner).toBeNull();
    const tie = score(10, [...runs(), ...runs("rustingstrata", 50), ...runs("ninfer", 50)]);
    expect(tie.tied).toBe(true);
    expect(tie.pilotWinner).toBeNull();
  });
});

describe("C3-RUNNERS measurement requirements", () => {
  test("screening data and repeated or reordered files cannot establish a win", () => {
    const [first, second] = [report("llama.cpp", 100), report("rustingstrata", 45)];
    const clone = structuredClone(second);
    clone.samples.reverse();
    clone.artifact = "sha256:" + second.artifact.toUpperCase();
    const result = score(10, [first, second, clone, first, second]);
    expect(result.duplicates).toBe(3);
    expect(result.entries[1].comparison?.clearsThreshold).toBe(true);
    expect(result.entries[1].issues).toEqual(["insufficient_warm", "insufficient_cold"]);
    expect(result.pilotWinner).toBeNull();
    second.samples = second.samples.slice(0, 2);
    expect(score(10, [second]).entries[0].screen).toBe(false);
    const same = runs();
    for (const run of same) for (const sample of run.samples) sample.prompt = "short-1";
    expect(score(3, same).entries[0].issues).toContain("insufficient_screen");
  });

  test("blocks over-budget results, failed checks, and unverified drafts even on one run", () => {
    const bad = runs("ninfer", 50);
    bad[0].checks.correct = false;
    bad[1].checks.cancel = false;
    bad[2].checks.tools = false;
    bad[2].checks.parallel = false;
    bad[2].peakGpuMiB = 4097;
    bad[0].peakHostMiB = 8193;
    const draft = runs("rustingstrata", 40);
    for (const r of draft) r.drafts = 2;
    draft[1].draftsVerified = false;
    const result = score(100, [...runs(), ...bad, ...draft]);
    expect(result.entries[1].issues).toEqual(["correct", "tools", "parallel", "cancel", "host_limit", "gpu_limit"]);
    expect(result.entries[2].issues).toContain("drafts_unverified");
    expect(result.ranking).toEqual([0]);
    expect(result.pilotWinner).toBeNull();
    const base = runs();
    base[0].checks.cancel = false;
    expect(score(100, [...base, ...runs("ninfer", 30)]).ranking).toEqual([]);
  });
});

describe("C3-RUNNERS matched workloads", () => {
  test("separates unmatched artifacts, profiles, hardware and workloads without scoring them", () => {
    const changes = { artifact: "c".repeat(64), profile: "b".repeat(64), device: "GPU-2",
      context: 2048, gpuMiB: 8192, hostMiB: 16384 };
    const foreign = runs("ninfer", 30).map((r) => ({ ...r, ...changes }));
    const prompts = runs("rustingstrata", 40);
    prompts[2].samples[0].prompt = "short-100";
    const tokens = runs("exl3", 40);
    tokens[1].samples[0].tokens--;
    const result = score(100, [...runs(), ...foreign, ...prompts, ...tokens]);
    expect(result.entries[1].mismatch.sort()).toEqual(Object.keys(changes).sort());
    expect(result.entries[2].mismatch).toEqual(["prompt_or_run_count"]);
    expect(result.entries[3].mismatch).toEqual(["output_tokens"]);
    expect(result.entries.slice(1).every((r) => r.comparison === null)).toBe(true);
    expect(result.ranking).toEqual([0]);
    expect(result.pilotWinner).toBeNull();
  });

  test("matches shuffled prompts and groups draft configurations separately", () => {
    const draft = runs("rustingstrata", 50);
    for (const run of draft) {
      run.drafts = 2;
      run.samples.reverse();
    }
    const result = score(8, [...runs(), ...runs("rustingstrata", 80), ...draft]);
    expect(result.pilotWinner).toBe(2);
    expect(result.entries[2].drafts).toBe(2);
  });

  test("separates NInfer host and device variants and requires evidence of CUDA use", () => {
    const device = runs("ninfer", 50).map((r) => ({ ...r, release: "v1-device" }));
    const host = runs("ninfer", 30).map((r) => ({ ...r, release: "v1-host7168" }));
    host[1].peakGpuMiB = 0;
    const result = score(10, [...runs(), ...device, ...host]);
    expect(result.entries[2].issues).toContain("missing_gpu_peak");
    expect(result.pilotWinner).toBe(1);
  });
});

test("rejects malformed reports, unbounded input and unrecognized prompt text", () => {
  const r = report("llama.cpp", 50);
  for (const n of [0, -1, NaN, Infinity, 1.5]) expect(() => score(n, [r])).toThrow();
  expect(() => score(1, [])).toThrow();
  for (const invalid of [null, {}, { ...r, version: 2 }, { ...r, answer: "private" }, { ...r, artifact: "label" },
    { ...r, engine: "unqualified" }, { ...r, drafts: 2 }, { ...r, engine: "rustingstrata", drafts: 1 },
    { ...r, samples: [] }, { ...r, checks: { ...r.checks, correct: 1 } }, { ...r, peakHostMiB: 0 }, { ...r, coldMs: Infinity }]) {
    expect(() => score(3, [invalid])).toThrow();
  }
  for (const override of [{ prompt: "private input" }, { firstMs: NaN }, { totalMs: 10 }, { tokens: 1 },
    { tokens: r.context }, { tokensPerSecond: 0 }, { tokensPerSecond: "3" }]) {
    expect(() => score(1, [{ ...r, samples: [{ ...r.samples[0], ...override }] }])).toThrow();
  }
});

test("CLI emits numeric JSON and keeps invalid contents out of diagnostics", () => {
  const dir = mkdtempSync(join(tmpdir(), "runner-score-"));
  try {
    const path = join(dir, "report.json");
    const cli = join(import.meta.dir, "../../src/bench/runners/score.ts");
    const run = () => Bun.spawnSync([process.execPath, cli, "3", path]);
    writeFileSync(path, JSON.stringify(report("llama.cpp", 50)));
    const valid = run();
    expect(valid.exitCode).toBe(0);
    expect(JSON.parse(valid.stdout.toString())).toMatchObject({ pilotWinner: null, sessionRequests: 3 });
    writeFileSync(path, '{"private content"');
    const refused = run();
    expect(refused.exitCode).not.toBe(0);
    expect(refused.stderr.toString()).not.toContain("private content");
    expect(refused.stdout.length).toBe(0);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

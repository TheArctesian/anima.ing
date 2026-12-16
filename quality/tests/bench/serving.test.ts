import { describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { accuracy, compare, type Batch } from "../../src/bench/serving/compare.ts";
import { bytesRead, physical } from "../../src/bench/serving/disk.ts";
import { Events, type Result } from "../../src/bench/serving/stream.ts";

function row(index: number, totalMs: number): Result {
  return { index, totalMs, firstMs: totalMs / 4, tokensPerSecond: 1000 / totalMs, timing: "native",
    input: 12, output: 64, cached: 0, reads: null, engine: "llama.cpp", copy: "copy", node: "device", peerLayers: 0 };
}

function batch(session: number, times: number[]): Batch {
  return { version: 1, model: "fixture", clients: 1, arm: "local", session, cold: true,
    tokens: 64, range: { low: 5, high: 10 }, disk: null, rows: times.map((n, i) => row(i, n)) };
}

describe("Matched C3 trials (HT-430, HT-431, HT-432)", () => {
  test("pairs by session, separates cold costs and reports warm p95", () => {
    const local = [batch(1, [10, 100, 200]), batch(2, [20, 300, 400])];
    const split = [batch(2, [2000, 150, 200]), batch(1, [1000, 50, 100])];
    const report = compare(local, split);
    expect(report.warmReductionPct).toBe(50);
    expect(report.base.warm.totalMs.p95).toBeCloseTo(385);
    expect(report.other.coldMs).toEqual([1000, 2000]);
    expect(report.coldSessionReductionPct).toBeLessThan(0);
    expect(report.sampleMinimum).toBe(false);
    expect(report.spillConfirmed).toBe(false);
  });

  test("simultaneous streams count wall time only once", () => {
    const local = { ...batch(1, [5, 17, 140, 250]), clients: 2 };
    const report = compare([local], [local]);
    expect(report.base.warmMs).toBe(250);
    expect(report.base.sessionMs).toBe(267);
    expect(report.base.warm.totalMs.n).toBe(2);
  });

  test("rejects a changed route or unmatched sessions", () => {
    const local = batch(1, [500, 250]);
    expect(() => compare([local], [batch(2, [800, 50])])).toThrow();
    const changed = batch(1, [500, 250]);
    changed.rows[1].peerLayers = 5;
    expect(() => compare([local], [changed])).toThrow();
    expect(() => compare([local, local], [local, local])).toThrow();
  });

  test("reports held-out mean and median errors separately and measures coverage", () => {
    const report = accuracy({ low: 8, high: 12 }, [10, 20, 2]);
    expect(report.mapePct).toBe(150);
    expect(report.medianAbsolutePct).toBe(50);
    expect(report.intervalWidth).toBe(4);
    expect(report.coveragePct).toBeCloseTo(100 / 3);
  });

  test("both the server and drive must read in both halves of generation", () => {
    expect(bytesRead("8:1 rbytes=10 wbytes=22\n8:10 rbytes=13", "8:10")).toBe(13);
    const ticks = [10, 20, 30, 40, 50].map((n) => ({ group: n, drive: n * 5, ram: 5, clock: n }));
    expect(physical(ticks)).toMatchObject({ decodeBytes: 40, lateBytes: 20, driveLateBytes: 100, sustained: true });
    expect(physical(ticks.map((p) => ({ ...p, drive: Math.min(150, p.drive) })))?.sustained).toBe(false);
    expect(physical(ticks.map((p) => ({ ...p, group: Math.max(30, p.group) })))?.sustained).toBe(false);
    expect(physical(ticks.slice(0, 2))).toBeNull();
  });

  test("reasoning counts toward time to first token, unlike the role event", () => {
    const events = new Events();
    events.line('data: {"choices":[{"delta":{"role":"assistant"}}]}', 10);
    events.line('data: {"choices":[{"delta":{"reasoning_content":"A"}}]}', 20);
    events.line('data: {"choices":[{"delta":{"content":"B"}}]}', 650);
    events.line('data: {"usage":{"completion_tokens":64},"timings":{"predicted_n":63,"predicted_ms":500}}', 660);
    expect(() => events.finish(680, 64)).toThrow();
    events.line("data: [DONE]", 670);
    expect(events.finish(680, 64)).toMatchObject({ firstMs: 20, tokensPerSecond: 100, timing: "stream" });
    expect(() => events.finish(680, 128)).toThrow();
  });
});

test("a paging baseline can be compared with a split without confirmed spill", () => {
  const local = batch(1, [900, 300, 700]);
  local.disk = { drive: "nvme0n1", limitBytes: 1024, swapMaxBytes: 0 };
  for (const r of local.rows) {
    r.reads = { decodeBytes: 120, lateBytes: 60, driveLateBytes: 80, peakSampledBytes: 512, sustained: true };
  }
  const split = batch(1, [1200, 200, 400]);
  split.disk = local.disk;
  split.arm = "split";
  expect(compare([local], [split]).distinctPlacement).toBe(false);
  for (const r of split.rows) r.peerLayers = 6;
  const report = compare([local], [split]);
  expect(report.distinctPlacement).toBe(true);
  expect(report.base.spillConfirmed).toBe(true);
  expect(report.other.spillConfirmed).toBe(false);
  expect(report.base.warm.peakSampledBytes).toBe(512);
  expect(report.other.short?.totalMs.median).toBe(200);
  expect(report.other.long?.totalMs.median).toBe(400);
  split.rows[2].input = 42;
  expect(compare([local], [split]).matchedInputTokens).toBe(false);
});

test("stock address stream, no forwarded prompt, answer or key in the saved report", async () => {
  const dir = mkdtempSync(join(tmpdir(), "anima-serving-"));
  const out = join(dir, "trial.json");
  const id = "00000000-0000-0000-0000-000000000001";
  const key = "synthetic-credential";
  let seen = 0;
  const server = Bun.serve({
    hostname: "127.0.0.1", port: 0,
    async fetch(req) {
      const body = await req.text();
      if (!body.includes("consecutive integers") || req.headers.get("authorization") !== "Bearer " + key) {
        return new Response("", { status: 403 });
      }
      seen++;
      await Bun.sleep(3);
      return new Response('data: {"choices":[{"delta":{"content":"private answer"}}]}\n\n' +
        'data: {"usage":{"completion_tokens":64},"timings":{"predicted_n":64,"predicted_ms":2}}\n\ndata: [DONE]\n\n', {
        headers: { "Anima-Copy": id, "Anima-Node": id, "Anima-Engine": "llama.cpp", "Anima-Peer-Layers": "4" },
      });
    },
  });
  try {
    const script = join(import.meta.dir, "../../src/bench/serving/run.ts");
    const command = [process.execPath, script, "record", "--port", String(server.port), "--model", "fixture",
      "--out", out, "--session", "1", "--arm", "pair", "--warm", "2", "--clients", "2"];
    const child = Bun.spawn(command, { env: { ANIMA_MODEL_KEY: key }, stdout: "pipe", stderr: "pipe" });
    expect(await child.exited).toBe(0);
    expect(seen).toBe(4);
    const content = readFileSync(out, "utf8");
    expect(content).not.toContain("private answer");
    expect(content).not.toContain("consecutive integers");
    expect(content).not.toContain(key);
    const report = JSON.parse(content) as Batch;
    expect(report.rows[3]).toMatchObject({ timing: "native", peerLayers: 4, tokensPerSecond: 32000 });
  } finally {
    await server.stop(true);
    rmSync(dir, { recursive: true });
  }
});

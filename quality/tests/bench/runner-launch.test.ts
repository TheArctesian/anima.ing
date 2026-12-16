import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gguf } from "../../src/bench/runners/gguf.ts";
import { bound, ready } from "../../src/bench/runners/listener.ts";
import { budget, charged, enforce } from "../../src/bench/runners/memory.ts";
import { options } from "../../src/bench/runners/options.ts";
import { kernels, run, scenario } from "../../src/bench/runners/run.ts";
import { proposed } from "../../src/bench/runners/worker.ts";

const args = ["--executable", "runner", "--model", "local", "--out", "report.json"];

describe("C3-RUNNERS launch policy", () => {
  test("requires exact engine options and never silently exchanges formats", () => {
    for (const invalid of [
      ["--engine", "strata"], ["--engine", "rustingstrata"], ["--engine", "ninfer", "--drafts", "1"],
      ["--engine", "exl3", "--drafts", "2"], ["--engine", "llama.cpp", "--host"],
      ["--engine", "llama.cpp", "--tokens", "9999"], ["--engine", "ninfer", "--port", "8888"],
    ]) expect(() => options([...args, ...invalid])).toThrow();
    expect(options([...args, "--engine", "rustingstrata", "--nvrtc", "library"]).drafts).toBe(2);
    expect(options([...args, "--engine", "exl3"]).drafts).toBe(0);
    expect(options([...args, "--engine", "ninfer", "--drafts", "0", "--host"]).host).toBe(true);
  });

  test("wrong or linked GGUF never starts a worker, cancellation prevents launch", async () => {
    const root = mkdtempSync(join(tmpdir(), "pilot-check-"));
    const input = options([...args, "--engine", "llama.cpp"]);
    try {
      const local = join(root, "local");
      writeFileSync(local, "GGUF");
      const link = join(root, "alias");
      symlinkSync(local, link);
      for (const model of [local, link]) {
        await expect(gguf({ ...input, model }, 12345, "example", 2048)).rejects.toThrow();
      }
      await expect(run(input, AbortSignal.abort())).rejects.toThrow();
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  test("only the scope's PIDs are charged, unknown and over-budget readings fail", () => {
    const members = new Set([1, 5]);
    expect(charged([["1", "32"], ["2", "4096"], ["5", "23"]], members)).toBe(55);
    expect(() => charged([["1", "N/A"]], members)).toThrow();
    expect(() => enforce(8001, 8000, 3000)).toThrow();
    expect(() => enforce(7000, 8000, 511)).toThrow();
    expect(() => budget(16384, 16384)).toThrow();
    expect(budget(16384, 0)).toEqual({ gpuMiB: 14336, margin: 2304 });
  });

});

describe("C3-RUNNERS listener and capability checks", () => {
  test("only a matching owned loopback listener admits a probe", () => {
    const sockets = new Set(["66"]);
    const row = "0: 0100007F:2000 00000000:0000 0A 0 0 0 1000 0 66";
    expect(bound([row], sockets, 8192)).toBe(true);
    expect(bound([row], new Set(["22"]), 8192)).toBe(false);
    expect(() => bound([row], sockets, 8193)).toThrow();
    expect(() => bound([row, row.replace("0100007F", "00000000")], sockets, 8192)).toThrow();
  });

  test("rejects API readiness without mandatory authentication", async () => {
    let protectedApi = false;
    const server = Bun.serve({ port: 0, hostname: "127.0.0.1", fetch(request) {
      if (protectedApi && !request.headers.has("authorization")) return new Response(null, { status: 401 });
      return Response.json({ data: [] });
    } });
    try {
      const endpoint = { port: server.port ?? 0, key: "example", modelId: "fixture" };
      await expect(ready(endpoint, new AbortController().signal)).rejects.toThrow("authentication");
      protectedApi = true;
      expect(await ready(endpoint, new AbortController().signal)).toBe(true);
    } finally {
      await server.stop(true);
    }
  });

  test("cold and reused kernel trials have separate identities and no shared conversation cache", () => {
    const withCache = [...args, "--reuse-kernels", "--sessions", "3"];
    expect(() => options([...withCache, "--engine", "ninfer"])).toThrow();
    const strata = options([...withCache, "--engine", "rustingstrata", "--nvrtc", "lib"]);
    const baseline = options([...withCache, "--engine", "llama.cpp"]);
    expect(kernels(strata, "scratch", 1).suffix).toBe("");
    expect(kernels(strata, "scratch", 2)).toEqual({
      suffix: "-kernel-reuse", env: { CUDA_CACHE_PATH: "scratch", STRATA_CUBIN_CACHE_DIR: "scratch" },
    });
    expect(kernels(baseline, "scratch", 2)).toEqual({
      suffix: "-kernel-reuse", env: { CUDA_CACHE_PATH: "scratch" },
    });
    expect(kernels({ ...strata, reuse: false }, "scratch", 3)).toEqual({ env: {}, suffix: "" });
  });

  test("an MTP option or zero proposals are insufficient evidence", () => {
    expect(proposed("loaded MTP head, --mtp 2")).toBe(false);
    expect(proposed("MTP drafts accepted 0/0")).toBe(false);
    expect(proposed("MTP drafts accepted 0/6 (0.0%)")).toBe(true);
    expect(proposed(" | mtp accepted 11/22 (50%)")).toBe(true);
    expect(scenario(1).label).toBe("short-1");
    expect(scenario(2).prompt.length).toBeGreaterThan(scenario(1).prompt.length);
  });
});

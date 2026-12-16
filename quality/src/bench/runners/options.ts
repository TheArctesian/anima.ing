import { resolve } from "node:path";
import { parseArgs } from "node:util";

export const help = `Run an isolated Linux CUDA pilot with trusted, local inputs only.
bun quality/src/bench/runners/run.ts --engine rustingstrata --executable FILE --model GGUF --nvrtc FILE --out FILE
Engines: llama.cpp, rustingstrata, ninfer, exl3. NInfer and EXL3 use --model DIRECTORY.
--gpu-mib N (default free minus 2048) --host-mib N (default 49152)
--drafts 0|2 (default 2 for RustingStrata and NInfer) --host (NInfer capped host experts)
--warm N (default 8) --tokens N (default 128) --sessions N (default 1, numbered outputs for more)
--reuse-kernels Share only compiled CUDA kernels between GGUF sessions of this run.
See docs/research/compute/runner-pilot.md for hashes, supported hardware and limits.`;

function number(raw: string | undefined, fallback: number, low: number, high: number) {
  if (raw === undefined) return fallback;
  const value = Number(raw);
  if (!/^\d+$/u.test(raw) || !Number.isSafeInteger(value) || value < low || value > high) throw new Error("Invalid pilot limit");
  return value;
}

function runner(name: string | undefined) {
  if (name === "rustingstrata" || name === "llama.cpp" || name === "exl3" || name === "ninfer") return name;
  throw new Error(help);
}

function validateCache(engine: string, sessions: number, reuse: boolean) {
  if (reuse && (sessions < 2 || !["llama.cpp", "rustingstrata"].includes(engine))) {
    throw new Error("Reusing kernels needs multiple GGUF sessions");
  }
}

export function options(args: string[]) {
  const { values: v } = parseArgs({ args, options: {
    engine: { type: "string" }, executable: { type: "string" }, model: { type: "string" },
    out: { type: "string" }, nvrtc: { type: "string" }, drafts: { type: "string" },
    "gpu-mib": { type: "string" }, "host-mib": { type: "string" }, host: { type: "boolean" },
    "reuse-kernels": { type: "boolean" }, warm: { type: "string" }, tokens: { type: "string" }, sessions: { type: "string" },
  } });
  const engine = runner(v.engine);
  if (!v.executable || !v.model || !v.out) throw new Error(help);
  if ((engine === "rustingstrata") !== Boolean(v.nvrtc)) throw new Error("Only RustingStrata needs the pinned --nvrtc library");
  if (v.host && engine !== "ninfer") throw new Error("Host expert mode needs NInfer");
  const speculative = engine === "rustingstrata" || engine === "ninfer";
  const drafts = number(v.drafts, speculative ? 2 : 0, 0, speculative ? 2 : 0);
  if (drafts === 1) throw new Error("Use zero or two drafts");
  const sessions = number(v.sessions, 1, 1, 5);
  const reuse = v["reuse-kernels"] === true;
  validateCache(engine, sessions, reuse);
  return {
    engine, drafts, host: v.host ?? false, model: resolve(v.model), executable: resolve(v.executable),
    nvrtc: v.nvrtc ? resolve(v.nvrtc) : "", out: resolve(v.out),
    warm: number(v.warm, 8, 3, 100), tokens: number(v.tokens, 128, 32, 512),
    sessions, reuse, gpuMiB: number(v["gpu-mib"], 0, 8192, 131072),
    hostMiB: number(v["host-mib"], 49152, 28672, 524288),
  } as const;
}

export type Options = ReturnType<typeof options>;
export interface Launch {
  command: string[];
  env: Record<string, string>;
  authenticated: boolean;
  artifact: string;
  modelId: string;
  release: string;
}

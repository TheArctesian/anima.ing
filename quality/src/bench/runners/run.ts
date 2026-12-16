// C3-RUNNERS. Fresh processes, isolated caches, fixed prompts, no traffic from users.
import { randomBytes } from "node:crypto";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gguf } from "./gguf.ts";
import { port } from "./listener.ts";
import { budget, machine } from "./memory.ts";
import { help, options, type Options, type Launch } from "./options.ts";
import { probe, qualify, type Endpoint } from "./probe.ts";
import { score, type Report } from "./score.ts";
import { supervise } from "./worker.ts";

const tasks = [
  "Describe a greenhouse built on a moon of Jupiter.",
  "Explain why mountain weather changes during a day.",
  "Write a complete program to sort a list of names by length.",
];

export function scenario(n: number) {
  const long = n % 2 === 0;
  const label = (long ? "long-" : "short-") + String(n);
  const context = long ? "The observation deck has a glass roof and a shaded garden. ".repeat(72) : "";
  return { label, prompt: label + ". " + context + tasks[n % tasks.length] + " Write at least 700 words." };
}

async function launch(input: Options & { signal: AbortSignal }, endpoint: Endpoint & { key: string }, directory: string, margin: number): Promise<Launch> {
  const { engine } = input;
  if (engine === "ninfer" || engine === "exl3") {
    const { specialty } = await import("./artifacts.ts");
    return specialty({ ...input, engine, port: endpoint.port, key: endpoint.key, directory });
  }
  return gguf(input, endpoint.port, endpoint.key, margin);
}

export function kernels(input: Options, path: string, index: number) {
  const env: Record<string, string> = {};
  if (input.reuse) {
    env.CUDA_CACHE_PATH = path;
    if (input.engine === "rustingstrata") env.STRATA_CUBIN_CACHE_DIR = path;
  }
  return { env, suffix: input.reuse && index > 1 ? "-kernel-reuse" : "" };
}

async function session(input: Options, directory: string, parent: AbortSignal, cache: ReturnType<typeof kernels>): Promise<Report> {
  const { device, free } = await machine();
  const { gpuMiB, margin } = budget(free, input.gpuMiB);
  const limits = { gpuMiB, hostMiB: input.hostMiB };
  const endpoint = { port: await port(), key: randomBytes(32).toString("hex"), modelId: "" };
  const plan = await launch({ ...input, signal: parent }, endpoint, directory, margin);
  Object.assign(plan.env, cache.env);
  endpoint.modelId = plan.modelId;
  const current = await machine();
  if (current.device !== device) throw new Error("Device changed");
  budget(current.free, gpuMiB);
  const { measurements, peak, evidence } = await supervise({ launch: plan, limits, directory, endpoint }, parent,
    async ({ signal, started, gpu }) => {
      await probe(endpoint, scenario(0).prompt, input.tokens, signal);
      const coldMs = performance.now() - started;
      if (!await gpu()) throw new Error("No GPU use after generation");
      const samples = [];
      for (let i = 1; i <= input.warm; i++) {
        const { label, prompt } = scenario(i);
        const { tokens, firstMs, totalMs, tokensPerSecond } = await probe(endpoint, prompt, input.tokens, signal);
        samples.push({ prompt: label, tokens, firstMs, totalMs, tokensPerSecond });
      }
      const checks = await qualify(endpoint, signal);
      return { coldMs, samples, checks };
    });
  const profile = "qwen36-v1-greedy-1x-" + String(input.tokens) + cache.suffix;
  const suffix = input.engine === "ninfer" ? (input.host ? "-host7168" : "-device") : "";
  return { version: 1, engine: input.engine, release: plan.release + suffix, artifact: plan.artifact, profile,
    device, context: 4096, drafts: input.drafts, draftsVerified: Boolean(input.drafts) === evidence.drafts,
    ...limits, ...peak, ...measurements };
}

export async function run(input: Options, signal: AbortSignal) {
  signal.throwIfAborted();
  const root = mkdtempSync(join(tmpdir(), "anima-pilot-"));
  try {
    return await sessions(input, signal, root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

async function sessions(input: Options, signal: AbortSignal, root: string) {
  const cache = mkdtempSync(join(root, "kernels-"));
  const results: Report[] = [];
  for (let i = 1; i <= input.sessions; i++) {
    signal.throwIfAborted();
    const out = input.sessions === 1 ? input.out : input.out + "." + String(i) + ".json";
    if (existsSync(out)) throw new Error("Report already exists");
    const directory = mkdtempSync(join(root, "worker-"));
    try {
      const report = await session(input, directory, signal, kernels(input, cache, i));
      signal.throwIfAborted();
      score(1, [report]);
      writeFileSync(out, JSON.stringify(report, null, 2) + "\n", { mode: 0o600, flag: "wx" });
      results.push(report);
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  }
  return results;
}

async function main() {
  if (Bun.argv.includes("--help")) {
    console.log(help);
    return;
  }
  const control = new AbortController();
  const stop = () => { control.abort(); };
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    const input = options(Bun.argv.slice(2));
    const results = await run(input, control.signal);
    console.log(JSON.stringify(score(10, results), null, 2));
  } catch (error) {
    // Never emit runner logs, launch arguments, headers, or response bodies.
    const message = error instanceof Error ? error.message : "";
    const known = /^[a-zA-Z][a-zA-Z .-]{1,90}$/u.test(message);
    console.error(known ? message : "Runner pilot failed. Check prerequisites and --help.");
    process.exitCode = 1;
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}

if (import.meta.main) await main();

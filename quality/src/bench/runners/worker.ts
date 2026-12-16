import { randomUUID } from "node:crypto";
import { execFileSync } from "node:child_process";
import { setTimeout as pause } from "node:timers/promises";
import { listening, ready } from "./listener.ts";
import { scope } from "./memory.ts";
import type { Launch } from "./options.ts";
import type { Endpoint } from "./probe.ts";

export interface Limits { gpuMiB: number; hostMiB: number }
interface Evidence { drafts: boolean }
type Group = NonNullable<ReturnType<typeof scope>>;

export function proposed(text: string) {
  return /\bmtp (?:drafts )?accepted \d+\/[1-9]\d*\b/iu.test(text);
}

// Retain only the evidence bit, never request or completion text.
async function drain(stream: ReadableStream<Uint8Array>, evidence: Evidence) {
  const decoder = new TextDecoder();
  let tail = "";
  for await (const chunk of stream) {
    const text = tail + decoder.decode(chunk, { stream: true });
    if (proposed(text)) evidence.drafts = true;
    tail = text.slice(-96);
  }
}

function start(launch: Launch, hostMiB: number, cwd: string) {
  if (!launch.authenticated || !launch.command[0]?.startsWith("/")) throw new Error("Requires private authenticated runner");
  const unit = "anima-pilot-" + randomUUID() + ".scope";
  const args = ["/usr/bin/systemd-run", "--user", "--scope", "--quiet", "--unit", unit,
    "-p", "RuntimeMaxSec=2400", "-p", "MemoryMax=" + String(hostMiB) + "M", "-p", "MemorySwapMax=0",
    "/usr/bin/setpriv", "--pdeathsig", "KILL", "--no-new-privs", "--", "/usr/bin/env", "-u", "XDG_RUNTIME_DIR",
    ...launch.command];
  const child = Bun.spawn(args, { stdin: "ignore", stdout: "pipe", stderr: "pipe", cwd, env: {
    HOME: cwd, XDG_CACHE_HOME: cwd, TMPDIR: cwd, XDG_RUNTIME_DIR: process.env.XDG_RUNTIME_DIR,
    PATH: "/usr/bin:/bin", HF_HUB_OFFLINE: "1", TRANSFORMERS_OFFLINE: "1", CUDA_VISIBLE_DEVICES: "0", ...launch.env,
  } });
  return { unit, child };
}

async function stop({ unit, child }: ReturnType<typeof start>) {
  // Kill the whole scope, including any compiler or inference subprocess.
  try {
    execFileSync("/usr/bin/systemctl", ["--user", "kill", "-s", "KILL", unit], { timeout: 5000, stdio: "ignore" });
  } catch {
    if (child.exitCode === null) child.kill("SIGKILL");
  }
  await child.exited;
  const result = execFileSync("/usr/bin/systemctl", ["--user", "show", "-p", "ActiveState", "--value", unit],
    { timeout: 5000, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
  if (!["inactive", "failed"].includes(result.trim())) throw new Error("Worker scope still active");
}

async function locate(worker: ReturnType<typeof start>, hostMiB: number, signal: AbortSignal) {
  for (let i = 0; i < 100; i++) {
    signal.throwIfAborted();
    const group = scope(worker.child.pid, worker.unit, hostMiB);
    if (group) return group;
    await pause(50);
  }
  throw new Error("No private pilot scope");
}

async function watch(group: Group, cap: number, control: AbortController) {
  try {
    while (!control.signal.aborted) {
      await group.sample(cap);
      await pause(400, undefined, { signal: control.signal });
    }
  } catch (error) {
    control.abort(error);
  }
}

async function waitForApi(group: Group, endpoint: Endpoint, signal: AbortSignal) {
  for (;;) {
    signal.throwIfAborted();
    if (listening(group.members(), endpoint.port) && await ready(endpoint, signal)) return;
    await pause(200, undefined, { signal });
  }
}

interface Setup { launch: Launch; limits: Limits; directory: string; endpoint: Endpoint }
interface Session { signal: AbortSignal; started: number; gpu: () => Promise<number> }

export async function supervise<T>(setup: Setup, parent: AbortSignal, trial: (s: Session) => Promise<T>) {
  parent.throwIfAborted();
  const { launch, directory, limits, endpoint } = setup;
  const control = new AbortController();
  const signal = AbortSignal.any([parent, control.signal, AbortSignal.timeout(2300000)]);
  const started = performance.now();
  const worker = start(launch, limits.hostMiB, directory);
  const evidence = { drafts: false };
  const logs = Promise.all([drain(worker.child.stdout, evidence), drain(worker.child.stderr, evidence)]);
  void worker.child.exited.then(() => { control.abort(new Error("Worker exited")); });
  let monitor: Promise<void> | undefined;
  try {
    const group = await locate(worker, limits.hostMiB, signal);
    monitor = watch(group, limits.gpuMiB, control);
    await waitForApi(group, endpoint, signal);
    const gpu = () => group.sample(limits.gpuMiB);
    const measurements = await trial({ signal, started, gpu });
    if (await gpu() === 0) throw new Error("No CUDA residency");
    signal.throwIfAborted();
    return { measurements, peak: group.peak, evidence };
  } finally {
    control.abort();
    await monitor;
    await stop(worker);
    await logs;
  }
}

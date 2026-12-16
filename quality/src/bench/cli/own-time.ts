// S9: the own time of `anima`, apart from the hub. Each command is run once against a recording proxy of a real hub,
// then timed with hyperfine against a stub that serves the recorded answers at once; a control that starts and exits is timed beside it.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { numberOf, valueOf } from "../arguments.ts";
import { startHub, stopHub } from "../hub/session.ts";
import { record } from "../run-record.ts";
import { commitOf } from "../count/tree.ts";
import { animaEnvironment, throwawayHome } from "./environment.ts";
import { runHyperfine, type Measured, type Timed } from "./hyperfine.ts";
import { releaseBinary, waitForHub } from "../processes.ts";
import { startRecording, startReplay } from "./recording.ts";

const DEVICE = "device-00001";

/** The commands of the metric; `device list` is the main sample. */
export interface CommandSpec {
  name: string;
  args: string[];
}

export const COMMANDS: CommandSpec[] = [
  { name: "device-list", args: ["device", "list", "--json"] },
  { name: "device-get", args: ["device", "get", DEVICE, "--json"] },
  { name: "check-list", args: ["check", "list", "--device", DEVICE, "--json"] },
  { name: "event-list", args: ["event", "list", "--json"] },
];

export function controlBinary(root: string): string {
  return join(root, "quality", "src", "bench", "controls", "target", "release", "start-exit");
}

export class CommandFailed extends Error {
  constructor(name: string, exitCode: number, stderr: string) {
    super(`bench: anima ${name} exited ${exitCode} against the recording proxy: ${stderr.slice(0, 400)}`);
    this.name = "CommandFailed";
  }
}

/** One run of the command; asynchronous, because the recording proxy that it talks to runs in this process. Returns the bytes it printed. */
async function runOnce(binary: string, args: string[], env: Record<string, string>, name: string): Promise<number> {
  const child = Bun.spawn([binary, ...args], { env, stdout: "pipe", stderr: "pipe" });
  const [exitCode, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  if (exitCode !== 0) throw new CommandFailed(name, exitCode, stderr);
  return Buffer.byteLength(stdout);
}

function median(measured: Measured | undefined): number {
  return Math.round((measured?.summary.median ?? Number.NaN) * 1000) / 1000;
}

function timed(binary: string, specs: CommandSpec[], suffix: string): Timed[] {
  return specs.map((spec) => ({ name: `${spec.name}-${suffix}`, argv: [binary, ...spec.args] }));
}

/** Each command once against the recording proxy: the ones that work are measured, a command that fails is reported as not measured. */
async function probe(anima: string, env: Record<string, string>): Promise<{ usable: CommandSpec[]; bytes: number[]; skipped: string[] }> {
  const usable: CommandSpec[] = [];
  const bytes: number[] = [];
  const skipped: string[] = [];
  for (const spec of COMMANDS) {
    try {
      bytes.push(await runOnce(anima, spec.args, env, spec.name));
      usable.push(spec);
    } catch (error) {
      if (!(error instanceof CommandFailed)) throw error;
      skipped.push(error.message);
    }
  }
  return { usable, bytes, skipped };
}

/** The numbers of one round next to the samples: medians of each command against the stub and the real hub, over the control (pure). */
export function countsOf(specs: CommandSpec[], byName: Map<string, Measured>, { bytes, requestsPerCommand, misses }: { bytes: number[]; requestsPerCommand: number; misses: number }): Record<string, number | string> {
  const controlMs = median(byName.get("control"));
  const counts: Record<string, number | string> = {
    control_median_ms: controlMs,
    version_token_median_ms: median(byName.get("version-token")),
    version_bare_median_ms: median(byName.get("version-bare")),
    control_instructions: byName.get("control")?.instructions ?? Number.NaN,
    version_token_instructions: byName.get("version-token")?.instructions ?? Number.NaN,
    version_bare_instructions: byName.get("version-bare")?.instructions ?? Number.NaN,
    stub_requests_per_command: requestsPerCommand,
    stub_misses: misses,
  };
  specs.forEach((spec, at) => {
    const own = median(byName.get(`${spec.name}-stub`));
    counts[`${spec.name}_own_median_ms`] = own;
    counts[`${spec.name}_own_over_control_ms`] = Math.round((own - controlMs) * 1000) / 1000;
    counts[`${spec.name}_own_cpu_ms`] = Math.round((byName.get(`${spec.name}-stub`)?.cpuMs ?? Number.NaN) * 100) / 100;
    counts[`${spec.name}_own_instructions`] = byName.get(`${spec.name}-stub`)?.instructions ?? Number.NaN;
    counts[`${spec.name}_own_peak_kib`] = Math.round(byName.get(`${spec.name}-stub`)?.peakKiB ?? Number.NaN);
    counts[`${spec.name}_real_hub_median_ms`] = median(byName.get(`${spec.name}-real`));
    counts[`${spec.name}_answer_bytes`] = bytes[at] ?? 0;
  });
  return counts;
}

export async function ownTime(root: string, args: string[]): Promise<number> {
  const tree = valueOf(args, "--tree") ?? root;
  const runs = numberOf(args, "--runs", 5);
  const port = numberOf(args, "--port", 18460);
  const control = valueOf(args, "--control") ?? controlBinary(root);
  if (!existsSync(control)) throw new Error(`bench: build the control first (cargo build --release --manifest-path quality/src/bench/controls/Cargo.toml): ${control}`);
  const anima = releaseBinary(tree, "anima");
  const hub = startHub({ tree, fleet: valueOf(args, "--fleet") ?? "fleet_small", port });
  const home = throwawayHome();
  const proxy = startRecording(port + 1, hub.origin);
  const stub = startReplay(port + 2, proxy.recorded);
  try {
    await waitForHub(hub.origin);
    const viaProxy = animaEnvironment({ home, hub: `http://127.0.0.1:${port + 1}`, token: hub.token });
    const { usable, bytes, skipped } = await probe(anima, viaProxy);
    const requestsPerCommand = proxy.count() / Math.max(usable.length, 1);
    proxy.stop();
    const withToken = (origin: string): Record<string, string> => animaEnvironment({ home, hub: origin, token: hub.token });
    const bare = animaEnvironment({ home });
    const commit = commitOf(tree, "HEAD");
    for (let run = 1; run <= runs; run++) {
      const stubbed = await runHyperfine([
        ...timed(anima, usable, "stub"),
        { name: "version-token", argv: [anima, "--version"] },
        { name: "control", argv: [control] },
      ], { env: withToken(`http://127.0.0.1:${port + 2}`) });
      const bareVersion = await runHyperfine([{ name: "version-bare", argv: [anima, "--version"] }], { env: bare });
      const real = await runHyperfine(timed(anima, usable, "real"), { env: withToken(hub.origin) });
      const counts = countsOf(usable, new Map([...stubbed, ...bareVersion, ...real].map((measured) => [measured.name, measured])), { bytes, requestsPerCommand, misses: stub.misses().length });
      const byName = new Map(stubbed.map((measured) => [measured.name, measured]));
      const controlMs = counts["control_median_ms"];
      const path = record({
        metric: "s9-cli",
        commit,
        unit: "ms",
        clock: { start: "hyperfine: fork+exec of `anima device list --json`", stop: "its exit; output to null", where: "hyperfine -N, pinned 0-3,12-15, ANIMA_HUB is a local stub" },
        samples: byName.get("device-list-stub")?.timesMs ?? [],
        counts,
        notes: [
          `run ${run}/${runs}; fleet ${hub.database}; stub answers recorded from the real hub; the control is a binary that starts and exits`,
          ...skipped.map((reason) => `NOT MEASURED: ${reason}`),
        ],
      });
      console.log(`s9-cli run ${run}: device-list own ${String(counts["device-list_own_median_ms"])} ms, control ${String(controlMs)} ms -> ${path}`);
    }
    if (skipped.length > 0) console.error(skipped.map((reason) => `s9-cli: not measured, ${reason}`).join("\n"));
    if (stub.misses().length > 0) console.error(`bench: the stub had no answer for ${[...new Set(stub.misses())].join(", ")}`);
    return 0;
  } finally {
    stub.stop();
    proxy.stop();
    await stopHub(hub);
  }
}

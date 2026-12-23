// The release gateway as a process of the harness: `listen` on a free loopback port, which it writes to standard error.
import { releaseBinary } from "../processes.ts";
import { BenchError } from "../hub/runs.ts";

const LISTENING = /listening on 127\.0\.0\.1:(\d+)\n/;
const LONGEST_START_MS = 20_000;

export interface GatewayProgram {
  port: number;
  pid: number;
  /** The processes of its open sessions, one for each. */
  workers: () => number[];
  /** From just before the process starts to its line `listening on`. */
  startMs: number;
  stop: () => Promise<void>;
}

export const gatewayBinary = (tree: string): string => releaseBinary(tree, "anima-gateway");

export async function startGateway(binary: string, options: string[] = []): Promise<GatewayProgram> {
  const started = performance.now();
  const gateway = Bun.spawn([binary, "listen", "127.0.0.1:0", ...options], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
  const workers = (): number[] =>
    Bun.spawnSync(["pgrep", "-P", String(gateway.pid)]).stdout.toString().split("\n").filter((pid) => pid !== "").map(Number);
  const kill = (): void => gateway.kill("SIGKILL");
  process.on("exit", kill);
  const stop = async (): Promise<void> => {
    process.off("exit", kill);
    gateway.kill();
    await gateway.exited;
  };
  const tooLong = setTimeout(kill, LONGEST_START_MS);
  const reader = gateway.stderr.getReader();
  const decoder = new TextDecoder();
  let said = "";
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    said += decoder.decode(value, { stream: true });
    const port = LISTENING.exec(said)?.[1];
    if (port === undefined) continue;
    const startMs = performance.now() - started;
    clearTimeout(tooLong);
    void drain(reader);
    return { port: Number(port), pid: gateway.pid, workers, startMs, stop };
  }
  clearTimeout(tooLong);
  await stop();
  throw new BenchError(`the gateway ended before it listened: ${said.trim()}`);
}

/** The rest is read and dropped, so that the program never waits on a full pipe. */
async function drain(reader: { read: () => Promise<{ done: boolean }> }): Promise<void> {
  while (!(await reader.read()).done);
}

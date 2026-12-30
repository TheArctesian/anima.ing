// W16: the resident memory of the gateway with no session: 10 s after its start, and after 200 VNC sessions that opened and closed. The
// sessions must leave no process, and no file open in the listener.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { memoryOf } from "../../hub/memory.ts";
import { BenchError } from "../../hub/runs.ts";
import { sleep } from "../../processes.ts";
import { record } from "../../run-record.ts";
import { wholeScreen } from "../desktop.ts";
import { joinSession } from "../hub-side.ts";
import { areasOf } from "../picture.ts";
import { gatewayBinary, startGateway, type GatewayProgram } from "../program.ts";
import { ACCOUNT, startDevice } from "../vnc-device.ts";

const SIZE = { width: 640, height: 480 };
const LONGEST_END_MS = 10_000;

/** Opens a session and closes it at its first picture. */
function openAndClose(port: number, devicePort: number): Promise<void> {
  return new Promise((resolve, reject) => {
    const values = { hostname: "127.0.0.1", port: devicePort, password: ACCOUNT.password };
    const hub = joinSession({ port, protocol: "vnc", values, view: SIZE }, {
      onFrame: ({ instructions }) => {
        if (areasOf(instructions).length === 0) return;
        hub.close();
        resolve();
      },
      onEnd: reject,
    });
  });
}

/** The files that a process has open, sockets too. */
const openFiles = (pid: number): number =>
  Bun.spawnSync(["lsof", "-n", "-P", "-a", "-d", "0-9999", "-p", String(pid), "-F", "f"]).stdout.toString().split("\n").filter((line) => line.startsWith("f")).length;

async function sessionsEnd({ workers }: GatewayProgram): Promise<void> {
  const from = performance.now();
  while (workers().length > 0) {
    if (performance.now() - from > LONGEST_END_MS) throw new BenchError(`${workers().length} worker processes stay after their sessions`);
    await sleep(50);
  }
}

export const listenerMemory: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const sessions = numberOf(args, "--sessions", 200);
  const restMs = numberOf(args, "--rest-ms", 10_000);
  const device = await startDevice({ method: "password" }, SIZE, wholeScreen(SIZE));
  const gateway = await startGateway(gatewayBinary(tree));
  try {
    const read = (): { kib: number; files: number } => ({ kib: memoryOf(gateway.pid).vmRssKiB, files: openFiles(gateway.pid) });
    await sleep(restMs);
    const start = read();
    for (let at = 0; at < sessions; at++) await openAndClose(gateway.port, device.port);
    await sessionsEnd(gateway);
    await sleep(1000);
    const after = read();
    if (device.sessions.length !== sessions) throw new BenchError(`${device.sessions.length} sessions reached the device, not ${sessions}`);
    const path = record({
      metric: "w16-listener-memory",
      commit: commitOf(tree, "HEAD"),
      unit: "KiB",
      clock: { start: `${restMs} ms after the start`, stop: "1 s after the last session ended", where: "the listener process, resident set in KiB with the pages of the program" },
      samples: [after.kib],
      counts: { sessions, at_start_kib: start.kib, files_at_start: start.files, files_after: after.files },
    });
    console.log(`w16-listener-memory: ${JSON.stringify({ start, after })} after ${sessions} sessions -> ${path}`);
    console.log(`METRIC listener_memory ${(after.kib / 1024).toFixed(2)} MB\nMETRIC listener_memory_start ${(start.kib / 1024).toFixed(2)} MB`);
    console.log(`METRIC listener_files_left ${after.files - start.files} files`);
  } finally {
    device.stop();
    await gateway.stop();
  }
  return 0;
};

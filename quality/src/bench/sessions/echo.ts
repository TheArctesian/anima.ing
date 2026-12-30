// S15: typing in an open terminal, one key to its echo, then 50 MB of output; each through the hub and with OpenSSH straight to the
// same stand-in, whose terminal itself echoes the key. The part of the hub is the difference.
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { benchContext, BenchError, settle } from "../hub/runs.ts";
import type { HubSession } from "../hub/session.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { spawnSsh } from "./direct-ssh.ts";
import { FLOOD_BYTES, FLOOD_END, READY, type StandIn } from "./sshd.ts";
import { eachStandIn } from "./stand-in.ts";
import { endSession, startSession } from "./terminal-open.ts";

const LIMIT_MS = 120_000;
/** The hub ends a session whose client is silent for 15 seconds (K4 Section 8.5). */
const PING_MS = 5000;
/** A terminal in line mode holds 1,024 bytes on macOS and does not echo a key after them. */
const MOST_KEYS = 1000;

/** An open terminal: what it shows is counted, and the text of the last of it is kept. */
class Terminal {
  received = 0;
  tail = "";
  private readonly decoder = new TextDecoder();
  private wake: () => void = () => undefined;
  constructor(readonly send: (text: string) => void, readonly close: () => Promise<void>) {}
  take(bytes: Uint8Array): void {
    this.received += bytes.length;
    this.tail = (this.tail + this.decoder.decode(bytes.subarray(-64), { stream: true })).slice(-64);
    this.wake();
  }
  async until(done: () => boolean): Promise<number> {
    const limit = setTimeout(() => this.wake(), LIMIT_MS);
    const started = performance.now();
    while (!done()) {
      if (performance.now() - started >= LIMIT_MS) throw new BenchError(`the terminal stopped after ${this.received} bytes: ${JSON.stringify(this.tail)}`);
      await new Promise<void>((resolve) => { this.wake = resolve; });
    }
    clearTimeout(limit);
    return performance.now();
  }
}
async function throughHub(hub: HubSession, deviceId: string): Promise<Terminal> {
  const { sessionId, url } = await startSession(hub, deviceId);
  const socket = new WebSocket(url, ["anima-terminal"]);
  socket.binaryType = "arraybuffer";
  const ping = setInterval(() => socket.send('{"type":"ping"}'), PING_MS);
  const terminal = new Terminal((text) => void socket.send(Buffer.from(text)), async () => {
    clearInterval(ping);
    socket.close();
    await endSession(hub, sessionId);
  });
  socket.onopen = () => socket.send(JSON.stringify({ type: "resize", cols: 120, rows: 30 }));
  socket.onmessage = (event: MessageEvent) => {
    if (typeof event.data !== "string") terminal.take(new Uint8Array(event.data as ArrayBuffer));
  };
  await terminal.until(() => terminal.tail.includes(READY));
  return terminal;
}
async function direct(standIn: StandIn): Promise<Terminal> {
  const child = spawnSsh(standIn);
  const terminal = new Terminal((text) => {
    child.stdin.write(text);
    void child.stdin.flush();
  }, async () => {
    child.kill("SIGKILL");
    await child.exited;
  });
  void (async () => {
    for await (const chunk of child.stdout) terminal.take(chunk);
  })();
  await terminal.until(() => terminal.tail.includes(READY));
  return terminal;
}
interface Typed {
  echoes: number[];
  floodMbPerS: number;
}
/** Keys with a pause between them, so that each one finds a terminal at rest, as a person's does; then the line that brings the flood. */
async function typeInto(terminal: Terminal, keys: number, warmups: number): Promise<Typed> {
  try {
    const echoes: number[] = [];
    for (let i = 0; i < warmups + keys; i++) {
      await Bun.sleep(5);
      const wanted = terminal.received + 1;
      const started = performance.now();
      terminal.send("k");
      const at = await terminal.until(() => terminal.received >= wanted);
      if (terminal.received !== wanted || !terminal.tail.endsWith("k")) throw new BenchError(`not the echo of one key: ${JSON.stringify(terminal.tail)}`);
      if (i >= warmups) echoes.push(at - started);
    }
    const before = terminal.received;
    const started = performance.now();
    terminal.send("\n");
    const ms = (await terminal.until(() => terminal.tail.includes(FLOOD_END))) - started;
    const bytes = terminal.received - before;
    if (bytes < FLOOD_BYTES) throw new BenchError(`the flood was ${bytes} bytes, not ${FLOOD_BYTES}`);
    return { echoes, floodMbPerS: bytes / 1000 / ms };
  } finally {
    await terminal.close();
  }
}
export const terminalEcho: Command = async (root, args) => {
  const context = benchContext(root, args, 18482);
  const keys = numberOf(args, "--keys", 500);
  const warmups = numberOf(args, "--warmups", 50);
  if (keys + warmups > MOST_KEYS) throw new Error(`bench: at most ${MOST_KEYS} keys with the warm-ups`);
  return eachStandIn(context, args, async ({ hub, standIn, deviceId }, run) => {
    await settle(numberOf(args, "--settle-ms", 2000));
    const alone = await typeInto(await direct(standIn), keys, warmups);
    const typed = await typeInto(await throughHub(hub, deviceId), keys, warmups);
    const echo = summarise(typed.echoes);
    const device = summarise(alone.echoes);
    record({
      metric: "s15-terminal-echo", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before the key is sent on the /terminal WebSocket",
        stop: "the binary message with its echo arrives in the onmessage handler",
        where: "the harness (bun) on loopback, NOT on a screen; the stand-in sshd is on a local address; no TLS, no client tunnel",
      },
      samples: typed.echoes,
      counts: {
        run, fleet: context.fleet, keys, warmups, device_p50_ms: device.median, device_p95_ms: device.p95,
        flood_bytes: FLOOD_BYTES, flood_mb_per_s: typed.floodMbPerS, device_flood_mb_per_s: alone.floodMbPerS,
      },
      notes: ["device: the same keys and the same output with OpenSSH straight to the stand-in, before the hub's turn"],
    });
    console.log(`METRIC TerminalEcho.p50 ${echo.median.toFixed(3)} ms`);
    console.log(`METRIC TerminalEcho.p95 ${echo.p95.toFixed(3)} ms`);
    console.log(`METRIC TerminalEcho.device.p50 ${device.median.toFixed(3)} ms`);
    console.log(`METRIC TerminalEcho.device.p95 ${device.p95.toFixed(3)} ms`);
    console.log(`METRIC TerminalFlood ${typed.floodMbPerS.toFixed(2)} MB/s`);
    console.log(`METRIC TerminalFlood.device ${alone.floodMbPerS.toFixed(2)} MB/s`);
  });
};

// W28: learn that a remote desktop cannot be opened, from just before the hub's side connects to the gateway to the gateway's `error`:
// a device that accepts and then says nothing, for VNC and for RDP, where the time is the gateway's limit and not work; a port that
// refuses; and a wrong password, for VNC and for RDP with NLA. The silent VNC device is the time of the metric.
import { createServer, type AddressInfo, type Server } from "node:net";
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { BenchError } from "../../hub/runs.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { wholeScreen } from "../desktop.ts";
import { joinSession } from "../hub-side.ts";
import { gatewayBinary, startGateway } from "../program.ts";
import { accountOn, startRdpDevice } from "../rdp-open.ts";
import { ACCOUNT, startDevice } from "../vnc-device.ts";

const SIZE = { width: 1920, height: 1080 };
/** Longer than the 16 s of an RDP opening. */
const LONGEST_WAIT_MS = 30_000;
const WRONG = "not-the-password";
/** The statuses of `error` (crates/anima-gateway/src/session.rs). */
const [UPSTREAM_ERROR, UPSTREAM_NOT_FOUND, CLIENT_UNAUTHORIZED] = [0x0203, 0x0207, 0x0301];

interface Case {
  protocol: "vnc" | "rdp";
  port: number;
  password?: string;
  /** The status that this failure must have. */
  status: number;
}

/** Opens a desktop that cannot be opened. The time until the gateway says so; fails on another status, and on a session that opens. */
function failedOpening(gatewayPort: number, { protocol, port, password = ACCOUNT.password, status }: Case): Promise<number> {
  const { promise, resolve, reject } = Promise.withResolvers<number>();
  const values = { hostname: "127.0.0.1", ...(protocol === "rdp" ? accountOn(port) : { port }), password };
  const from = performance.now();
  const hub = joinSession({ port: gatewayPort, protocol, values, view: SIZE }, {
    onFrame: () => reject(new BenchError(`the ${protocol} desktop opened`)),
    onEnd: reject,
    onError: (told, at) => {
      if (told === status) resolve(at - from);
      else reject(new BenchError(`the gateway told status ${told}, not ${status}`));
    },
  });
  const late = setTimeout(() => reject(new BenchError(`no error in ${LONGEST_WAIT_MS} ms`)), LONGEST_WAIT_MS);
  return promise.finally(() => {
    clearTimeout(late);
    hub.close();
  });
}

async function listening(server: Server): Promise<number> {
  await new Promise<void>((ready) => server.listen(0, "127.0.0.1", ready));
  return (server.address() as AddressInfo).port;
}

/** A port where nobody listens: one that was free a moment ago. */
async function closedPort(): Promise<number> {
  const server = createServer();
  const port = await listening(server);
  await new Promise((closed) => server.close(closed));
  return port;
}

export const openFails: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const opens = numberOf(args, "--opens", 10);
  const silent = createServer((socket) => socket.on("error", () => socket.destroy()).resume());
  const silentPort = await listening(silent);
  const vnc = await startDevice({ method: "password", refuses: true }, SIZE, wholeScreen({ width: 64, height: 64 }));
  const rdp = await startRdpDevice(root, args);
  const gateway = await startGateway(gatewayBinary(tree));
  const short: Record<string, Case> = {
    open_refused_port: { protocol: "vnc", port: await closedPort(), status: UPSTREAM_NOT_FOUND },
    open_wrong_password_vnc: { protocol: "vnc", port: vnc.port, password: WRONG, status: CLIENT_UNAUTHORIZED },
    open_wrong_password_rdp: { protocol: "rdp", port: rdp.port, password: WRONG, status: CLIENT_UNAUTHORIZED },
  };
  const times: Record<string, number[]> = { open_silent_vnc: [], open_silent_rdp: [] };
  try {
    for (const [name, failure] of Object.entries(short)) {
      const all: number[] = [];
      for (let at = 0; at <= opens; at++) all.push(await failedOpening(gateway.port, failure));
      // The first warms the code of this process.
      times[name] = all.slice(1);
    }
    // The RDP device ends itself when nobody signs in for 10 s.
    await rdp.stop();
    // Both only wait, each in a process of its own.
    const waits = (["vnc", "rdp"] as const).map((protocol) => failedOpening(gateway.port, { protocol, port: silentPort, status: UPSTREAM_ERROR }));
    const [ofVnc = 0, ofRdp = 0] = await Promise.all(waits);
    Object.assign(times, { open_silent_vnc: [ofVnc], open_silent_rdp: [ofRdp] });
  } finally {
    await rdp.stop();
    await gateway.stop();
    vnc.stop();
    silent.close();
  }
  const path = record({
    metric: "w28-open-fails",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the hub's side connects to the gateway", stop: "the gateway's `error` is read", where: "harness process, which is the hub's side and the VNC devices; loopback" },
    samples: times["open_silent_vnc"] ?? [],
    counts: Object.fromEntries(Object.entries(times).map(([name, values]) => [name, summarise(values).median])),
    notes: ["left out: the hub, the client's drawing and a real network", "a real device may wait before it refuses a password; this one does not"],
  });
  console.log(`w28-open-fails: ${opens} opens of each short case -> ${path}`);
  for (const [name, values] of Object.entries(times)) console.log(`METRIC ${name} ${summarise(values).median.toFixed(3)} ms`);
  return 0;
};

// W8: open a session that the gateway passes on to guacd (`--other-gateway`, `--pass rdp`). A peer in the harness stands for guacd: it
// answers the handshake and sends 1 MB of frames. The metric is the time to the last frame through the gateway, less the time with the same
// peer and no gateway.
import { createServer, type AddressInfo, type Socket } from "node:net";
import type { Command } from "../command.ts";
import { numberOf, valueOf } from "../arguments.ts";
import { commitOf } from "../count/tree.ts";
import { BenchError } from "../hub/runs.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { grain } from "./desktop.ts";
import { encoded, InstructionReader } from "./guacamole.ts";
import { openSession } from "./hub-side.ts";
import { gatewayBinary, startGateway } from "./program.ts";

const FRAMES = 10;
const BLOBS_IN_A_FRAME = 13;
/** The bytes of an image in one `blob`, as guacd cuts them. */
const BLOB_BYTES = 6048;
const VIEW = { width: 1920, height: 1080 };

/** 1 MB of frames in guacd's form. The gateway passes them without a look at the images, so these hold no picture. */
function recorded(): string {
  const blob = Buffer.from(Array.from({ length: BLOB_BYTES }, (_, at) => grain(at, 3))).toString("base64");
  const image = [encoded("img", 0, 14, 0, "image/png", 0, 0), ...Array.from({ length: BLOBS_IN_A_FRAME }, () => encoded("blob", 0, blob)), encoded("end", 0)].join("");
  return Array.from({ length: FRAMES }, (_, frame) => image + encoded("sync", frame + 1)).join("");
}

async function startPeer(frames: string): Promise<{ port: number; stop: () => void }> {
  const sockets = new Set<Socket>();
  const server = createServer({ noDelay: true }, (socket) => {
    const reader = new InstructionReader();
    sockets.add(socket);
    socket.on("error", () => socket.destroy());
    socket.on("data", (bytes: Buffer) => {
      for (const [opcode] of reader.feed(bytes)) {
        if (opcode === "select") socket.write(encoded("args", "VERSION_1_5_0", "hostname", "port", "username", "password"));
        if (opcode === "connect") socket.write(encoded("ready", "$bench") + frames);
      }
    });
  });
  await new Promise<void>((listening) => server.listen(0, "127.0.0.1", listening));
  return {
    port: (server.address() as AddressInfo).port,
    stop: () => {
      for (const socket of sockets) socket.destroy();
      server.close();
    },
  };
}

interface Passed {
  ms: number;
  bytes: number;
}

async function open(port: number): Promise<Passed> {
  const { frames, startedAt, bytes } = await openSession({ port, protocol: "rdp", values: { hostname: "127.0.0.1", port: 9 }, view: VIEW });
  if (frames.length !== FRAMES) throw new BenchError(`${frames.length} of ${FRAMES} frames came`);
  return { ms: (frames.at(-1)?.at ?? Number.NaN) - startedAt, bytes };
}

export const passedOnOpen: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const peer = await startPeer(recorded());
  const gateway = await startGateway(gatewayBinary(tree), ["--other-gateway", `127.0.0.1:${peer.port}`, "--pass", "rdp"]);
  const opens: { direct: Passed; through: Passed }[] = [];
  try {
    // The first pair warms the code of this process.
    for (let at = 0; at <= numberOf(args, "--opens", 10); at++) opens.push({ direct: await open(peer.port), through: await open(gateway.port) });
  } finally {
    await gateway.stop();
    peer.stop();
  }
  const pairs = opens.slice(1);
  if (pairs.some(({ direct, through }) => direct.bytes !== through.bytes)) throw new BenchError("the gateway changed the number of bytes");
  const [direct, through] = [pairs.map((pair) => pair.direct.ms), pairs.map((pair) => pair.through.ms)];
  const path = record({
    metric: "w8-passed-on-open",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the hub's side connects", stop: "the last `sync` is read", where: "harness process, which is the hub's side and the other gateway; loopback" },
    samples: through,
    counts: { bytes_to_hub: pairs[0]?.through.bytes ?? 0, direct_ms: summarise(direct).median },
    notes: ["left out: guacd itself, the device, the hub and the client"],
  });
  const [throughMs, directMs] = [summarise(through).median, summarise(direct).median];
  console.log(`w8-passed-on-open: ${pairs.length} pairs, ${pairs[0]?.through.bytes} bytes -> ${path}`);
  console.log(`METRIC passed_on_open_added ${(throughMs - directMs).toFixed(3)} ms`);
  console.log(`METRIC passed_on_open ${throughMs.toFixed(3)} ms`);
  console.log(`METRIC passed_on_open_direct ${directMs.toFixed(3)} ms`);
  return 0;
};

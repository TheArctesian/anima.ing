// W3: open an RDP desktop of 1920 by 1080 with NLA (TLS, then NTLM inside it), from the hub's connect to the `sync` of the frame that
// completes the first whole picture. The device is the example `desktop` of crates/rdp-test-device, a process of its own:
// `cargo build --release --locked -p rdp-test-device --example desktop` first. It is no part of the gateway, so `--device` can name one build
// for both sides of a comparison.
import { existsSync } from "node:fs";
import { join } from "node:path";
import type { Command } from "../command.ts";
import { numberOf, valueOf } from "../arguments.ts";
import { BenchError } from "../hub/runs.ts";
import { openDesktop, report, type Opening } from "./opening.ts";
import { gatewayBinary, startGateway } from "./program.ts";
import { ACCOUNT } from "./vnc-device.ts";

const SIZE = { width: 1920, height: 1080 };

export async function startRdpDevice(root: string, args: string[]): Promise<{ port: number; stop: () => Promise<void> }> {
  const program = valueOf(args, "--device") ?? join(root, "target", "release", "examples", "desktop");
  if (!existsSync(program)) throw new BenchError(`no RDP device at ${program}: build the example desktop of rdp-test-device`);
  const device = Bun.spawn([program], { stdin: "ignore", stdout: "pipe", stderr: "inherit" });
  const kill = (): void => device.kill("SIGKILL");
  process.on("exit", kill);
  const { value } = await device.stdout.getReader().read();
  const port = Number(new TextDecoder().decode(value).trim().split(":").at(-1));
  if (!(port > 0)) throw new BenchError("the RDP device did not say where it listens");
  return {
    port,
    stop: async () => {
      process.off("exit", kill);
      device.kill();
      await device.exited;
    },
  };
}

/** The values of a session with this device. */
export const accountOn = (port: number): { port: number } & Record<string, string | number> => ({ port, ...ACCOUNT, security: "nla", "ignore-cert": "true" });

export const rdpOpen: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const device = await startRdpDevice(root, args);
  const gateway = await startGateway(gatewayBinary(tree));
  const openings: Opening[] = [];
  try {
    await openDesktop(gateway.port, "rdp", accountOn(device.port), SIZE);
    for (let at = 0; at < numberOf(args, "--opens", 5); at++) openings.push(await openDesktop(gateway.port, "rdp", accountOn(device.port), SIZE));
  } finally {
    await gateway.stop();
    await device.stop();
  }
  report({
    tree,
    metric: "w3-rdp-open",
    line: "rdp_open",
    openings,
    parts: {},
    counts: { device_screen: `${SIZE.width}x${SIZE.height}`, view: `${SIZE.width}x${SIZE.height}` },
    where: "harness process, which is the hub's side; the device is a process of its own; loopback",
  });
  return 0;
};

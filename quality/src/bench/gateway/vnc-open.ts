// W2: open a VNC desktop, from the hub's connect to the `sync` of the frame that completes the first whole picture. The gateway is the
// release program with a worker process for each session; the hub's side and the device are this process, on loopback.
// `--mac` signs in by Apple's method (`--key-bytes 128|512`) and shows a screen of 4104 by 3404 in a view of 1440 by 900.
import type { Command } from "../command.ts";
import { numberOf, valueOf } from "../arguments.ts";
import { BenchError } from "../hub/runs.ts";
import { wholeScreen, type Size } from "./desktop.ts";
import { openDesktop, report, type Opening } from "./opening.ts";
import { gatewayBinary, startGateway } from "./program.ts";
import { ACCOUNT, startDevice, type Device, type Served, type SignIn } from "./vnc-device.ts";

interface Scenario {
  name: string;
  signIn: SignIn;
  size: Size;
  view: Size;
}

function scenarioOf(args: string[]): Scenario {
  if (!args.includes("--mac")) {
    const size = { width: 1920, height: 1080 };
    return { name: "password", signIn: { method: "password" }, size, view: size };
  }
  const keyBytes = numberOf(args, "--key-bytes", 128);
  return { name: `mac-${keyBytes}`, signIn: { method: "apple", keyBytes }, size: { width: 4104, height: 3404 }, view: { width: 1440, height: 900 } };
}

async function open(port: number, device: Device, { signIn, view }: Scenario): Promise<{ opening: Opening; served: Served }> {
  const account = signIn.method === "apple" ? ACCOUNT : { password: ACCOUNT.password };
  const opening = await openDesktop(port, "vnc", { port: device.port, ...account }, view);
  const served = device.sessions.at(-1);
  if (served === undefined) throw new BenchError("the gateway did not reach the device");
  device.checkAccount(served);
  return { opening, served };
}

export const vncOpen: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const scenario = scenarioOf(args);
  const screen = wholeScreen(scenario.size);
  const device = await startDevice(scenario.signIn, scenario.size, screen);
  const gateway = await startGateway(gatewayBinary(tree));
  const opens: { opening: Opening; served: Served }[] = [];
  try {
    // The first session warms the code of this process, not of the gateway: each session has a new worker process.
    await open(gateway.port, device, scenario);
    for (let at = 0; at < numberOf(args, "--opens", 5); at++) opens.push(await open(gateway.port, device, scenario));
  } finally {
    device.stop();
    await gateway.stop();
  }
  report({
    tree,
    metric: `w2-vnc-open-${scenario.name}`,
    line: "vnc_open",
    openings: opens.map(({ opening }) => opening),
    parts: {
      // From the device's connection to the gateway's answer to its challenge; then from the request for the whole screen to its picture.
      sign_in: opens.map(({ served }) => served.answeredAt - served.connectedAt),
      picture: opens.map(({ opening, served }) => opening.pictureAt - served.askedAt),
    },
    counts: { device_screen: `${scenario.size.width}x${scenario.size.height}`, view: `${scenario.view.width}x${scenario.view.height}`, update_bytes: screen.length },
    where: "harness process, which is the hub's side and the device; loopback",
  });
  return 0;
};

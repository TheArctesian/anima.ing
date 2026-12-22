// What each session metric shares: for each run a hub of its own that may reach the stand-in device and nothing else.
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { valueOf } from "../arguments.ts";
import { eachRun, waitForHealth, type BenchContext } from "../hub/runs.ts";
import type { HubSession } from "../hub/session.ts";
import { denies, denyAllExcept, pickLocalAddress } from "./address.ts";
import { addStandIn } from "./device-setup.ts";
import { startSshd, type StandIn } from "./sshd.ts";

export interface Rig {
  hub: HubSession;
  standIn: StandIn;
  /** The stand-in as a device of the hub. */
  deviceId: string;
}

/** `--address`, for a system with no `ip` (macOS) or to keep the stand-in off the local network; else the first global address. */
function addressOf(args: string[]): string {
  const address = valueOf(args, "--address") ?? pickLocalAddress(execFileSync("ip", ["-4", "-o", "addr", "show", "scope", "global"], { encoding: "utf8" }));
  if (address === undefined) throw new Error("bench: this machine has no non-loopback IPv4 address for the stand-in device");
  return address;
}

export async function eachStandIn(context: BenchContext, args: string[], body: (rig: Rig, run: number) => Promise<void>): Promise<number> {
  const address = addressOf(args);
  const deny = denyAllExcept(address);
  if (denies(deny, address)) throw new Error("bench: the deny list refuses the stand-in address itself");
  return eachRun(context, async (hub, run) => {
    const standIn = await startSshd(join(hub.folder, "sshd"), address, context.port + 1);
    const stopOnExit = (): void => void standIn.stop();
    process.on("exit", stopOnExit);
    try {
      await waitForHealth(hub);
      await body({ hub, standIn, deviceId: await addStandIn(hub, standIn) }, run);
    } finally {
      process.off("exit", stopOnExit);
      await standIn.stop();
    }
  }, { ANIMA_PROBE_DENY: deny.join(",") });
}

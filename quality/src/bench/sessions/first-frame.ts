// S11: open session to the first frame, with a stand-in device. The hub runs its SSH client against a user-level sshd on a local
// address (the hub refuses loopback); the hub is told to refuse every other address. A direct `ssh` to the same sshd is the device's own time.
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { numberOf, valueOf } from "../arguments.ts";
import { waitForHub } from "../processes.ts";
import { startHub, stopHub } from "../hub/session.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { commitOf } from "../count/tree.ts";
import { denies, denyAllExcept, pickLocalAddress } from "./address.ts";
import { addStandIn } from "./device-setup.ts";
import { directSshMs } from "./direct-ssh.ts";
import { startSshd } from "./sshd.ts";
import { openSession, type Opening } from "./terminal-open.ts";

const round = (value: number): number => Math.round(value * 100) / 100;
const median = (values: number[]): number => round(summarise(values).median);

export async function firstFrame(root: string, args: string[]): Promise<number> {
  const tree = valueOf(args, "--tree") ?? root;
  const runs = numberOf(args, "--runs", 5);
  const opens = numberOf(args, "--opens", 10);
  const port = numberOf(args, "--port", 18480);
  const address = pickLocalAddress(execFileSync("ip", ["-4", "-o", "addr", "show", "scope", "global"], { encoding: "utf8" }));
  if (address === undefined) throw new Error("bench: this machine has no non-loopback IPv4 address for the stand-in device");
  const probeDeny = denyAllExcept(address);
  if (denies(probeDeny, address)) throw new Error("bench: the deny list refuses the stand-in address itself");
  const hub = startHub({ tree, fleet: valueOf(args, "--fleet") ?? "fleet_small", port, probeDeny: probeDeny.join(",") });
  const standIn = await startSshd(join(hub.folder, "sshd"), address, port + 1);
  try {
    await waitForHub(hub.origin);
    const deviceId = await addStandIn(hub, standIn);
    const commit = commitOf(tree, "HEAD");
    const cold = await openSession(hub, deviceId);
    for (let run = 1; run <= runs; run++) {
      const direct: number[] = [];
      const openings: Opening[] = [];
      for (let at = 0; at < opens; at++) {
        direct.push(await directSshMs(standIn));
        openings.push(await openSession(hub, deviceId));
      }
      const totals = openings.map((opening) => opening.totalMs);
      const path = record({
        metric: "s11-session",
        commit,
        unit: "ms",
        clock: {
          start: "just before the SessionStart GraphQL request",
          stop: "the first WebSocket message on /terminal that holds the stand-in's first output",
          where: "harness process on loopback; hub pinned 0-3,12-15; stand-in sshd (unpinned) on a local address; no TLS, no client tunnel",
        },
        samples: totals,
        counts: {
          mutation_median_ms: median(openings.map((opening) => opening.mutationMs)),
          upgrade_median_ms: median(openings.map((opening) => opening.upgradeMs)),
          first_byte_after_open_median_ms: median(openings.map((opening) => opening.firstByteMs)),
          device_direct_ssh_median_ms: median(direct),
          above_device_median_ms: round(summarise(totals).median - summarise(direct).median),
          cold_first_open_ms: round(cold.totalMs),
          first_message_kinds: openings[0]?.firstKinds.join(",") ?? "",
          stand_in_address: address,
        },
        notes: [
          `run ${run}/${runs}, ${opens} opens; fleet ${hub.database}; the cold open is the first open after the hub's start in this process`,
          "the device's time is OpenSSH to the same sshd (a different client than the hub's russh), so the difference is an estimate",
          "left out: RDP and VNC (no guacd), the Wake-on-LAN, the client's own tunnel in the app, TLS, the VPN path, a real network",
        ],
      });
      console.log(`s11-session run ${run}: total median ${median(totals)} ms, device (ssh) ${median(direct)} ms -> ${path}`);
    }
    return 0;
  } finally {
    await standIn.stop();
    await stopHub(hub);
  }
}

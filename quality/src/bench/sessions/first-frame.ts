// S11: open session to the first frame, with a stand-in device. The hub runs its SSH client against a user-level sshd on a local
// address (the hub refuses loopback); the hub is told to refuse every other address. A direct `ssh` to the same sshd is the device's own time.
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { benchContext, settle } from "../hub/runs.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { directSshMs } from "./direct-ssh.ts";
import { eachStandIn } from "./stand-in.ts";
import { openSession, type Opening } from "./terminal-open.ts";

const round = (value: number): number => Math.round(value * 100) / 100;
const median = (values: number[]): number => round(summarise(values).median);

export const firstFrame: Command = async (root, args) => {
  const context = benchContext(root, args, 18480);
  const opens = numberOf(args, "--opens", 10);
  return eachStandIn(context, args, async ({ hub, standIn, deviceId }, run) => {
    await settle(numberOf(args, "--settle-ms", 0));
    const cold = await openSession(hub, deviceId);
    const direct: number[] = [];
    const openings: Opening[] = [];
    for (let at = 0; at < opens; at++) {
      direct.push(await directSshMs(standIn));
      openings.push(await openSession(hub, deviceId));
    }
    const totals = openings.map((opening) => opening.totalMs);
    const above = round(median(totals) - median(direct));
    const path = record({
      metric: "s11-session",
      commit: context.commit,
      unit: "ms",
      clock: {
        start: "just before the SessionStart GraphQL request",
        stop: "the first WebSocket message on /terminal that holds the stand-in's first output",
        where: "harness process on loopback; hub on the CPUs of the record; stand-in sshd (unpinned) on a local address; no TLS, no client tunnel",
      },
      samples: totals,
      counts: {
        run, opens, fleet: context.fleet,
        mutation_median_ms: median(openings.map((opening) => opening.mutationMs)),
        upgrade_median_ms: median(openings.map((opening) => opening.upgradeMs)),
        first_byte_after_open_median_ms: median(openings.map((opening) => opening.firstByteMs)),
        device_direct_ssh_median_ms: median(direct),
        above_device_median_ms: above,
        cold_first_open_ms: round(cold.totalMs),
        first_message_kinds: openings[0]?.firstKinds.join(",") ?? "",
        stand_in_address: standIn.address,
      },
      notes: [
        "the cold open is the first open after the start of the hub of this run",
        "the device's time is OpenSSH to the same sshd (a different client than the hub's russh), so the difference is an estimate",
        "left out: RDP and VNC (no guacd), the Wake-on-LAN, the client's own tunnel in the app, TLS, the VPN path, a real network",
      ],
    });
    console.log(`s11-session run ${run}: ${opens} opens -> ${path}`);
    console.log(`METRIC SessionOpen.p50 ${median(totals)} ms`);
    console.log(`METRIC SessionOpen.cold ${round(cold.totalMs)} ms`);
    console.log(`METRIC SessionOpen.device ${median(direct)} ms`);
    console.log(`METRIC SessionOpen.above ${above} ms`);
    console.log(`METRIC SessionOpen.mutation ${median(openings.map((opening) => opening.mutationMs))} ms`);
    console.log(`METRIC SessionOpen.upgrade ${median(openings.map((opening) => opening.upgradeMs))} ms`);
    console.log(`METRIC SessionOpen.firstByte ${median(openings.map((opening) => opening.firstByteMs))} ms`);
  });
};

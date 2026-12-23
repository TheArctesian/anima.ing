// G15: the walk of the daily check of the audit chain, on the longest log that a year makes: its processor time and its memory. Use it on
// `--fleet fleet_empty --seed audit:1000000`, so that no check runs beside it.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { processorMs } from "../../processes.ts";
import { summarise } from "../../samples.ts";
import { documentOf } from "../documents/frozen.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, waitForHealth } from "../runs.ts";
import { graphql, type HubSession } from "../session.ts";
import { readStatements, resetStatements } from "../statements.ts";
import { slowest } from "./at-rest.ts";

const LOOK_MS = 50;

/** The resident memory of the hub in MB, from ps. */
function residentMb(hub: HubSession): number {
  return Number(Bun.spawnSync(["ps", "-o", "rss=", "-p", String(hub.process.pid)]).stdout.toString()) / 1024;
}
interface Walked {
  ms: number;
  hubMs: number;
  peakMb: number;
  links: number;
}
async function walk(hub: HubSession): Promise<Walked> {
  let [walking, peakMb] = [true, residentMb(hub)];
  const looking = (async (): Promise<void> => {
    while (walking) {
      await Bun.sleep(LOOK_MS);
      peakMb = Math.max(peakMb, residentMb(hub));
    }
  })();
  const before = processorMs([hub.process.pid]);
  const answer = await graphql(hub, documentOf("AuditChain")).finally(() => { walking = false; });
  const hubMs = processorMs([hub.process.pid]) - before;
  await looking;
  const chain = (answer.body as { data?: { auditChain?: { intact: boolean; links: number } } } | null)?.data?.auditChain;
  if (chain?.intact !== true) throw new BenchError(`the chain is not intact: ${problemOf(answer) ?? "a fault"}`);
  return { ms: answer.ms, hubMs, peakMb, links: chain.links };
}
export const auditWalk: Command = async (root, args) => {
  const context = benchContext(root, args, 18461);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    // The daily check runs at the start too: it must end before the first timed walk.
    await settle(numberOf(args, "--settle-ms", 20_000));
    const restMb = residentMb(hub);
    resetStatements(hub.server, hub.database);
    const walks: Walked[] = [];
    for (let i = 0; i < numberOf(args, "--requests", 5); i++) walks.push(await walk(hub));
    const rows = readStatements(hub.server, hub.database);
    const [time, processor] = [summarise(walks.map((one) => one.ms)), summarise(walks.map((one) => one.hubMs))];
    const [peakMb, links] = [Math.max(...walks.map((one) => one.peakMb)), walks[0]?.links ?? 0];
    record({
      metric: "g15-audit-walk", commit: context.commit, unit: "ms",
      clock: {
        start: "the processor time of the hub just before the read `auditChain`, which walks the chain as the daily check does",
        stop: "the same when its answer came",
        where: "the hub process, from ps; the walk of the database is in the wall time only",
      },
      samples: walks.map((one) => one.hubMs),
      counts: { run, fleet: context.fleet, links, wall_ms: time.median, rest_mb: restMb, peak_mb: peakMb, slowest_statements: slowest(rows, 5) },
    });
    console.log(`METRIC AuditWalk.cpu.hub ${processor.median.toFixed(1)} ms`);
    console.log(`METRIC AuditWalk.wall ${time.median.toFixed(1)} ms`);
    console.log(`METRIC AuditWalk.links ${links} count`);
    console.log(`METRIC AuditWalk.rest ${restMb.toFixed(1)} MB`);
    console.log(`METRIC AuditWalk.peak ${peakMb.toFixed(1)} MB`);
  });
};

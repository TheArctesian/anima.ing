// G11: Prometheus reads `/metrics` of the whole fleet: the first read after a start, a read within the ten seconds that the hub keeps its
// text, and reads after them, which make the text again. A scrape each 15 seconds always makes it again.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { readStatements, resetStatements } from "../statements.ts";
import { upkeepDone } from "./upkeep.ts";

/** Longer than `FRESH_FOR` of `checks/exposition/cache.rs`. */
const STALE_MS = 10_500;

interface Scrape {
  ms: number;
  bytes: number;
  /** Lines with a value. */
  values: number;
}
async function scrape(hub: HubSession): Promise<Scrape> {
  const started = performance.now();
  const reply = await fetch(`${hub.origin}/metrics`, { headers: { authorization: `Bearer ${hub.token}` } });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 200) throw new BenchError(`/metrics answered HTTP ${reply.status}`);
  return { ms, bytes: Buffer.byteLength(text), values: text.split("\n").filter((line) => line !== "" && !line.startsWith("#")).length };
}
/** The statements that took the most time since the reset, those of the background work included. */
function slowest(hub: HubSession): string {
  const rows = readStatements(hub.server, hub.database).sort((a, b) => b.ms - a.ms);
  return rows.slice(0, 8).map((row) => `${row.ms.toFixed(1)} ms in ${row.calls}x ${row.query}`).join(" || ");
}
export const scrapes: Command = async (root, args) => {
  const context = benchContext(root, args, 18457);
  const requests = numberOf(args, "--requests", 3);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const upkeep = await upkeepDone(hub);
    const first = await scrape(hub);
    const kept = await scrape(hub);
    const made: Scrape[] = [];
    resetStatements(hub.server, hub.database);
    for (let i = 0; i < requests; i++) {
      await Bun.sleep(STALE_MS);
      made.push(await scrape(hub));
    }
    const time = summarise(made.map((one) => one.ms));
    const last = made.at(-1) ?? first;
    if (last.values < 10_000) throw new BenchError(`/metrics holds ${last.values} values, not those of a fleet`);
    record({
      metric: "g11-metrics-scrape", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of GET /metrics with a bearer token",
        stop: "the whole response body is read, in the harness (bun) on loopback",
        where: `client side, loopback; each sample comes ${STALE_MS} ms after the one before, so the hub makes the text again`,
      },
      samples: made.map((one) => one.ms),
      counts: { run, upkeep_s: upkeep, fleet: context.fleet, scrapes: requests, first_ms: first.ms, kept_ms: kept.ms, bytes: last.bytes, values: last.values, slowest_statements: slowest(hub) },
      notes: ["the slowest statements are of all the scrapes and of the background work in the same time"],
    });
    console.log(`METRIC Scrape.p50 ${time.median.toFixed(1)} ms`);
    console.log(`METRIC Scrape.first ${first.ms.toFixed(1)} ms`);
    console.log(`METRIC Scrape.kept ${kept.ms.toFixed(2)} ms`);
    console.log(`METRIC Scrape.bytes ${last.bytes} bytes`);
    console.log(`METRIC Scrape.values ${last.values} count`);
  });
};

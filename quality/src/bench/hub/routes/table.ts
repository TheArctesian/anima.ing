// G17: the table of the published names with their certificates, which the route proxy asks the hub for each minute: with 10 names and with 200.
import { mkdtempSync, rmSync } from "node:fs";
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { processorPerRequest } from "../daemon-routes/cpu.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";
import { table } from "./door.ts";
import { doorEnvironment, publish } from "./published.ts";

const COUNTED = 20;
/** TEST-NET-1: the table needs no target that answers. */
const NOWHERE = { address: "192.0.2.10", port: 8080 };

/** Each name must be there with a key that the hub opened. */
function checked(text: string, count: number): void {
  const { names } = JSON.parse(text) as { names: { key_pem: string }[] };
  const opened = names.filter((one) => one.key_pem.startsWith("-----BEGIN PRIVATE KEY-----")).length;
  if (opened !== count) throw new BenchError(`the table holds ${names.length} names and ${opened} keys, not ${count}`);
}
export const routeTable: Command = async (root, args) => {
  const context = benchContext(root, args, 18463);
  const requests = numberOf(args, "--requests", 100);
  const folder = mkdtempSync("/tmp/anima-bench-routes-");
  const { env, socket } = doorEnvironment(folder);
  try {
    return await eachRun(context, async (hub, run) => {
      await waitForHealth(hub);
      await settle(numberOf(args, "--settle-ms", 2000));
      for (const count of [10, 200]) {
        const name = `RouteTable.${count}`;
        publish(hub, count, NOWHERE);
        for (let i = 0; i < 5; i++) checked((await table(socket)).text, count);
        const samples: number[] = [];
        let bytes = 0;
        const processor = await processorPerRequest(hub, requests, async () => {
          for (let i = 0; i < requests; i++) {
            const got = await table(socket);
            samples.push(got.ms);
            bytes = got.text.length;
          }
        });
        resetStatements(hub.server, hub.database);
        for (let i = 0; i < COUNTED; i++) await table(socket);
        const per = perRequest(readStatements(hub.server, hub.database), COUNTED);
        const time = summarise(samples);
        record({
          metric: `g17-route-table.${name}`, commit: context.commit, unit: "ms",
          clock: {
            start: "performance.now() just before the connection to the socket of the hub (ANIMA_ROUTES_SOCKET), as the route proxy makes it",
            stop: "the whole line of the table is read, in the harness (bun)",
            where: "the harness is the proxy; one request after another",
          },
          samples,
          counts: {
            run, fleet: context.fleet, names: count, requests, bytes, statements_per_table: per.statements, rows_per_table: per.rows,
            statement_ms_per_table: per.ms, cpu_hub_ms: processor, top_statements: per.top.join(" || "),
          },
          notes: ["the keys are new test keys, sealed with the key of the run; the chains are random text of the usual length"],
        });
        console.log(`METRIC ${name}.p50 ${time.median.toFixed(3)} ms`);
        console.log(`METRIC ${name}.p95 ${time.p95.toFixed(3)} ms`);
        console.log(`METRIC ${name}.statements ${per.statements} count`);
        console.log(`METRIC ${name}.statements.time ${per.ms.toFixed(3)} ms`);
        console.log(`METRIC ${name}.cpu.hub ${processor.toFixed(3)} ms`);
        console.log(`METRIC ${name}.bytes ${bytes} B`);
      }
    }, env);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
};

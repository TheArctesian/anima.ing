// G2: one write that the operator does often, the rename of a device (`updateDevice`), with the name put back after.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { documentOf } from "../documents/frozen.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, targetOf, waitForHealth } from "../runs.ts";
import { graphql } from "../session.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";

export const write: Command = async (root, args) => {
  const context = benchContext(root, args, 18446);
  const requests = numberOf(args, "--requests", 30);
  const warmups = numberOf(args, "--warmups", 4);
  if ((requests + warmups) % 2 !== 0) throw new BenchError("--requests plus --warmups must be even, so that the last write restores the name");
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const { deviceId } = targetOf(hub, valueOf(args, "--device"));
    const original = psql(hub.server, hub.database, `SELECT name FROM devices.devices WHERE id = '${deviceId}';`).trim();
    let writes = 0;
    const rename = async (): Promise<number> => {
      const name = writes++ % 2 === 0 ? `${original} (bench)` : original;
      const answer = await graphql(hub, documentOf("UpdateDevice"), { id: deviceId, input: { name } });
      const problem = problemOf(answer);
      if (problem !== null) throw new BenchError(`updateDevice: ${problem}`);
      return answer.ms;
    };
    for (let i = 0; i < warmups; i++) await rename();
    resetStatements(hub.server, hub.database);
    const samples: number[] = [];
    for (let i = 0; i < requests; i++) samples.push(await rename());
    const per = perRequest(readStatements(hub.server, hub.database), requests);
    const restored = psql(hub.server, hub.database, `SELECT name FROM devices.devices WHERE id = '${deviceId}';`).trim();
    if (restored !== original) throw new BenchError(`the name of ${deviceId} was not restored`);
    record({
      metric: "g2-write.update-device-name", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of POST /graphql with the frozen client document UpdateDevice (name only)",
        stop: "the whole response body is read, in the harness (bun) on loopback",
        where: "client side, loopback; the name alternates between the original and the original plus ' (bench)', and ends as the original",
      },
      samples,
      counts: {
        run, fleet: context.fleet, writes: requests, warmups, statements_per_write: Math.round(per.statements * 100) / 100,
        rows_per_write: Math.round(per.rows * 100) / 100, statement_shapes: per.shapes, top_statements: per.top.join(" || "),
      },
      notes: ["statements: pg_stat_statements of role anima_hub, reset after the warm-ups, the calls-modulo-N method; the run database is dropped after the run"],
    });
    console.log(`METRIC UpdateDevice.p50 ${summarise(samples).median.toFixed(3)} ms`);
    console.log(`METRIC UpdateDevice.statements ${per.statements} count`);
    console.log(`g2-write run ${run}: ${per.statements} statements per write`);
  });
};

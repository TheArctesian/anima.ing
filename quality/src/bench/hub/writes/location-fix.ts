// G7: a phone sends one position in the form of the OwnTracks app, with an ingest token of its own. Run with `--data-keys`, which seal the
// position, and `--seed places` for a year of older ones.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, waitForHealth } from "../runs.ts";
import { graphql, type HubSession } from "../session.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";

/** The time between two fixes of a phone that moves. */
const APART_S = 60;

interface Phone {
  hub: HubSession;
  authorization: string;
  /** The Unix time of the next fix: the hub keeps one sample for each. */
  at: number;
}
async function newPhone(hub: HubSession, fixes: number): Promise<Phone> {
  const answer = await graphql(hub, 'mutation{createLocationIngestToken(name:"bench phone"){token}}');
  const problem = problemOf(answer);
  if (problem !== null) throw new BenchError(`createLocationIngestToken: ${problem}`);
  const { token } = (answer.body as { data: { createLocationIngestToken: { token: string } } }).data.createLocationIngestToken;
  return { hub, authorization: `Basic ${Buffer.from(`phone:${token}`).toString("base64")}`, at: Math.floor(Date.now() / 1000) - fixes * APART_S };
}
async function sendFix(phone: Phone): Promise<number> {
  phone.at += APART_S;
  const body = JSON.stringify({ _type: "location", tid: "bp", tst: phone.at, lat: 52.0907, lon: 5.1214, acc: 12, alt: 3, vel: 5, batt: 80, conn: "m", t: "u" });
  const started = performance.now();
  const reply = await fetch(`${phone.hub.origin}/locations/v1/owntracks`, {
    method: "POST", headers: { "content-type": "application/json", authorization: phone.authorization }, body,
  });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 200 || text !== "[]") throw new BenchError(`a fix answered HTTP ${reply.status}: ${text.slice(0, 160)}`);
  return ms;
}
const samplesOf = ({ server, database }: HubSession): number => Number(psql(server, database, "SELECT count(*) FROM locations.sample;"));

export const locationFixes: Command = async (root, args) => {
  const context = benchContext(root, args, 18453);
  const requests = numberOf(args, "--requests", 200);
  const warmups = numberOf(args, "--warmups", 20);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const phone = await newPhone(hub, requests + warmups);
    const before = samplesOf(hub);
    for (let i = 0; i < warmups; i++) await sendFix(phone);
    resetStatements(hub.server, hub.database);
    const samples: number[] = [];
    for (let i = 0; i < requests; i++) samples.push(await sendFix(phone));
    const per = perRequest(readStatements(hub.server, hub.database), requests);
    const added = samplesOf(hub) - before;
    if (added !== requests + warmups) throw new BenchError(`the hub kept ${added} of ${requests + warmups} fixes`);
    const { median, p95 } = summarise(samples);
    record({
      metric: "g7-location-fix", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of POST /locations/v1/owntracks (one fix, HTTP Basic with an ingest token)",
        stop: "the whole response body is read, in the harness (bun) on loopback",
        where: "client side, loopback; one fix at a time",
      },
      samples,
      counts: {
        run, fleet: context.fleet, fixes: requests, warmups, samples_before: before, statements_per_fix: per.statements,
        rows_per_fix: per.rows, top_statements: per.top.join(" || "),
      },
      notes: ["statements: pg_stat_statements of role anima_hub, reset after the warm-ups, the calls-modulo-N method"],
    });
    console.log(`METRIC LocationFix.p50 ${median.toFixed(3)} ms`);
    console.log(`METRIC LocationFix.p95 ${p95.toFixed(3)} ms`);
    console.log(`METRIC LocationFix.statements ${per.statements} count`);
  });
};

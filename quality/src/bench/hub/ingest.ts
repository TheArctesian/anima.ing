// G1: one push of a daemon batch, as the daemon sends it: one point, and a batch of 100 points. Also the enrolment that makes the push possible.
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { record } from "../run-record.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, waitForHealth } from "./runs.ts";
import { graphql, type HubSession } from "./session.ts";
import { perRequest, readStatements, resetStatements } from "./statements.ts";

export interface Enrolled {
  deviceId: string;
  token: string;
  /** The identity of the hub, which each signature of a device key names. */
  hub: string;
}
/**
 * Where the next point goes: UTC seconds, a multiple of 10, strictly increasing for one device. The hub takes a batch whose oldest
 * point is at most one hour old and whose newest is at most 60 seconds ahead (`daemon-core/src/wire/check.rs`, `in_range`), so
 * one device has about 360 free slots, and a run that needs more enrols another device.
 */
export interface Cursor {
  next: number;
}
const START_SECONDS_BACK = 3500;
const AHEAD_SECONDS = 50;
export function startCursor(nowMs: number): Cursor {
  return { next: Math.floor(nowMs / 10_000) * 10 - START_SECONDS_BACK };
}
/** Whether `points` more points fit between the cursor and the newest time that the hub takes (pure). */
export function fits(cursor: Cursor, points: number, nowMs: number): boolean {
  return cursor.next + (points - 1) * 10 <= Math.floor(nowMs / 10_000) * 10 + AHEAD_SECONDS;
}
/** The body of one push: `points` points of the series `cpu_percent`, ten seconds apart, from the cursor on (moves the cursor). */
export function pushBody(deviceId: string, cursor: Cursor, points: number): string {
  const list = Array.from({ length: points }, (_, i) => ({
    at: new Date((cursor.next + i * 10) * 1000).toISOString().replace(".000Z", "Z"),
    mean: [12.5],
  }));
  cursor.next += points * 10;
  return JSON.stringify({ device: deviceId, series: [{ kind: "cpu_percent" }], points: list });
}
async function mutate(hub: HubSession, query: string, variables: unknown): Promise<Record<string, Record<string, string>>> {
  const answer = await graphql(hub, query, variables);
  const problem = problemOf(answer);
  if (problem !== null) throw new BenchError(`${query.slice(0, 40)}: ${problem}`);
  return (answer.body as { data: Record<string, Record<string, string>> }).data;
}
/** Enrols a device as a daemon does, through GraphQL and the enrolment route; `keyFor` gives the device key that goes with the code. */
export async function enrolDevice(hub: HubSession, deviceId: string, keyFor?: (code: string) => unknown): Promise<Enrolled> {
  const enrolment = await mutate(hub, "mutation($d:ID!){enrolDaemon(deviceId:$d){code}}", { d: deviceId });
  const code = enrolment["enrolDaemon"]?.["code"] ?? "";
  const reply = await fetch(`${hub.origin}/daemon/v1/enrol`, {
    method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ code, key: keyFor?.(code) }),
  });
  const answer = (await reply.json()) as { token?: string; hub?: string };
  if (!reply.ok || answer.token === undefined || answer.hub === undefined) throw new BenchError(`enrol answered HTTP ${reply.status}`);
  return { deviceId, token: answer.token, hub: answer.hub };
}
/** Enrols new devices, as daemons, on one new site of the run copy: the way R1 does it, through GraphQL. */
async function enroller(hub: HubSession): Promise<() => Promise<Enrolled>> {
  const site = await mutate(hub, "mutation($n:String!,$s:String!){createSite(name:$n,subnet:$s){id}}", { n: "bench-ingest", s: "198.18.0.0/24" });
  let count = 0;
  return async () => {
    count++;
    const device = await mutate(hub, "mutation($s:ID!,$n:String!){createDevice(input:{siteId:$s,name:$n,host:\"198.18.0.5\",os:LINUX,addDefaultCheck:false}){id}}",
      { s: site["createSite"]?.["id"], n: `bench-ingest-${count}` });
    return enrolDevice(hub, device["createDevice"]?.["id"] ?? "");
  };
}
/** The daemon of a run: one enrolled device with a cursor, and a new one when the slots of the hour are used. */
export interface Source {
  hub: HubSession;
  enrol: () => Promise<Enrolled>;
  enrolled: Enrolled;
  cursor: Cursor;
}
export async function openSource(hub: HubSession): Promise<Source> {
  const enrol = await enroller(hub);
  return { hub, enrol, enrolled: await enrol(), cursor: startCursor(Date.now()) };
}
export interface Pushed {
  ms: number;
  requestBytes: number;
}
/** One POST /daemon/v1/push of `points` points, timed at the client; 200 and 204 both mean stored. */
export async function pushPoints(source: Source, points: number): Promise<Pushed> {
  if (!fits(source.cursor, points, Date.now())) {
    source.enrolled = await source.enrol();
    source.cursor = startCursor(Date.now());
  }
  const body = pushBody(source.enrolled.deviceId, source.cursor, points);
  const started = performance.now();
  const reply = await fetch(`${source.hub.origin}/daemon/v1/push`, {
    method: "POST", headers: { "content-type": "application/json", authorization: `Bearer ${source.enrolled.token}` }, body,
  });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 200 && reply.status !== 204) throw new BenchError(`push answered HTTP ${reply.status}: ${text.slice(0, 160)}`);
  return { ms, requestBytes: Buffer.byteLength(body) };
}
const PHASES = [
  { name: "1-point", points: 1, requests: 30, warmups: 5 },
  { name: "100-points", points: 100, requests: 8, warmups: 2 },
];
export const ingest: Command = async (root, args) => {
  const context = benchContext(root, args, 18445);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const source = await openSource(hub);
    for (const phase of PHASES) {
      for (let i = 0; i < phase.warmups; i++) await pushPoints(source, phase.points);
      resetStatements(hub.server, hub.database);
      const pushes: Pushed[] = [];
      for (let i = 0; i < phase.requests; i++) pushes.push(await pushPoints(source, phase.points));
      const per = perRequest(readStatements(hub.server, hub.database), phase.requests);
      record({
        metric: `g1-ingest.${phase.name}`, commit: context.commit, unit: "ms",
        clock: {
          start: "performance.now() just before fetch() of POST /daemon/v1/push with a daemon bearer",
          stop: "the whole response is read, in the harness (bun) on loopback",
          where: "client side, loopback; devices enrolled through GraphQL in the run copy (a new one when the hour of slots is used), one series cpu_percent, no key signature (none confirmed)",
        },
        samples: pushes.map((push) => push.ms),
        counts: {
          run, fleet: context.fleet, points_per_push: phase.points, pushes: phase.requests, warmups: phase.warmups,
          request_bytes: pushes[0]?.requestBytes ?? 0, statements_per_push: Math.round(per.statements * 100) / 100,
          rows_per_push: Math.round(per.rows * 100) / 100, statement_shapes: per.shapes, top_statements: per.top.join(" || "),
        },
        notes: ["statements: pg_stat_statements of role anima_hub, reset after the warm-ups, the calls-modulo-N method"],
      });
      console.log(`g1-ingest.${phase.name} run ${run}: ${per.statements} statements, ${per.rows} rows per push`);
    }
  });
};

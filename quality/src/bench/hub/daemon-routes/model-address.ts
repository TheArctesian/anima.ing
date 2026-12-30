// G18: the model address of a computer asks the hub where a request goes (`routeModelRequest`), with its own credential and a copy that is
// loaded and validated. Give it the seed `models`: 20 machines with 10 copies and 100 model reports each.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { enrolDevice } from "../ingest.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, waitForHealth } from "../runs.ts";
import { graphql, type HubSession } from "../session.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";
import { keyOffer, newDeviceKey } from "../threads/device-key.ts";
import { claim } from "./claim.ts";
import { processorPerRequest } from "./cpu.ts";

const ISSUE = "mutation($device: ID!) { issueModelAddressCredential(device: $device) { value } }";
const ROUTE = `mutation($model: String!, $wait: Int!) { routeModelRequest(model: $model, wait: $wait) {
  step loadJob copy node { id name } server load engine choice code retryAfter resolved { model tag copy } } }`;
/** The first copy of the seed, which the reports of its machine give as ready. */
const COPY = "md5('bench-copy-1')::uuid";
const COUNTED = 50;

interface Loaded {
  device: string;
  copy: string;
  /** `model:tag`, as a program names it. */
  model: string;
}
/** The copy, now also validated on the server that holds it, as a done `model_measure` leaves it. */
function loadedCopy(hub: HubSession): Loaded {
  const line = psql(hub.server, hub.database, `INSERT INTO jobs.jobs (id, work_type, kind, parameters, limit_seconds, limit_idle_seconds, limit_memory_bytes, limit_disk_bytes,
        limit_orphan_seconds, state, attempt, last_device_id, machine_id, actor, claimed_at, result, created_at, state_changed_at, ended_at)
      SELECT md5('bench-measure-1')::uuid, 'model_measure', p.kind, jsonb_build_object('copy', c.id, 'server', r.server_id, 'probe', 'text_short'), p.limit_seconds, p.limit_idle_seconds,
        p.limit_memory_bytes, p.limit_disk_bytes, p.limit_orphan_seconds, 'done', 1, c.device_id, c.device_id, 'User', now(),
        jsonb_set(p.result, '{model,copyState}', '"validated"'), now(), now(), now()
      FROM compute.copies c JOIN jobs.jobs p ON p.id = c.pull_job_id JOIN compute.server_runtimes r ON r.device_id = c.device_id WHERE c.id = ${COPY};
    INSERT INTO compute.validations (copy_id, pull_job_id, job_id, server_id, runtime, version, backend, asked_at)
      SELECT c.id, c.pull_job_id, md5('bench-measure-1')::uuid, r.server_id, r.runtime, r.version, r.backend, now()
      FROM compute.copies c JOIN compute.server_runtimes r ON r.device_id = c.device_id WHERE c.id = ${COPY};
    SELECT device_id, id, model || ':' || tag FROM compute.copies WHERE id = ${COPY};`).trim();
  const [device = "", copy = "", model = ""] = line.split("|");
  if (device === "") throw new BenchError("no model copy: run with --seed models");
  return { device, copy, model };
}
/** A new report of the machine: the hub routes only to a load that it heard of in the last minute. */
function reportNow(hub: HubSession, { device }: Loaded): void {
  psql(hub.server, hub.database, `INSERT INTO jobs.jobs SELECT (jsonb_populate_record(j, jsonb_build_object('id', gen_random_uuid(), 'claimed_at', now(), 'created_at', now(),
      'state_changed_at', now(), 'ended_at', now()))).* FROM jobs.jobs j WHERE machine_id = '${device}' AND work_type = 'model_report' ORDER BY ended_at DESC LIMIT 1;`);
}
async function ask(hub: HubSession, token: string, loaded: Loaded): Promise<number> {
  const answer = await graphql({ origin: hub.origin, token }, ROUTE, { model: loaded.model, wait: 120 });
  const problem = problemOf(answer);
  if (problem !== null) throw new BenchError(`routeModelRequest: ${problem}`);
  const { copy, load, code } = (answer.body as { data: { routeModelRequest: { copy: string | null; load: string | null; code: string | null } } }).data.routeModelRequest;
  if (copy !== loaded.copy || load !== "ready") throw new BenchError(`the hub gave the copy ${String(copy)}, load ${String(load)}, code ${String(code)}`);
  return answer.ms;
}
async function credentialOf(hub: HubSession, device: string): Promise<string> {
  const key = newDeviceKey();
  const enrolled = await enrolDevice(hub, device, (code) => keyOffer(key, code));
  // The claim says that this machine takes work, without which the hub routes nothing to it.
  await claim({ hub, key, enrolled });
  const answer = await graphql(hub, ISSUE, { device });
  const problem = problemOf(answer);
  if (problem !== null) throw new BenchError(`issueModelAddressCredential: ${problem}`);
  return (answer.body as { data: { issueModelAddressCredential: { value: string } } }).data.issueModelAddressCredential.value;
}
export const modelRoutes: Command = async (root, args) => {
  const context = benchContext(root, args, 18464);
  const requests = numberOf(args, "--requests", 200);
  const warmups = numberOf(args, "--warmups", 10);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const loaded = loadedCopy(hub);
    const token = await credentialOf(hub, loaded.device);
    reportNow(hub, loaded);
    for (let i = 0; i < warmups; i++) await ask(hub, token, loaded);
    const samples: number[] = [];
    const processor = await processorPerRequest(hub, requests, async () => {
      for (let i = 0; i < requests; i++) samples.push(await ask(hub, token, loaded));
    });
    reportNow(hub, loaded);
    resetStatements(hub.server, hub.database);
    for (let i = 0; i < COUNTED; i++) await ask(hub, token, loaded);
    const per = perRequest(readStatements(hub.server, hub.database), COUNTED);
    const time = summarise(samples);
    record({
      metric: "g18-model-route", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of POST /graphql with the credential of the model address",
        stop: "the whole response body is read, in the harness (bun) on loopback",
        where: "client side, loopback; one request after another for a copy that is loaded; no model runs",
      },
      samples,
      counts: {
        run, fleet: context.fleet, requests, warmups, statements_per_request: per.statements, rows_per_request: per.rows, statement_ms_per_request: per.ms,
        cpu_hub_ms: processor, top_statements: per.top.join(" || "),
      },
    });
    console.log(`METRIC ModelRoute.p50 ${time.median.toFixed(3)} ms`);
    console.log(`METRIC ModelRoute.p95 ${time.p95.toFixed(3)} ms`);
    console.log(`METRIC ModelRoute.statements ${per.statements} count`);
    console.log(`METRIC ModelRoute.statements.time ${per.ms.toFixed(3)} ms`);
    console.log(`METRIC ModelRoute.rows ${per.rows} count`);
    console.log(`METRIC ModelRoute.cpu.hub ${processor.toFixed(3)} ms`);
  });
};

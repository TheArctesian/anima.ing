// G4: the operator installs a Compose application on a machine (`queueApplicationApply`): the hub checks the file, seals it and queues the
// job. The daemon of that machine then claims the first job, which shows that what was queued can be taken; its claim is timed apart.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { INSTALL_FILE } from "../compose-text.ts";
import { documentOf } from "../documents/frozen.ts";
import { enrolDevice, type Enrolled } from "../ingest.ts";
import { QUEUE_DOCUMENT } from "../operations.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, targetOf, waitForHealth } from "../runs.ts";
import { graphql, type HubSession } from "../session.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";
import { keyOffer, newDeviceKey, signatureHeader, type DeviceKey } from "../threads/device-key.ts";

const CLAIM_PATH = "/work/v1/claim";

interface Queued {
  id: string;
  ms: number;
}
async function queueApply(hub: HubSession, deviceId: string): Promise<Queued> {
  const input = { deviceId, composeFile: INSTALL_FILE, environmentFile: "DB_PASSWORD=synthetic-bench-value\n" };
  const answer = await graphql(hub, documentOf(QUEUE_DOCUMENT), { input });
  const problem = problemOf(answer);
  if (problem !== null) throw new BenchError(`queueApplicationApply: ${problem}`);
  const { id, state } = (answer.body as { data: { queueApplicationApply: { id: string; state: string } } }).data.queueApplicationApply;
  if (state !== "queued") throw new BenchError(`the apply is ${state}, not queued`);
  return { id, ms: answer.ms };
}
/** One signed claim of a Linux machine that takes applications, with the ID of the job that it got; the hub gives an unsigned one no work. */
async function claim(hub: HubSession, enrolled: Enrolled, key: DeviceKey): Promise<Queued> {
  const body = JSON.stringify({
    device: enrolled.deviceId, switch: "off", applications: "on", types: ["container_action", "application_apply"], kinds: ["host"],
    os: "linux", architecture: "x86_64", free: { slots: 0, memoryBytes: 0, diskBytes: 0 }, holds: [], unclean: false,
  });
  const headers = {
    "content-type": "application/json", authorization: `Bearer ${enrolled.token}`,
    "anima-signature": signatureHeader(key, { hub: enrolled.hub, deviceId: enrolled.deviceId, path: CLAIM_PATH, body }),
  };
  const started = performance.now();
  const reply = await fetch(`${hub.origin}${CLAIM_PATH}`, { method: "POST", headers, body });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 200) throw new BenchError(`claim answered HTTP ${reply.status}: ${text.slice(0, 160)}`);
  return { id: (JSON.parse(text) as { id: string }).id, ms };
}
export const queueApplies: Command = async (root, args) => {
  const context = benchContext(root, args, 18451);
  const requests = numberOf(args, "--requests", 30);
  const warmups = numberOf(args, "--warmups", 5);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const key = newDeviceKey();
    const enrolled = await enrolDevice(hub, targetOf(hub, valueOf(args, "--device")).deviceId, (code) => keyOffer(key, code));
    const queued: Queued[] = [];
    for (let i = 0; i < warmups; i++) queued.push(await queueApply(hub, enrolled.deviceId));
    resetStatements(hub.server, hub.database);
    for (let i = 0; i < requests; i++) queued.push(await queueApply(hub, enrolled.deviceId));
    const per = perRequest(readStatements(hub.server, hub.database), requests);
    const taken = await claim(hub, enrolled, key);
    if (!queued.some((one) => one.id === taken.id)) throw new BenchError(`the daemon got the job ${taken.id}, which this run did not queue`);
    const samples = queued.slice(warmups).map((one) => one.ms);
    record({
      metric: "g4-queue-apply", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of POST /graphql with the document QueueApplicationApply (20 services in 402 lines, one variable)",
        stop: "the whole response body is read, in the harness (bun) on loopback",
        where: "client side, loopback; each request is a new application on one machine, and the jobs before it still wait",
      },
      samples,
      counts: {
        run, fleet: context.fleet, applies: requests, warmups, statements_per_apply: Math.round(per.statements * 100) / 100,
        rows_per_apply: Math.round(per.rows * 100) / 100, statement_shapes: per.shapes, top_statements: per.top.join(" || "), claim_ms: taken.ms,
      },
      notes: ["statements: pg_stat_statements of role anima_hub, reset after the warm-ups, the calls-modulo-N method", "claim_ms: one claim of the daemon with every job waiting"],
    });
    console.log(`METRIC QueueApply.p50 ${summarise(samples).median.toFixed(3)} ms`);
    console.log(`METRIC QueueApply.statements ${per.statements} count`);
    console.log(`METRIC QueueApply.claim ${taken.ms.toFixed(3)} ms`);
  });
};

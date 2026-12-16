// S7: each GraphQL operation that the heavy screens send, cold (first request after the start) and warm (N requests).
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { record } from "../run-record.ts";
import { documentOf } from "./documents/frozen.ts";
import { OPERATIONS, type Operation, type Target } from "./operations.ts";
import { benchContext, eachRun, problemOf, settle, targetOf, waitForHealth, type BenchContext } from "./runs.ts";
import { graphql, type Answer, type HubSession } from "./session.ts";
import { perRequest, readStatements, resetStatements, totalCalls } from "./statements.ts";

const round = (value: number): number => Math.round(value * 100) / 100;
interface Cold {
  answer: Answer;
  /** Statements of the hub around the first request; background jobs are inside. */
  statements: number;
  position: number;
}
/** What one run of the sub-command fixes for every operation. */
interface Plan {
  hub: HubSession;
  context: BenchContext;
  target: Target;
  requests: number;
  warmups: number;
}
function send(hub: HubSession, operation: Operation, target: Target): Promise<Answer> {
  return graphql(hub, documentOf(operation.document), operation.variables(target));
}
async function cold(hub: HubSession, operation: Operation, target: Target, position: number): Promise<Cold | string> {
  const before = totalCalls(hub.server, hub.database);
  const answer = await send(hub, operation, target);
  const statements = totalCalls(hub.server, hub.database) - before;
  const problem = problemOf(answer);
  return problem === null ? { answer, statements, position } : problem;
}
async function warm({ hub, target, requests, warmups }: Plan, operation: Operation): Promise<{ samples: number[]; bytes: number }> {
  for (let i = 0; i < warmups; i++) await send(hub, operation, target);
  resetStatements(hub.server, hub.database);
  const samples: number[] = [];
  let bytes = 0;
  for (let i = 0; i < requests; i++) {
    const answer = await send(hub, operation, target);
    samples.push(answer.ms);
    bytes = answer.bytes;
  }
  return { samples, bytes };
}
async function oneOperation(plan: Plan, operation: Operation, first: Cold): Promise<void> {
  const { hub, context, target, requests, warmups } = plan;
  const { samples, bytes } = await warm(plan, operation);
  const per = perRequest(readStatements(hub.server, hub.database), requests);
  record({
    metric: `s7-operations.${operation.id}`,
    commit: context.commit,
    unit: "ms",
    clock: {
      start: "performance.now() just before fetch() of POST /graphql with the frozen client document",
      stop: "the whole response body is read, in the harness (bun) on loopback; the samples are the warm requests",
    where: "client side, loopback, signed in with a login token; not the screen",
    },
    samples,
    counts: {
      operation: operation.id, screen: operation.screen, fleet: context.fleet, requests, warmups,
      cold_ms: round(first.answer.ms), cold_statements_with_background: first.statements, cold_position: first.position, answer_bytes: bytes,
      statements_per_request: round(per.statements), rows_per_request: round(per.rows), statement_shapes: per.shapes, top_statements: per.top.join(" || "),
    },
    notes: [
      "cold = the first request of this operation in a settled new hub process; the operations before it in this run had run already (position in cold_position)",
      "statements and rows: pg_stat_statements of role anima_hub, reset after the warm-ups, the calls-modulo-N method; the answer bytes are of the last warm request",
      `variables: device ${target.deviceId}`,
    ],
  });
  console.log(`${operation.id}: warm p50 ${[...samples].sort((a, b) => a - b)[Math.floor(samples.length / 2)]?.toFixed(2)} ms, ${per.statements} statements, ${bytes} bytes`);
}
export const operations: Command = async (root, args) => {
  const context = benchContext(root, args, 18444);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const plan: Plan = { hub, context, target: targetOf(hub), requests: numberOf(args, "--requests", 50), warmups: numberOf(args, "--warmups", 5) };
    const { target } = plan;
    const colds = new Map<string, Cold>();
    for (const [position, operation] of OPERATIONS.entries()) {
      const result = await cold(hub, operation, target, position);
      if (typeof result === "string") console.error(`s7-operations ${operation.id}: not measured, ${result}`);
      else colds.set(operation.id, result);
    }
    console.log(`s7-operations run ${run}`);
    for (const operation of OPERATIONS) {
      const first = colds.get(operation.id);
      if (first !== undefined) await oneOperation(plan, operation, first);
    }
  });
};

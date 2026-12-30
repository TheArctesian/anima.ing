// S7: each GraphQL operation that the heavy screens send, cold (first request after the start) and warm (N requests).
import type { Command } from "../command.ts";
import { numberOf, valueOf } from "../arguments.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { documentOf } from "./documents/frozen.ts";
import { chosen, devicesAfter, type Operation, type Target } from "./operations.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, targetOf, waitForHealth, type BenchContext } from "./runs.ts";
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
  /** The variables of each operation, by its id; found once, before the clock starts. */
  variables: Map<string, unknown>;
  context: BenchContext;
  target: Target;
  requests: number;
  warmups: number;
}
/** The cursor of the page after this answer, or `null` on the last one; an answer with a problem ends the run. */
function nextPage(operation: Operation, answer: Answer, cursor: (data: unknown) => string | number | null): string | number | null {
  const problem = problemOf(answer);
  if (problem !== null) throw new BenchError(`${operation.id}: ${problem}`);
  return cursor((answer.body as { data: unknown }).data);
}
/** The variables of an operation; for a last page, with the cursor that the pages before it lead to. */
async function variablesOf(hub: HubSession, operation: Operation, target: Target): Promise<unknown> {
  const first = operation.variables(target);
  if (operation.lastPage === undefined) return first;
  let variables = { ...first };
  for (;;) {
    const after = nextPage(operation, await graphql(hub, documentOf(operation.document), variables), devicesAfter);
    if (after === null) return variables;
    variables = { ...first, after };
  }
}
async function send({ hub: signedIn, variables }: Plan, operation: Operation): Promise<Answer> {
  const hub = operation.signedOut === true ? { origin: signedIn.origin, token: "" } : signedIn;
  const first = variables.get(operation.id);
  const answer = await graphql(hub, documentOf(operation.document), first);
  const cursor = operation.everyPage;
  if (cursor === undefined) return answer;
  const whole = { ...answer };
  for (let after = nextPage(operation, answer, cursor); after !== null; ) {
    const page = await graphql(hub, documentOf(operation.document), { ...(first as object), after });
    whole.ms += page.ms;
    whole.bytes += page.bytes;
    after = nextPage(operation, page, cursor);
  }
  return whole;
}
async function cold(plan: Plan, operation: Operation, position: number): Promise<Cold | string> {
  const { hub } = plan;
  const before = totalCalls(hub.server, hub.database);
  const answer = await send(plan, operation);
  const statements = totalCalls(hub.server, hub.database) - before;
  const problem = problemOf(answer);
  if (problem === null && !JSON.stringify(answer.body).includes(operation.holds ?? "")) return `the answer does not hold ${operation.holds ?? ""}`;
  return problem === null ? { answer, statements, position } : problem;
}
async function warm(plan: Plan, operation: Operation): Promise<{ samples: number[]; bytes: number }> {
  const { hub, requests, warmups } = plan;
  for (let i = 0; i < warmups; i++) await send(plan, operation);
  resetStatements(hub.server, hub.database);
  const samples: number[] = [];
  let bytes = 0;
  for (let i = 0; i < requests; i++) {
    const answer = await send(plan, operation);
    const problem = problemOf(answer);
    if (problem !== null) throw new BenchError(`${operation.id}: ${problem}`);
    samples.push(answer.ms);
    bytes = answer.bytes;
  }
  return { samples, bytes };
}
/** Records the operation and gives its warm median. */
async function oneOperation(plan: Plan, operation: Operation, first: Cold): Promise<number> {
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
    where: `client side, loopback, ${operation.signedOut === true ? "with no token" : "signed in with a login token"}; not the screen`,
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
      `variables: device ${target.deviceId}, check ${target.checkId}`,
    ],
  });
  console.log(`METRIC ${operation.id}.p50 ${summarise(samples).median.toFixed(3)} ms`);
  console.log(`METRIC ${operation.id}.cold ${first.answer.ms.toFixed(3)} ms`);
  console.log(`METRIC ${operation.id}.statements ${round(per.statements)} count`);
  console.log(`METRIC ${operation.id}.bytes ${bytes} B`);
  console.log(`${operation.id}: warm p50 ${[...samples].sort((a, b) => a - b)[Math.floor(samples.length / 2)]?.toFixed(2)} ms, ${per.statements} statements, ${bytes} bytes`);
  return summarise(samples).median;
}
export const operations: Command = async (root, args) => {
  const context = benchContext(root, args, 18444);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const target = targetOf(hub, valueOf(args, "--device"));
    const operationsOfRun = chosen(valueOf(args, "--only"));
    for (const { id, before } of operationsOfRun) {
      await before?.(async (query, given) => {
        const problem = problemOf(await graphql(hub, query, given));
        if (problem !== null) throw new BenchError(`${id}: ${problem}`);
      });
    }
    const variables = new Map<string, unknown>();
    for (const operation of operationsOfRun) variables.set(operation.id, await variablesOf(hub, operation, target));
    const plan: Plan = { hub, variables, context, target, requests: numberOf(args, "--requests", 50), warmups: numberOf(args, "--warmups", 5) };
    const colds = new Map<string, Cold>();
    for (const [position, operation] of operationsOfRun.entries()) {
      const result = await cold(plan, operation, position);
      if (typeof result === "string") console.error(`s7-operations ${operation.id}: not measured, ${result}`);
      else colds.set(operation.id, result);
    }
    console.log(`s7-operations run ${run}`);
    let sum = 0;
    for (const operation of operationsOfRun) {
      const first = colds.get(operation.id);
      if (first !== undefined) sum += await oneOperation(plan, operation, first);
    }
    if (colds.size === operationsOfRun.length) console.log(`METRIC sum.p50 ${sum.toFixed(3)} ms`);
  });
};

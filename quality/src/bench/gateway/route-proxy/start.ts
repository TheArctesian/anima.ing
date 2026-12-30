// W18: the start of the route proxy, from the start of its process to the last byte of the first good HTTPS answer of a public name. The
// harness tries the name from the moment that the proxy has its table, again and again without a pause. `--names <n>` sets the table.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { BenchError } from "../../hub/runs.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { answering } from "./applications.ts";
import { certify, type Certified } from "./certificates.ts";
import { startHub } from "./hub.ts";
import { PAGE, publicNames } from "./names.ts";
import { startRouteProxy } from "./program.ts";
import { trusting, visit } from "./visit.ts";

const LONGEST_START_MS = 20_000;

interface Start {
  toTable: number;
  toAnswer: number;
  refused: number;
}

async function startOnce(tree: string, names: Certified[]): Promise<Start> {
  const last = names.at(-1);
  if (last === undefined) throw new BenchError("--names is 1 or more");
  const visited = trusting(last);
  const hub = await startHub(names, answering(PAGE));
  const proxy = await startRouteProxy(tree, hub, { ANIMA_ROUTE_PROXY_NEW_PER_SECOND: "100000" });
  try {
    await hub.tableGiven;
    const toTable = performance.now() - proxy.startedAt;
    for (let refused = 0; performance.now() - proxy.startedAt < LONGEST_START_MS; refused++) {
      try {
        await visit(proxy.port, visited, PAGE);
        return { toTable, toAnswer: performance.now() - proxy.startedAt, refused };
      } catch {
        // The proxy has not read its table to the end: the next visit decides.
      }
    }
    throw new BenchError(`no good answer in ${LONGEST_START_MS} ms`);
  } finally {
    await proxy.stop();
    hub.stop();
  }
}

export const proxyStart: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const names = certify(publicNames(numberOf(args, "--names", 1)));
  const starts: Start[] = [];
  for (let at = 0; at < numberOf(args, "--starts", 10); at++) starts.push(await startOnce(tree, names));
  const samples = starts.map(({ toAnswer }) => toAnswer);
  const [toAnswer, toTable, refused] = [samples, starts.map((start) => start.toTable), starts.map((start) => start.refused)].map((all) => summarise(all).median);
  const metric = `w18-proxy-start-${names.length}`;
  const path = record({
    metric,
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the process starts", stop: "the last byte of the first good answer is read", where: "harness process, which is the hub, the application and the client; loopback" },
    samples,
    counts: { names: names.length, refused_before: refused ?? 0 },
  });
  console.log(`${metric}: ${starts.length} starts, ${refused} visits refused before the first answer -> ${path}`);
  console.log(`METRIC proxy_start ${toAnswer?.toFixed(3)} ms\nMETRIC proxy_start_to_table ${toTable?.toFixed(3)} ms`);
  return 0;
};

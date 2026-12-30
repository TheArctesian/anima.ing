// W20: a page of a document and 40 files of 20 KB, 6 connections at a time, one request for each connection as the proxy wants it. First
// with the limits as they are by default, then with limits that do not count. A browser shows a refused file as broken; the harness asks
// for it again until it is good, so the time is the soonest that the page can be whole.
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { BenchError } from "../../../hub/runs.ts";
import { record } from "../../../run-record.ts";
import { summarise } from "../../../samples.ts";
import { answering } from "../applications.ts";
import { behindProxy, onePublicName } from "../serving.ts";
import { ClosedEarly, pageOf, visit, type Visited } from "../visit.ts";

const FILE = pageOf(20 * 1024);
const FILES = 40;
const AT_A_TIME = 6;
const AGAIN_AFTER_MS = 50;
/** The time in which the default rate of new connections is whole again. */
const BETWEEN_PAGES_MS = 1500;
const NO_LIMITS = {
  ANIMA_ROUTE_PROXY_NEW_PER_SECOND: "100000", ANIMA_ROUTE_PROXY_CONNECTIONS: "1000", ANIMA_ROUTE_PROXY_OPEN_PER_CLIENT: "1000",
};

interface Loaded {
  ms: number;
  /** The files whose first request was refused. */
  broken: number;
  /** All refusals, and those of them that closed the connection before the client could read the 503. */
  refusals: number;
  unread: number;
}

/** Asks for one file until it is good, and counts the refusals in `loaded`. Any other failure ends the run. */
async function file(port: number, name: Visited, loaded: Loaded): Promise<void> {
  for (let first = true; ; first = false) {
    try {
      await visit(port, name, FILE);
      return;
    } catch (error) {
      if (!(error instanceof ClosedEarly) || !/^(HTTP\/1\.1 503 |$)/.test(error.received)) throw error;
      loaded.refusals += 1;
      if (first) loaded.broken += 1;
      if (error.received === "") loaded.unread += 1;
      await Bun.sleep(AGAIN_AFTER_MS);
    }
  }
}

async function load(port: number, name: Visited): Promise<Loaded> {
  const loaded: Loaded = { ms: 0, broken: 0, refusals: 0, unread: 0 };
  const from = performance.now();
  await file(port, name, loaded);
  let left = FILES;
  await Promise.all(Array.from({ length: AT_A_TIME }, async () => {
    while (left > 0) {
      left -= 1;
      await file(port, name, loaded);
    }
  }));
  return { ...loaded, ms: performance.now() - from };
}

async function loads(tree: string, settings: Record<string, string>, times: { pages: number; restMs: number }): Promise<Loaded[]> {
  const visited = onePublicName();
  return behindProxy(tree, { names: [visited], application: answering(FILE), settings }, async (hub, proxy) => {
    const loaded: Loaded[] = [];
    for (let at = 0; at < times.pages; at++) {
      if (at > 0) await Bun.sleep(times.restMs);
      loaded.push(await load(proxy.port, visited));
    }
    if (hub.connects() !== times.pages * (FILES + 1)) throw new BenchError(`${hub.connects()} connections to the application for ${times.pages} pages`);
    return loaded;
  });
}

export const proxyPage: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const byDefault = await loads(tree, {}, { pages: numberOf(args, "--pages", 3), restMs: BETWEEN_PAGES_MS });
  const [, ...free] = await loads(tree, NO_LIMITS, { pages: 11, restMs: 0 });
  if (free.some((page) => page.refusals > 0)) throw new BenchError("a file was refused without limits");
  const [broken, refusals, unread] = (["broken", "refusals", "unread"] as const).map((count) => summarise(byDefault.map((page) => page[count])).median);
  const samples = byDefault.map((page) => page.ms);
  const path = record({
    metric: "w20-proxy-page",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the connection for the document", stop: "the last byte of the last file is read", where: "harness process, which is the hub, the application and the client; loopback" },
    samples,
    counts: { files: FILES + 1, file_bytes: FILE.length, at_a_time: AT_A_TIME, broken: broken ?? 0, refusals: refusals ?? 0, unread: unread ?? 0 },
    notes: [`a refused file is asked for again after ${AGAIN_AFTER_MS} ms; a browser does not do that`],
  });
  console.log(`w20-proxy-page: ${samples.length} pages, ${broken} of ${FILES + 1} files refused at first, ${refusals} refusals in all, ${unread} of them with no 503 to read -> ${path}`);
  console.log(`METRIC proxy_page ${summarise(samples).median.toFixed(3)} ms\nMETRIC proxy_page_broken ${broken} files`);
  console.log(`METRIC proxy_page_no_limits ${summarise(free.map((page) => page.ms)).median.toFixed(3)} ms`);
  return 0;
};

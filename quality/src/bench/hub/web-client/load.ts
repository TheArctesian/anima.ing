// S17: the web client from the hub to a browser with an empty cache: each file of a first visit, six at a time as a browser asks over HTTP/1.1,
// in the order in which it learns of them, with the bytes that go over the wire.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { firstPaintFonts, linkedFiles, routeFiles } from "./first-visit.ts";

const AT_ONCE = 6;

interface Loaded {
  ms: number;
  wireBytes: number;
  files: number;
  compressed: number;
}
/** The waves of a visit: the page, what it links, then the route and the fonts. */
function wavesOf(build: string): string[][] {
  const text = (path: string): string => readFileSync(join(build, path), "utf8");
  const linked = linkedFiles(text("index.html"));
  const app = linked.find((path) => path.includes("/entry/app."));
  if (app === undefined) throw new BenchError("index.html links no entry app.js");
  const route = routeFiles(text(app));
  const fonts = [...linked, ...route].filter((path) => path.endsWith(".css")).flatMap((path) => firstPaintFonts(text(path)));
  const linkedOnce = new Set(linked);
  return [["/"], [...linkedOnce], [...new Set([...route, ...fonts])].filter((path) => !linkedOnce.has(path))];
}
async function visit(hub: HubSession, waves: string[][]): Promise<Loaded> {
  const loaded: Loaded = { ms: 0, wireBytes: 0, files: 0, compressed: 0 };
  const load = async (path: string): Promise<void> => {
    const reply = await fetch(`${hub.origin}${path}`, { headers: { "accept-encoding": "gzip, br" }, decompress: false });
    const body = await reply.arrayBuffer();
    if (reply.status !== 200 || body.byteLength === 0) throw new BenchError(`${path} answered HTTP ${reply.status} with ${body.byteLength} bytes`);
    if (path.endsWith(".js") && !(reply.headers.get("content-type") ?? "").includes("javascript")) throw new BenchError(`${path} is not a script`);
    loaded.wireBytes += body.byteLength;
    loaded.files++;
    if (reply.headers.has("content-encoding")) loaded.compressed++;
  };
  const started = performance.now();
  for (const wave of waves) {
    const waiting = [...wave];
    await Promise.all(Array.from({ length: AT_ONCE }, async () => {
      for (let path = waiting.shift(); path !== undefined; path = waiting.shift()) await load(path);
    }));
  }
  loaded.ms = performance.now() - started;
  return loaded;
}
export const webClient: Command = async (root, args) => {
  const context = benchContext(root, args, 18453);
  const requests = numberOf(args, "--requests", 20);
  const warmups = numberOf(args, "--warmups", 3);
  const build = join(context.tree, "apps", "client", "build");
  const waves = wavesOf(build);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    for (let i = 0; i < warmups; i++) await visit(hub, waves);
    const visits: Loaded[] = [];
    for (let i = 0; i < requests; i++) visits.push(await visit(hub, waves));
    const { files = 0, wireBytes = 0, compressed = 0 } = visits[0] ?? {};
    const time = summarise(visits.map((one) => one.ms));
    record({
      metric: "s17-web-client", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of GET /",
        stop: "the last body of the first visit to /devices is read, in the harness (bun) on loopback",
        where: "client side, loopback; no browser: nothing is parsed or painted, and no network slows the bytes",
      },
      samples: visits.map((one) => one.ms),
      counts: { run, fleet: context.fleet, requests, warmups, files, wire_bytes: wireBytes, compressed_files: compressed },
      notes: [`${AT_ONCE} requests at a time; the files are read out of the client build`],
    });
    console.log(`METRIC WebClient.p50 ${time.median.toFixed(3)} ms`);
    console.log(`METRIC WebClient.p95 ${time.p95.toFixed(3)} ms`);
    console.log(`METRIC WebClient.bytes ${wireBytes} B`);
    console.log(`METRIC WebClient.files ${files} count`);
    console.log(`METRIC WebClient.compressed ${compressed} count`);
  }, { ANIMA_WEB_ROOT: build });
};

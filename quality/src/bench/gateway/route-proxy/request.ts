// W19: a page of 2 KB of a public name, from the start of a new connection to the last byte: a full TLS handshake, a new connection to the
// hub, and one to the application. Each visit is followed by the same request to the application itself.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { BenchError } from "../../hub/runs.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { certify } from "./certificates.ts";
import { startHub } from "./hub.ts";
import { PAGE, publicNames } from "./names.ts";
import { startRouteProxy } from "./program.ts";
import { trusting, visit, visitDirectly } from "./visit.ts";

const NOT_COUNTED = 30;
/** The time in which the proxy makes its TLS configuration from the table. */
const REST_MS = 100;

export const proxyRequest: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const requests = numberOf(args, "--requests", 300);
  const names = certify(publicNames(1));
  const [visited] = names.map(trusting);
  if (visited === undefined) throw new BenchError("no public name");
  const hub = await startHub(names, PAGE);
  const proxy = await startRouteProxy(tree, hub, { ANIMA_ROUTE_PROXY_NEW_PER_SECOND: "100000" });
  const [whole, handshakes, direct]: [number[], number[], number[]] = [[], [], []];
  try {
    await hub.tableGiven;
    await Bun.sleep(REST_MS);
    for (let at = 0; at < NOT_COUNTED + requests; at++) {
      const { ms, handshakeMs } = await visit(proxy.port, visited, PAGE);
      const directMs = await visitDirectly(hub.applicationPort, visited.name, PAGE);
      if (at < NOT_COUNTED) continue;
      whole.push(ms);
      handshakes.push(handshakeMs);
      direct.push(directMs);
    }
    if (hub.connects() !== NOT_COUNTED + requests) throw new BenchError(`${hub.connects()} connections to the application for ${NOT_COUNTED + requests} requests`);
  } finally {
    await proxy.stop();
    hub.stop();
  }
  const added = whole.map((ms, at) => ms - (direct[at] ?? 0));
  const path = record({
    metric: "w19-proxy-request",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the connection", stop: "the last byte of the answer is read", where: "harness process, which is the hub, the application and the client; loopback" },
    samples: whole,
    counts: { answer_bytes: PAGE.length, direct_median_ms: summarise(direct).median },
    notes: ["left out: a real network and the hub's own way to a device", "a resumed handshake is not measured"],
  });
  console.log(`w19-proxy-request: ${requests} requests -> ${path}`);
  for (const [name, all] of Object.entries({ proxy_request: whole, proxy_request_added: added, proxy_request_handshake: handshakes, proxy_request_direct: direct })) {
    const { median, p95 } = summarise(all);
    console.log(`METRIC ${name} ${median.toFixed(3)} ms\nMETRIC ${name}_p95 ${p95.toFixed(3)} ms`);
  }
  return 0;
};

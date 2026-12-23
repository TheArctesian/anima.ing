// W19: a page of 2 KB of a public name, from the start of a new connection to the last byte: a full TLS handshake, a new connection to the
// hub, and one to the application. Each visit is followed by the same request to the application itself.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { commitOf } from "../../count/tree.ts";
import { BenchError } from "../../hub/runs.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { answering } from "./applications.ts";
import { PAGE } from "./names.ts";
import { behindProxy, onePublicName, printMetrics } from "./serving.ts";
import { visit, visitDirectly } from "./visit.ts";

const NOT_COUNTED = 30;

export const proxyRequest: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const requests = numberOf(args, "--requests", 300);
  const visited = onePublicName();
  const [whole, handshakes, direct]: [number[], number[], number[]] = [[], [], []];
  await behindProxy(tree, { names: [visited], application: answering(PAGE), settings: { ANIMA_ROUTE_PROXY_NEW_PER_SECOND: "100000" } }, async (hub, proxy) => {
    for (let at = 0; at < NOT_COUNTED + requests; at++) {
      const { ms, handshakeMs } = await visit(proxy.port, visited, PAGE);
      const directMs = await visitDirectly(hub.applicationPort, visited.name, PAGE);
      if (at < NOT_COUNTED) continue;
      whole.push(ms);
      handshakes.push(handshakeMs);
      direct.push(directMs);
    }
    if (hub.connects() !== NOT_COUNTED + requests) throw new BenchError(`${hub.connects()} connections to the application for ${NOT_COUNTED + requests} requests`);
  });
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
  printMetrics({ proxy_request: whole, proxy_request_added: added, proxy_request_handshake: handshakes, proxy_request_direct: direct });
  return 0;
};

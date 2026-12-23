// W25: a new public name, from the moment that the hub has it to the last byte of its first good HTTPS answer. The proxy reads the table
// each minute, so the moments are spread evenly over that minute: one for each of `--names` proxies, which run side by side.
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { BenchError } from "../../../hub/runs.ts";
import { record } from "../../../run-record.ts";
import { summarise } from "../../../samples.ts";
import { answering } from "../applications.ts";
import { certify, type Certified } from "../certificates.ts";
import { PAGE, publicNames } from "../names.ts";
import { behindProxy } from "../serving.ts";
import { trusting, visit } from "../visit.ts";

/** The pause of `REFRESH` in `crates/route-proxy/src/main.rs`. */
const MINUTE_MS = 60_000;
const LONGEST_WAIT_MS = 2 * MINUTE_MS;
const AGAIN_AFTER_MS = 50;

interface Added {
  ms: number;
  refused: number;
}

async function addName(tree: string, [old, added]: [Certified, Certified], afterMs: number): Promise<Added> {
  const settings = { ANIMA_ROUTE_PROXY_NEW_PER_SECOND: "100000" };
  return behindProxy(tree, { names: [old], application: answering(PAGE), settings }, async (hub, proxy) => {
    await visit(proxy.port, trusting(old), PAGE);
    const visited = trusting(added);
    await Bun.sleep(afterMs);
    hub.serve([old, added]);
    const from = performance.now();
    for (let refused = 0; performance.now() - from < LONGEST_WAIT_MS; refused++) {
      try {
        await visit(proxy.port, visited, PAGE);
        return { ms: performance.now() - from, refused };
      } catch {
        // The proxy does not know the name yet: the next visit decides.
        await Bun.sleep(AGAIN_AFTER_MS);
      }
    }
    throw new BenchError(`no good answer of a new name in ${LONGEST_WAIT_MS} ms`);
  });
}

export const proxyNewName: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const count = numberOf(args, "--names", 10);
  const [old, added] = certify(publicNames(2));
  if (old === undefined || added === undefined) throw new BenchError("no certificates");
  const all = await Promise.all(Array.from({ length: count }, (_, at) => addName(tree, [old, added], (at + 0.5) * MINUTE_MS / count)));
  if (all.some(({ refused }) => refused === 0)) throw new BenchError("a new name served before the proxy could know it");
  const samples = all.map(({ ms }) => ms);
  const path = record({
    metric: "w25-proxy-new-name",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "the table of the stand-in hub has the name", stop: "the last byte of the first good answer is read", where: "harness process, which is the hub, the application and the client; loopback" },
    samples,
    counts: { proxies: count, asked_again_after_ms: AGAIN_AFTER_MS },
    notes: ["left out: the certificate, and the hub's own work before its table has the name"],
  });
  const { median } = summarise(samples);
  console.log(`w25-proxy-new-name: ${samples.map((ms) => (ms / 1000).toFixed(1)).join(" ")} s -> ${path}`);
  console.log(`METRIC proxy_new_name ${median.toFixed(1)} ms\nMETRIC proxy_new_name_longest ${Math.max(...samples).toFixed(1)} ms`);
  return 0;
};

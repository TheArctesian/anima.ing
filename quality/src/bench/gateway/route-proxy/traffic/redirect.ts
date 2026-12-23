// W24: a public name asked for with http://, from the start of a new connection to the last byte of the 308 that names https://. With one
// name in the table, and with 1,000.
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { BenchError } from "../../../hub/runs.ts";
import { record } from "../../../run-record.ts";
import { summarise } from "../../../samples.ts";
import { echo } from "../applications.ts";
import { certifyTogether } from "../certificates.ts";
import { ANY_NAME, publicNames } from "../names.ts";
import { freePort } from "../program.ts";
import { behindProxy, printMetrics } from "../serving.ts";
import { visitDirectly } from "../visit.ts";

const NOT_COUNTED = 30;

async function redirects(tree: string, count: number, requests: number): Promise<number[]> {
  const names = certifyTogether(publicNames(count), ANY_NAME);
  const last = names.at(-1);
  if (last === undefined) throw new BenchError("--names is 1 or more");
  const answer = Buffer.from(`HTTP/1.1 308 Permanent Redirect\r\nlocation: https://${last.name}/page\r\ncontent-length: 0\r\nconnection: close\r\n\r\n`);
  const port = await freePort();
  return behindProxy(tree, { names, application: echo, settings: { ANIMA_ROUTE_PROXY_LISTEN_PLAIN: `127.0.0.1:${port}` } }, async () => {
    const samples: number[] = [];
    for (let at = 0; at < NOT_COUNTED + requests; at++) samples.push(await visitDirectly(port, last.name, answer));
    return samples.slice(NOT_COUNTED);
  });
}

export const proxyRedirect: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const requests = numberOf(args, "--requests", 300);
  const many = numberOf(args, "--names", 1000);
  const [one, samples] = [await redirects(tree, 1, requests), await redirects(tree, many, requests)];
  const path = record({
    metric: "w24-proxy-redirect",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the connection", stop: "the last byte of the redirect is read", where: "harness process, which is the client and the hub; loopback" },
    samples,
    counts: { names: many, one_name_median_ms: summarise(one).median },
  });
  console.log(`w24-proxy-redirect: ${requests} requests with 1 and with ${many} names -> ${path}`);
  printMetrics({ proxy_redirect: samples, proxy_redirect_one_name: one });
  return 0;
};

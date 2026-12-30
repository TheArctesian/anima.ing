// W21: a file of 256 MB of a public name over one connection, to the last byte, with curl as the client. Each download is followed by the
// same one through a plain relay that carries the bytes as the stand-in hub does, and by one from the application itself: what is over the
// relay is the proxy with its TLS, and the processor time of the proxy is the part that the harness cannot hide.
import { once } from "node:events";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { connect, createServer, type AddressInfo, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { BenchError } from "../../../hub/runs.ts";
import { processorMs } from "../../../processes.ts";
import { record } from "../../../run-record.ts";
import { summarise } from "../../../samples.ts";
import { answering } from "../applications.ts";
import { behindProxy, onePublicName } from "../serving.ts";
import { pageOf, visit } from "../visit.ts";

const MEGABYTE = 1024 * 1024;

/** Joins each connection to a new one to the application, in the thread of the harness: the way of the stand-in hub without the proxy. */
async function startRelay(applicationPort: number): Promise<Server> {
  const relay = createServer({ noDelay: true }, (socket) => {
    const toApplication = connect({ port: applicationPort, host: "127.0.0.1", noDelay: true });
    socket.on("error", () => toApplication.destroy());
    toApplication.on("error", () => socket.destroy());
    socket.pipe(toApplication);
    toApplication.pipe(socket);
  });
  relay.listen(0, "127.0.0.1");
  await once(relay, "listening");
  return relay;
}

/** Downloads `url` to nothing; gives curl's own time from its start to the last byte. */
async function download(url: string, bytes: number, options: string[] = []): Promise<number> {
  const curl = Bun.spawn(["curl", "-q", "-sS", "--http1.1", "--noproxy", "*", ...options, "-o", "/dev/null", "-w", "%{http_code} %{size_download} %{time_total}", url], { stderr: "inherit" });
  const [status, size, seconds] = (await new Response(curl.stdout).text()).split(" ").map(Number);
  if ((await curl.exited) !== 0 || status !== 200 || size !== bytes) throw new BenchError(`curl: status ${status}, ${size} of ${bytes} bytes`);
  return (seconds ?? Number.NaN) * 1000;
}

export const proxyDownload: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const bytes = numberOf(args, "--megabytes", 256) * MEGABYTE;
  const file = pageOf(bytes);
  const visited = onePublicName();
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-download-"));
  const trusted = join(folder, "chain.pem");
  writeFileSync(trusted, visited.chain);
  const [whole, relayed, direct, processor]: [number[], number[], number[], number[]] = [[], [], [], []];
  await behindProxy(tree, { names: [visited], application: answering(file) }, async (hub, proxy) => {
    const relay = await startRelay(hub.applicationPort);
    // One download that is not timed, to compare each byte.
    await visit(proxy.port, visited, file);
    for (let at = 0; at < numberOf(args, "--downloads", 3); at++) {
      const before = processorMs([proxy.pid]);
      // The proxy takes only port 443 in a `Host`, so the header has no port.
      whole.push(await download(`https://${visited.name}:${proxy.port}/file`, bytes, ["-H", `host: ${visited.name}`, "--resolve", `${visited.name}:${proxy.port}:127.0.0.1`, "--cacert", trusted]));
      processor.push(processorMs([proxy.pid]) - before);
      relayed.push(await download(`http://127.0.0.1:${(relay.address() as AddressInfo).port}/file`, bytes));
      direct.push(await download(`http://127.0.0.1:${hub.applicationPort}/file`, bytes));
    }
    relay.close();
  }).finally(() => rmSync(folder, { recursive: true }));
  const [wholeMs, relayedMs, directMs, processorTimeMs] = [summarise(whole).median, summarise(relayed).median, summarise(direct).median, summarise(processor).median];
  const path = record({
    metric: "w21-proxy-download",
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "curl starts its connection", stop: "curl has the last byte", where: "curl; the hub and the application are the harness process; loopback" },
    samples: whole,
    counts: { bytes, relayed_median_ms: relayedMs, direct_median_ms: directMs, proxy_processor_ms: processorTimeMs },
  });
  console.log(`w21-proxy-download: ${whole.length} downloads of ${bytes} bytes -> ${path}`);
  for (const [name, ms] of Object.entries({ proxy_download: wholeMs, proxy_download_added: wholeMs - relayedMs, proxy_download_relayed: relayedMs, proxy_download_direct: directMs, proxy_download_cpu: processorTimeMs })) {
    console.log(`METRIC ${name} ${ms.toFixed(1)} ms`);
  }
  return 0;
};

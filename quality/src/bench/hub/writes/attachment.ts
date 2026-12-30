// G6: a file of 100 MB to the hub and back (`/files/v1/attachments`). Run with `--data-keys`, which seal it. The memory of the hub is read
// in a transfer of its own, after the timed ones.
import { createHash, randomBytes } from "node:crypto";
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";

const MB = 1_000_000;
const MEMORY_EVERY_MS = 50;

const digestOf = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");

/** New bytes at the front, because the hub keeps a file that it already has only once. */
function renew(file: Buffer): void {
  randomBytes(32).copy(file);
}
interface Sent {
  id: string;
  ms: number;
}
async function upload(hub: HubSession, file: Buffer): Promise<Sent> {
  const started = performance.now();
  const reply = await fetch(`${hub.origin}/files/v1/attachments?owner=bench:file&name=bench.bin&key=engine`, {
    method: "POST", headers: { "content-type": "application/octet-stream", authorization: `Bearer ${hub.token}` }, body: file,
  });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 201) throw new BenchError(`the upload answered HTTP ${reply.status}: ${text.slice(0, 160)}`);
  return { id: (JSON.parse(text) as { id: string }).id, ms };
}
async function download(hub: HubSession, id: string, file: Buffer): Promise<number> {
  const started = performance.now();
  const reply = await fetch(`${hub.origin}/files/v1/attachments/${id}`, { headers: { authorization: `Bearer ${hub.token}` } });
  const bytes = new Uint8Array(await reply.arrayBuffer());
  const ms = performance.now() - started;
  if (reply.status !== 200) throw new BenchError(`the download answered HTTP ${reply.status}`);
  if (digestOf(bytes) !== digestOf(file)) throw new BenchError(`the download of ${bytes.length} bytes is not the file that was sent`);
  return ms;
}
/** The resident memory of the hub in MB, from `ps`, which Linux and macOS both have. */
function residentMb(hub: HubSession): number {
  return Number(Bun.spawnSync(["ps", "-o", "rss=", "-p", String(hub.process.pid)]).stdout.toString()) / 1024;
}
/** The most memory that the hub held while `work` ran, looked at every 50 ms. */
async function peakDuring(hub: HubSession, work: Promise<unknown>): Promise<number> {
  let peak = residentMb(hub);
  const timer = setInterval(() => { peak = Math.max(peak, residentMb(hub)); }, MEMORY_EVERY_MS);
  try {
    await work;
  } finally {
    clearInterval(timer);
  }
  return Math.max(peak, residentMb(hub));
}
export const attachments: Command = async (root, args) => {
  const context = benchContext(root, args, 18452);
  const requests = numberOf(args, "--requests", 3);
  const megabytes = numberOf(args, "--megabytes", 100);
  const file = randomBytes(megabytes * MB);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const atRest = residentMb(hub);
    await download(hub, (await upload(hub, file)).id, file);
    const uploads: number[] = [];
    const downloads: number[] = [];
    for (let i = 0; i < requests; i++) {
      renew(file);
      const sent = await upload(hub, file);
      uploads.push(sent.ms);
      downloads.push(await download(hub, sent.id, file));
    }
    renew(file);
    const peak = await peakDuring(hub, upload(hub, file).then(({ id }) => download(hub, id, file)));
    const up = summarise(uploads).median;
    const down = summarise(downloads).median;
    record({
      metric: "g6-attachment", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of POST /files/v1/attachments with the whole file as its body",
        stop: "the whole response body is read, in the harness (bun) on loopback",
        where: "client side, loopback; the samples are the uploads, each of a file that the hub does not have",
      },
      samples: uploads,
      counts: { run, fleet: context.fleet, megabytes, transfers: requests, download_p50_ms: down, memory_at_rest_mb: atRest, memory_peak_mb: peak },
      notes: ["one transfer each way goes first and is not counted", "each download is compared with the file by its SHA-256, outside the time"],
    });
    console.log(`METRIC Attachment.upload.p50 ${up.toFixed(1)} ms`);
    console.log(`METRIC Attachment.download.p50 ${down.toFixed(1)} ms`);
    console.log(`METRIC Attachment.upload.rate ${((megabytes * 1000) / up).toFixed(1)} MB/s`);
    console.log(`METRIC Attachment.download.rate ${((megabytes * 1000) / down).toFixed(1)} MB/s`);
    console.log(`METRIC Attachment.memory.rest ${atRest.toFixed(1)} MB`);
    console.log(`METRIC Attachment.memory.peak ${peak.toFixed(1)} MB`);
  });
};

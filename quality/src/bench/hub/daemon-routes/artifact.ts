// G9: the archive of a finished build: the daemon sends it to the hub (`/work/v1/artifact`), and the operator downloads it
// (`/builds/v1/source-artifacts`). The hub keeps the bytes as they come and reads an image out of them only when asked for one.
import { createHash, randomBytes, randomUUID } from "node:crypto";
import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { enrolDevice } from "../ingest.ts";
import { BenchError, benchContext, eachRun, settle, targetOf, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { keyOffer, newDeviceKey, signatureHeader } from "../threads/device-key.ts";
import { claim, type Daemon } from "./claim.ts";

const PATH = "/work/v1/artifact";
const MB = 1_000_000;
const QUOTA_BYTES = 64_000 * MB;
const RESERVE_BYTES = 1000 * MB;

interface Archive {
  bytes: Buffer;
  digest: string;
}
const digestOf = (bytes: Uint8Array): string => `sha256:${createHash("sha256").update(bytes).digest("hex")}`;

/** A build that this machine holds and has finished but for its archive. */
function finishingJob({ hub, enrolled }: Daemon): string {
  const id = randomUUID();
  const parameters = { recipe: "source_image_v1", strategy: "auto", commit: "a".repeat(40), target: "linux-x86_64", trigger: "operator", origin: "default_branch" };
  psql(hub.server, hub.database, `INSERT INTO jobs.jobs (id, work_type, kind, os, architecture, forge, owner, name, parameters, limit_seconds, limit_idle_seconds,
      limit_memory_bytes, limit_disk_bytes, limit_orphan_seconds, state, attempt, device_id, last_device_id, lease_ends_at, claimed_at, created_at, state_changed_at)
    VALUES ('${id}', 'build', 'container', 'linux', 'x86_64', 'github', 'bench', 'repository', '${JSON.stringify(parameters)}'::jsonb, 3600, 600, 4294967296,
      21474836480, 300, 'finishing', 1, '${enrolled.deviceId}', '${enrolled.deviceId}', now() + interval '1 hour', now(), now(), now());`);
  return id;
}
/** The download is only for a build that is done. */
function finish(hub: HubSession, job: string): void {
  psql(hub.server, hub.database, `UPDATE jobs.jobs SET state = 'done', device_id = NULL, lease_ends_at = NULL, state_changed_at = now(), ended_at = now() WHERE id = '${job}';`);
}
async function upload({ hub, key, enrolled }: Daemon, job: string, archive: Archive): Promise<number> {
  const offer = [job, "1", String(archive.bytes.length), archive.digest, digestOf(Buffer.from("manifest"))];
  const names = ["job", "attempt", "bytes", "archive", "manifest"];
  const headers = {
    "content-type": "application/octet-stream", authorization: `Bearer ${enrolled.token}`,
    ...Object.fromEntries(names.map((name, i) => [`anima-artifact-${name}`, offer[i] ?? ""])),
    "anima-signature": signatureHeader(key, { hub: enrolled.hub, deviceId: enrolled.deviceId, path: PATH, body: offer }),
  };
  const started = performance.now();
  const reply = await fetch(`${hub.origin}${PATH}`, { method: "POST", headers, body: archive.bytes });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 200) throw new BenchError(`the archive answered HTTP ${reply.status}: ${text.slice(0, 160)}`);
  return ms;
}
interface Downloaded {
  ms: number;
  /** Until the head of the answer: the hub reads and hashes the whole archive before it. */
  headMs: number;
}
async function download(hub: HubSession, job: string, archive: Archive): Promise<Downloaded> {
  const started = performance.now();
  const reply = await fetch(`${hub.origin}/builds/v1/source-artifacts/${job}/1`, { headers: { authorization: `Bearer ${hub.token}` } });
  const headMs = performance.now() - started;
  const bytes = new Uint8Array(await reply.arrayBuffer());
  const ms = performance.now() - started;
  if (reply.status !== 200) throw new BenchError(`the download answered HTTP ${reply.status}`);
  if (digestOf(bytes) !== archive.digest) throw new BenchError(`the download of ${bytes.length} bytes is not the archive that was sent`);
  return { ms, headMs };
}
export const sourceArtifacts: Command = async (root, args) => {
  const context = benchContext(root, args, 18455);
  const requests = numberOf(args, "--requests", 3);
  const megabytes = numberOf(args, "--megabytes", 200);
  const bytes = randomBytes(megabytes * MB);
  const archive = { bytes, digest: digestOf(bytes) };
  const folder = realpathSync(mkdtempSync(join(tmpdir(), "anima-bench-artifacts-")));
  const env = { ANIMA_ARTIFACTS_DIR: join(folder, "kept"), ANIMA_ARTIFACTS_QUOTA_BYTES: String(QUOTA_BYTES), ANIMA_ARTIFACTS_RESERVE_BYTES: String(RESERVE_BYTES) };
  try {
    return await eachRun(context, async (hub, run) => {
      await waitForHealth(hub);
      await settle(numberOf(args, "--settle-ms", 2000));
      const key = newDeviceKey();
      const enrolled = await enrolDevice(hub, targetOf(hub, "device-00502").deviceId, (code) => keyOffer(key, code));
      const daemon = { hub, key, enrolled };
      // The claim tells the hub that this machine takes work, without which it takes no archive of it.
      await claim(daemon);
      const uploads: number[] = [];
      const downloads: Downloaded[] = [];
      for (let i = 0; i <= requests; i++) {
        const job = finishingJob(daemon);
        const sent = await upload(daemon, job, archive);
        finish(hub, job);
        const got = await download(hub, job, archive);
        if (i === 0) continue;
        uploads.push(sent);
        downloads.push(got);
      }
      const up = summarise(uploads).median;
      const down = summarise(downloads.map((one) => one.ms)).median;
      const head = summarise(downloads.map((one) => one.headMs)).median;
      const both = uploads.map((ms, i) => ms + (downloads[i]?.ms ?? 0));
      record({
        metric: "g9-source-artifact", commit: context.commit, unit: "ms",
        clock: {
          start: `performance.now() just before fetch() of POST ${PATH}, and of the GET of the same archive`,
          stop: "the whole response body is read, in the harness (bun) on loopback",
          where: "client side, loopback; a sample is one upload and one download, each of a new build",
        },
        samples: both,
        counts: { run, fleet: context.fleet, megabytes, transfers: requests, upload_p50_ms: up, download_p50_ms: down, download_head_p50_ms: head },
        notes: ["one transfer each way goes first and is not counted", "each download is compared with the archive by its SHA-256, outside the time"],
      });
      console.log(`METRIC Artifact.transfer.p50 ${summarise(both).median.toFixed(1)} ms`);
      console.log(`METRIC Artifact.upload.p50 ${up.toFixed(1)} ms`);
      console.log(`METRIC Artifact.download.p50 ${down.toFixed(1)} ms`);
      console.log(`METRIC Artifact.download.head.p50 ${head.toFixed(1)} ms`);
    }, env);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
};

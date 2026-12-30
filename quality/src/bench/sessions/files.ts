// S16: a folder of 5,000 names and a file of 100 MB each way over the files tunnel, and the same with OpenSSH `sftp` straight to the
// same stand-in, which is the device's own time (its connection is taken out).
import { randomBytes } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { benchContext, BenchError, settle } from "../hub/runs.ts";
import { pinned } from "../processes.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { FilesLink } from "./files-link.ts";
import type { StandIn } from "./sshd.ts";
import { eachStandIn } from "./stand-in.ts";
import { endSession, holdSession } from "./terminal-open.ts";

const MB = 1_000_000;

/** What is on the device: a folder of `names` files and one large file. */
interface Disk {
  folder: string;
  names: number;
  file: string;
  bytes: Buffer;
  uploads: string;
}
interface Times {
  list: number[];
  download: number[];
  upload: number[];
}
const noTimes = (): Times => ({ list: [], download: [], upload: [] });

function fillDisk(root: string, names: number, megabytes: number): Disk {
  const disk = { folder: join(root, "folder"), names, file: join(root, "large.bin"), bytes: randomBytes(megabytes * MB), uploads: join(root, "uploads") };
  mkdirSync(disk.folder, { recursive: true });
  mkdirSync(disk.uploads);
  for (let i = 0; i < names; i++) writeFileSync(join(disk.folder, `a file of the folder ${String(i).padStart(5, "0")}.txt`), "x");
  writeFileSync(disk.file, disk.bytes);
  return disk;
}
async function timed(samples: number[], work: () => Promise<void>): Promise<void> {
  const started = performance.now();
  await work();
  samples.push(performance.now() - started);
}
function sameAs(disk: Disk, got: Uint8Array): void {
  if (!disk.bytes.equals(got)) throw new BenchError(`${got.length} bytes arrived, and they are not the file of ${disk.bytes.length}`);
}
async function throughHub(link: FilesLink, disk: Disk, count: number): Promise<Times> {
  const times = noTimes();
  const file = new Blob([disk.bytes]);
  for (let i = 0; i < count; i++) {
    let names = 0;
    let frames: Uint8Array[] = [];
    await timed(times.list, async () => { names = (await link.list(disk.folder)).length; });
    if (names !== disk.names) throw new BenchError(`the folder has ${names} names, not ${disk.names}`);
    await timed(times.download, async () => { frames = await link.download(disk.file); });
    sameAs(disk, Buffer.concat(frames));
    const place = join(disk.uploads, `hub-${i}.bin`);
    await timed(times.upload, () => link.upload(place, file));
    sameAs(disk, readFileSync(place));
    rmSync(place);
  }
  return times;
}
async function sftp(standIn: StandIn, line: string): Promise<void> {
  const child = Bun.spawn(pinned(["sftp", "-q", "-b", "-", "-i", standIn.keyFile, "-P", String(standIn.port), "-o", "IdentitiesOnly=yes",
    "-o", "StrictHostKeyChecking=no", "-o", "UserKnownHostsFile=/dev/null", "-o", "LogLevel=ERROR", `${standIn.username}@${standIn.address}`]),
  { stdin: new Blob([`${line}\n`]), stdout: "ignore", stderr: "pipe" });
  if (await child.exited !== 0) throw new BenchError(`sftp: ${(await new Response(child.stderr).text()).slice(0, 300)}`);
}
/** The median time of each action with `sftp`, less that of an `sftp` that only connects. */
async function alone(standIn: StandIn, disk: Disk, count: number): Promise<Record<keyof Times, number>> {
  const connect: number[] = [];
  const times = noTimes();
  const copy = join(disk.uploads, "alone.bin");
  for (let i = 0; i < count; i++) {
    await timed(connect, () => sftp(standIn, "pwd"));
    await timed(times.list, () => sftp(standIn, `ls -ln ${disk.folder}`));
    await timed(times.download, () => sftp(standIn, `get ${disk.file} ${copy}`));
    await timed(times.upload, () => sftp(standIn, `put ${disk.file} ${copy}`));
    rmSync(copy);
  }
  const over = (samples: number[]): number => summarise(samples).median - summarise(connect).median;
  return { list: over(times.list), download: over(times.download), upload: over(times.upload) };
}
export const filesTunnel: Command = async (root, args) => {
  const context = benchContext(root, args, 18484);
  const names = numberOf(args, "--names", 5000);
  const megabytes = numberOf(args, "--megabytes", 100);
  const requests = numberOf(args, "--requests", 3);
  return eachStandIn(context, args, async ({ hub, standIn, deviceId }, run) => {
    const disk = fillDisk(join(hub.folder, "device"), names, megabytes);
    await settle(numberOf(args, "--settle-ms", 2000));
    const device = await alone(standIn, disk, requests);
    const session = await holdSession(hub, deviceId);
    const opening = performance.now();
    const link = await FilesLink.open(hub, session.sessionId, context.tree);
    const openMs = performance.now() - opening;
    await throughHub(link, disk, 1);
    const times = await throughHub(link, disk, requests);
    link.close();
    session.close();
    await endSession(hub, session.sessionId);
    const [list, download, upload] = [times.list, times.download, times.upload].map((samples) => summarise(samples).median) as [number, number, number];
    record({
      metric: "s16-files", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before the request (`list`, `download` or `upload`) is sent on the /files WebSocket",
        stop: "the message `entries` is parsed, or the message `done` arrives, in the harness (bun)",
        where: "client side, loopback; the stand-in sshd with its own SFTP server is on a local address; no TLS, no client tunnel",
      },
      samples: times.download,
      counts: {
        run, fleet: context.fleet, names, megabytes, requests, open_ms: openMs, list_p50_ms: list, upload_p50_ms: upload,
        device_list_ms: device.list, device_download_ms: device.download, device_upload_ms: device.upload,
      },
      notes: ["the samples are the downloads; one action of each kind goes first and is not counted", "the upload runs the pump of the client, with its waits",
        "each transfer is compared with the file, outside the time"],
    });
    console.log(`METRIC Files.transfer.p50 ${(download + upload).toFixed(1)} ms`);
    console.log(`METRIC Files.list.p50 ${list.toFixed(2)} ms`);
    console.log(`METRIC Files.download.p50 ${download.toFixed(1)} ms`);
    console.log(`METRIC Files.upload.p50 ${upload.toFixed(1)} ms`);
    console.log(`METRIC Files.open ${openMs.toFixed(2)} ms`);
    console.log(`METRIC Files.list.device ${device.list.toFixed(2)} ms`);
    console.log(`METRIC Files.download.device ${device.download.toFixed(1)} ms`);
    console.log(`METRIC Files.upload.device ${device.upload.toFixed(1)} ms`);
  });
};

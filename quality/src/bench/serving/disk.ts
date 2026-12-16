// Physical counters around generated tokens. A cgroup read alone cannot show
// continued drive activity. A drive read alone cannot attribute it to this job.
import { readFileSync, realpathSync } from "node:fs";

export interface Disk {
  read: () => Reading;
  limitBytes: number | null;
  swapMaxBytes: number | null;
  drive: string;
}

interface Reading {
  group: number;
  drive: number;
  ram: number;
}

export interface Reads {
  decodeBytes: number;
  lateBytes: number;
  driveLateBytes: number;
  peakSampledBytes: number;
  sustained: boolean;
}

function integer(text: string): number {
  const n = Number(text);
  if (!Number.isSafeInteger(n) || n < 0) throw new Error("Invalid kernel counter");
  return n;
}

export function bytesRead(stat: string, device: string): number {
  const fields = stat.split("\n").find((line) => line.startsWith(device + " "))?.split(/\s+/u);
  if (!fields) return 0; // A new scope has no device row until the first read.
  return integer(fields.find((field) => field.startsWith("rbytes="))?.slice(7) ?? "missing");
}

export function monitor(group?: string, drive?: string, accounted?: string): Disk | undefined {
  if (!group && !drive && !accounted) return;
  if (!group || !drive || ![drive, accounted ?? drive].every((s) => /^[a-zA-Z0-9_-]+$/u.test(s))) {
    throw new Error("Need --cgroup and --drive together");
  }
  const dir = realpathSync(group);
  if (!dir.startsWith("/sys/fs/cgroup/")) throw new Error("Use an isolated server cgroup");
  const read = (path: string) => readFileSync(path, "utf8").trim();
  const cap = (file: string) => read(dir + "/" + file) === "max" ? null : integer(read(dir + "/" + file));
  const device = read("/sys/class/block/" + (accounted ?? drive) + "/dev");
  const counters = () => ({
    group: bytesRead(read(dir + "/io.stat"), device),
    drive: integer(read("/sys/class/block/" + drive + "/stat").split(/\s+/u)[2]) * 512,
    ram: integer(read(dir + "/memory.current")),
  });
  counters();
  return { read: counters, limitBytes: cap("memory.max"), swapMaxBytes: cap("memory.swap.max"), drive };
}

export interface Point extends Reading { clock: number }

export function physical(points: Point[]): Reads | null {
  if (points.length < 4) return null;
  const first = points[0];
  const last = points[points.length - 1];
  if (last.clock <= first.clock) return null;
  const middle = points.find((p) => p.clock >= (first.clock + last.clock) / 2);
  if (!middle || middle.clock >= last.clock) return null;
  const decodeBytes = last.group - first.group;
  const lateBytes = last.group - middle.group;
  const driveLateBytes = last.drive - middle.drive;
  if (points.some((p, i) => i > 0 && (p.group < points[i - 1].group || p.drive < points[i - 1].drive))) return null;
  const sustained = lateBytes > 0 && driveLateBytes > 0 && middle.group > first.group && middle.drive > first.drive;
  return { decodeBytes, lateBytes, driveLateBytes, sustained, peakSampledBytes: Math.max(...points.map((p) => p.ram)) };
}

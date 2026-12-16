// Read only this pilot's private cgroup and charge its CUDA processes on a single card.
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { cpus } from "node:os";
import { readFileSync } from "node:fs";
import { promisify } from "node:util";

const command = promisify(execFile);
const MiB = 1024 * 1024;

function number(word: string | undefined) {
  if (!word || !/^\d+$/u.test(word) || !Number.isSafeInteger(Number(word))) throw new Error("Invalid device counter");
  return Number(word);
}

async function smi(query: string) {
  const result = await command("/usr/bin/nvidia-smi", ["--query-" + query, "--format=csv,noheader,nounits"],
    { timeout: 5000, env: { LC_ALL: "C" } });
  return result.stdout.trim().split("\n").filter(Boolean).map((row) => row.split(",").map((x) => x.trim()));
}

export async function machine() {
  if (process.platform !== "linux" || process.arch !== "x64") throw new Error("Linux x86-64 only");
  const rows = await smi("gpu=name,compute_cap,driver_version,memory.total,memory.free,uuid");
  if (rows.length !== 1) throw new Error("Pilot requires one CUDA device");
  const [name, cap, driver, total, free, id] = rows[0];
  if (!name || !driver || !id || !/^8\.[0-9]$/u.test(cap)) throw new Error("Expected an Ampere or Ada CUDA device");
  const cpu = cpus();
  const fingerprint = createHash("sha256").update([id, cpu[0]?.model, cpu.length].join("-")).digest("hex").slice(0, 16);
  return { device: [name, cap, driver, total, fingerprint].join("/"), free: number(free) };
}

export function budget(free: number, requested: number) {
  const gpuMiB = requested || Math.floor((free - 2048) / 256) * 256;
  if (gpuMiB < 8192 || gpuMiB > free - 1024) throw new Error("Insufficient GPU headroom for requested budget");
  return { gpuMiB, margin: Math.max(2048, free - gpuMiB + 256) };
}

export function charged(rows: string[][], members: Set<number>) {
  let sum = 0;
  for (const [pid, size] of rows) {
    if (members.has(number(pid))) sum += number(size);
  }
  return sum;
}

export function enforce(used: number, cap: number, free: number) {
  if (used > cap || free < 512) throw new Error("CUDA budget or free memory guard exceeded");
}

export function scope(pid: number, unit: string, hostMiB: number) {
  const name = readFileSync("/proc/" + String(pid) + "/cgroup", "utf8").trim();
  if (!name.startsWith("0::/") || !name.endsWith("/" + unit) || name.includes("..")) return null;
  const dir = "/sys/fs/cgroup" + name.slice(3) + "/";
  const read = (file: string) => readFileSync(dir + file, "utf8").trim();
  if (number(read("memory.max")) !== hostMiB * MiB || read("memory.swap.max") !== "0") {
    throw new Error("Worker lacks its host memory limit");
  }
  const members = () => new Set(read("cgroup.procs").split("\n").map(number));
  const peak = { peakGpuMiB: 0, peakHostMiB: 0 };
  async function sample(cap: number) {
    const [rows, cards] = await Promise.all([smi("compute-apps=pid,used_memory"), smi("gpu=memory.free")]);
    const used = charged(rows, members());
    peak.peakGpuMiB = Math.max(peak.peakGpuMiB, used);
    peak.peakHostMiB = Math.ceil(number(read("memory.peak")) / MiB);
    enforce(used, cap, number(cards[0]?.[0]));
    if (peak.peakHostMiB > hostMiB || !members().has(pid)) throw new Error("Worker left its budget");
    return used;
  }
  return { members, sample, peak };
}

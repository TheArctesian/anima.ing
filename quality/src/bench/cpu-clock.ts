// The processor time of one process in fine steps, for work that is too small for `ps`: macOS counts it in ticks of its clock.
import { dlopen, FFIType, ptr } from "bun:ffi";
import { processorMs } from "./processes.ts";

/** The first form of `rusage_info` (sys/resource.h): the user time at byte 16 and the system time at byte 24. */
const RUSAGE_INFO_V0 = 0;
const USER_AT = 16;
const SYSTEM_AT = 24;

interface MacUsage {
  usageOf: (pid: number) => Buffer;
  /** Of one tick. */
  toMs: number;
}

function macUsage(): MacUsage {
  const { symbols } = dlopen("/usr/lib/libSystem.B.dylib", {
    proc_pid_rusage: { args: [FFIType.i32, FFIType.i32, FFIType.ptr], returns: FFIType.i32 },
    mach_timebase_info: { args: [FFIType.ptr], returns: FFIType.i32 },
  });
  const base = new Uint32Array(2);
  symbols.mach_timebase_info(ptr(base));
  const [numerator = 1, denominator = 1] = base;
  const usageOf = (pid: number): Buffer => {
    const usage = Buffer.alloc(512);
    if (symbols.proc_pid_rusage(pid, RUSAGE_INFO_V0, ptr(usage)) !== 0) throw new Error(`bench: no usage for process ${pid}`);
    return usage;
  };
  return { usageOf, toMs: numerator / denominator / 1e6 };
}

const mac = process.platform === "darwin" ? macUsage() : undefined;

/** The `rusage_info` of a process, on macOS only. */
export function usageOf(pid: number): Buffer {
  if (mac === undefined) throw new Error("bench: only macOS has rusage_info");
  return mac.usageOf(pid);
}

/** The user and system time of a process until now, in ms. Linux gives the steps of `ps`, which are a second. */
export function fineProcessorMs(pid: number): number {
  if (mac === undefined) return processorMs([pid]);
  const usage = mac.usageOf(pid);
  return Number(usage.readBigUInt64LE(USER_AT) + usage.readBigUInt64LE(SYSTEM_AT)) * mac.toMs;
}

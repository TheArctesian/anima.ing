import type { Capacity } from '../records';

const MIB = 2 ** 20;
const GIB = 2 ** 30;
/** The memory limits a workspace can start with, the smallest first. */
export const MEMORY_CHOICES: readonly number[] = [256 * MIB, 512 * MIB, GIB, 2 * GIB, 4 * GIB, 8 * GIB];
const SMALLEST = 256 * MIB;
/** What a workspace starts with, unless the node has less free. */
const USUAL = GIB;

/** The memory limit to start with: the usual one, or the largest that `capacity` has free; the smallest when none fits. */
export function fittingMemory(capacity: Capacity | null): number {
  if (capacity === null) return USUAL;
  return MEMORY_CHOICES.findLast((bytes) => bytes <= USUAL && bytes <= capacity.memoryBytes) ?? SMALLEST;
}

/** The start of a workspace set up from the phone: the usual limits, with less memory on a node that has less. */
export function phoneStart(capacity: Capacity | null, generation: number) {
  return { kind: 'start' as const, generation, memory_bytes: fittingMemory(capacity), cpu_millis: 500, tasks: 256 };
}

/** A size in the unit a person reads: whole MiB, or GiB with one decimal where it needs one. A free size never rounds up. */
export function memoryWords(bytes: number): string {
  if (bytes < GIB) return `${String(Math.floor(bytes / MIB))} MiB`;
  return `${String(Math.floor((bytes / GIB) * 10) / 10)} GiB`;
}

/** Why the phone's start does not fit the node. */
export function phoneRefusal(capacity: Capacity | null, needed: number): string {
  return memoryShortage(capacity, needed) ?? 'This node needs more free capacity to start Code.';
}

/** How much memory is free against what `needed` asks; `null` when it fits or the node does not say. */
export function memoryShortage(capacity: Capacity | null, needed: number): string | null {
  if (capacity === null || needed <= capacity.memoryBytes) return null;
  const free = `This computer has ${memoryWords(capacity.memoryBytes)} of memory free for workspaces`;
  return capacity.memoryBytes < SMALLEST
    ? `${free}; the smallest workspace needs ${memoryWords(SMALLEST)}. Stop a workspace or an application on it, or choose another Anima OS computer.`
    : `${free}; this limit needs ${memoryWords(needed)}. Choose a lower limit.`;
}

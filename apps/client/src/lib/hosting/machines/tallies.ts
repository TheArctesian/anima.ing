import type { Container } from '$lib/containers/api';
import type { ModelCopy } from '$lib/model-copies/api';
import { agoText } from '$lib/sources/health';
import type { Bar, BarReadings } from '$lib/metrics/bars/bars';

/** HSE-017: one number of a row of Machines, or why it is not known. */
export type Tally = { readonly kind: 'reading' } | { readonly kind: 'counted'; readonly count: number } | { readonly kind: 'unknown'; readonly reason: string };

/** The numbers of one machine: its applications, its model copies and its volumes. */
export interface Tallies {
  readonly applications: Tally;
  readonly models: Tally;
  readonly volumes: Tally;
}

export const READING: Tally = { kind: 'reading' };

/** The reason for the numbers that the hub reads through SSH on a machine that is down. */
export const OFFLINE: Tally = { kind: 'unknown', reason: 'The machine is offline, so the hub cannot read it.' };

/** The applications of a machine as Applications lists them: each Compose project is one, and each container with no project is one. */
export function applicationCount(containers: readonly Pick<Container, 'composeProject'>[]): number {
  const projects = new Set<string>();
  let alone = 0;
  for (const container of containers) {
    if (container.composeProject === null) alone += 1;
    else projects.add(container.composeProject);
  }
  return projects.size + alone;
}

/** The number of model copies of each machine, by its identifier. */
export function modelCounts(copies: readonly Pick<ModelCopy, 'place'>[]): ReadonlyMap<string, number> {
  const counts = new Map<string, number>();
  for (const copy of copies) counts.set(copy.place.id, (counts.get(copy.place.id) ?? 0) + 1);
  return counts;
}

/** The words of a number in its cell: the number, Reading while the hub reads, or Not read. */
export function tallyText(tally: Tally): string {
  if (tally.kind === 'counted') return String(tally.count);
  return tally.kind === 'reading' ? 'Reading' : 'Not read';
}

/** The meters of the list, as the Devices list has them: processor, memory and disk, and VRAM when a machine has a GPU with its own memory. */
export function meterSlots(readings: readonly (BarReadings | null | undefined)[]): readonly Bar['key'][] {
  const vram = readings.some((reading) => reading?.vramGpu?.hasVram === true && reading.vramPercent !== null);
  return vram ? ['cpu', 'memory', 'disk', 'vram'] : ['cpu', 'memory', 'disk'];
}

/** The age of the last reading of a machine, against the time the list loaded. */
export function readText(readings: BarReadings | null | undefined, now: number | null): string {
  if (readings?.at === undefined || now === null) return 'No reading';
  return agoText(readings.at, new Date(now));
}

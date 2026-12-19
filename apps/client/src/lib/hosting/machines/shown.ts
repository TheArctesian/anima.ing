import type { Machine } from '../api';
import { byGreatest, matches, type Choice, type Pill } from '../toolbar/toolbar';

/** HSE-021: all machines, or the machines that are not up. */
export type MachineShow = 'all' | 'needs-you' | 'readable';

export type MachineSort = 'name' | 'processor' | 'memory';

export const MACHINE_SORTS: readonly Choice<MachineSort>[] = [
  { value: 'name', label: 'Name' },
  { value: 'processor', label: 'Processor' },
  { value: 'memory', label: 'Memory' },
];

export function machinePills(machines: readonly Machine[], needsAttention: (machine: Machine) => boolean, readable: (machine: Machine) => boolean): readonly Pill<MachineShow>[] {
  return [
    { value: 'all', label: 'All', count: machines.length },
    { value: 'needs-you', label: 'Needs you', count: machines.filter(needsAttention).length },
    { value: 'readable', label: 'Docker readable', count: machines.filter(readable).length },
  ];
}

/** Keep names that differ only in case distinguishable even when a filter hides a peer. */
export function repeatedNames(machines: readonly Machine[]): ReadonlySet<string> {
  const seen = new Set<string>();
  const repeated = new Set<string>();
  for (const machine of machines) {
    const name = machine.name.toLowerCase();
    if (seen.has(name)) repeated.add(name);
    seen.add(name);
  }
  return repeated;
}

const DEVICE_ID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/u;

/** The machines that the search and the pill keep, by name, or the busiest processor or memory first. */
export function shownMachines(machines: readonly Machine[], narrowing: { readonly search: string; readonly show: MachineShow; readonly sort: MachineSort }, needsAttention: (machine: Machine) => boolean, readable: (machine: Machine) => boolean): readonly Machine[] {
  const query = narrowing.search.trim().toLowerCase();
  const found = DEVICE_ID.test(query)
    ? machines.filter((machine) => machine.id.toLowerCase() === query)
    : machines.filter((machine) => matches(query, machine.name));
  const kept = narrowing.show === 'all' ? found : found.filter(narrowing.show === 'readable' ? readable : needsAttention);
  if (narrowing.sort === 'name') return kept.toSorted((a, b) => a.name.localeCompare(b.name));
  const key = narrowing.sort === 'processor' ? 'cpuPercent' : 'memoryPercent';
  return byGreatest(kept, (machine) => machine.readings?.[key] ?? null, (machine) => machine.name);
}

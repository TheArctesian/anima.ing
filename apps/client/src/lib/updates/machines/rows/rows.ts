import type { Machine } from '../api';
import { stateLine } from '../words';

/** One actionable row of the list of machines (U7 of daemon-and-hub-update-plan.md). */
export interface MachineRow {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  /** The state in words, with the cause for "Rolled back" and "Refused" (K8 Section 8.4). */
  readonly state: string;
  readonly held: boolean;
  /** The label of the hold button, or null when the machine takes no part in rollouts. */
  readonly holdLabel: 'Hold' | 'Release hold' | null;
  readonly canTryAgain: boolean;
}

/** A daemon built with no release version says so; it is never shown as 0.1.0 (ROL-051). */
export function versionOf(machine: Pick<Machine, 'daemonVersion' | 'daemonBuild'>): string {
  if (machine.daemonVersion != null) return machine.daemonVersion;
  return machine.daemonBuild?.versionKnown === false ? 'Unknown version' : 'Version not known';
}

/** One row for each device whose `update` is not null, by name. */
export function machineRows(machines: readonly Machine[]): readonly MachineRow[] {
  return machines
    .flatMap((machine) => {
      const update = machine.update;
      if (update == null) return [];
      return [
        {
          id: machine.id,
          name: machine.name,
          version: versionOf(machine),
          state: stateLine(update.state, update.cause),
          held: update.held,
          holdLabel: update.state === 'UPDATED_WITH_ANIMA_OS' ? null : update.held ? ('Release hold' as const) : ('Hold' as const),
          canTryAgain: update.state === 'ROLLED_BACK' || update.state === 'REFUSED',
        },
      ];
    })
    .sort((a, b) => a.name.localeCompare(b.name));
}

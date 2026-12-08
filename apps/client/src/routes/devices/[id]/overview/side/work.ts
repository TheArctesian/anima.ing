import type { MachineWork } from '$lib/devices/work/api';

/** USE-008: the Device page says that the daemon takes work from the hub. */
export const TAKES_WORK = 'The daemon of this machine takes work from the hub: builds, models and other jobs.';

export const EXCLUDED_HINT = 'Work that names no machine goes to other machines.';

/** One line under the switch: what the machine does with work now. */
export interface WorkLine {
  readonly text: string;
  /** The command to give at the machine, shown as code after the text. */
  readonly command: string | null;
}

/** The machine wins over the hub: the hub can never set a machine on that is off there (USE-004). */
export function workLine(work: MachineWork | null, now: Date, time: (at: Date) => string): WorkLine {
  if (work === null) return { text: 'This machine has not asked the hub for work yet.', command: null };
  if (!work.onAtMachine) return { text: 'Off at the machine. Only the machine can turn it on:', command: 'anima-daemon work on' };
  if (!work.onInHub) return { text: 'Off in the hub. The hub gives it no work.', command: null };
  const until = work.heldOffUntil == null ? null : new Date(work.heldOffUntil);
  if (until !== null && until > now) return { text: `The hub holds it off after failed work until ${time(until)}.`, command: null };
  return { text: 'On. The hub gives it work.', command: null };
}

/** The hub can exclude only a machine whose work state it holds (ROU-006). */
export function canExclude(work: MachineWork | null): boolean {
  return work !== null;
}

export function clockTime(at: Date): string {
  return at.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
}

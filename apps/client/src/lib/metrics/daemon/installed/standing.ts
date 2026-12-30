import type { StateTone } from '$lib/builds/view/card/progress';
import { describeDaemonProblem, leavesNoDaemon, type DaemonShellProblem, type OlderDaemon } from '$lib/desktop/daemon/shell';
import { timeText } from '$lib/link/devices';
import type { DaemonInstall } from '../install.svelte';

/** What the card says of an enrolled daemon (MET-018, MET-024). */
export interface Standing {
  /** `null` while the hub's answer is not known. */
  readonly chip: { readonly word: string; readonly tone: StateTone } | null;
  /** What stands in place of the description; `null` when the daemon is at work. */
  readonly line: string | null;
  readonly metrics: { readonly value: string; readonly detail: string } | null;
}

type Known = Pick<DaemonInstall, 'status' | 'statusError' | 'revoked' | 'waiting'>;

export function standing(install: Known, older: OlderDaemon | null | undefined): Standing {
  const { status } = install;
  if (status === null) {
    return { chip: null, line: install.statusError === null ? 'Reading daemon state.' : 'Could not read daemon state.', metrics: null };
  }
  if (install.revoked) {
    return {
      chip: { word: 'Revoked', tone: 'stopped' },
      line: 'Daemon revoked. Metrics stay stale until it enrols again or you change the source.',
      metrics: null,
    };
  }
  if (install.waiting) {
    return { chip: { word: 'Starting', tone: 'active' }, line: null, metrics: { value: 'Starting', detail: 'Waiting for the first readings…' } };
  }
  if (!status.metricsStale) {
    return { chip: { word: 'Running', tone: 'done' }, line: null, metrics: { value: 'Current', detail: 'Sent every 10 seconds' } };
  }
  return {
    // Only the app that ran the update knows that no daemon runs; else the computer can be off or away.
    chip: leavesNoDaemon(older) ? { word: 'Stopped', tone: 'failed' } : { word: 'No metrics', tone: 'waiting' },
    line: null,
    metrics: { value: 'Stale', detail: status.lastAt === null ? 'No readings for 30 seconds' : `Since ${timeText(status.lastAt)}` },
  };
}

/** Why the update of this start left the daemon older than the app (HMD-055). */
export function olderLine(older: OlderDaemon): string {
  if (older.why === 'not_sealed') {
    return `Not updated to ${older.app}: the signature of this app does not verify. Install the app again.`;
  }
  return `Not updated to ${older.app}. ${describeDaemonProblem(older.why as DaemonShellProblem)}`;
}

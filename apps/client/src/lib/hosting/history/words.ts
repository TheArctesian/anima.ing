import type { WorkEntry } from './api';

const KINDS: Record<WorkEntry['kind'], string> = { BACK: 'Back to earlier images', INSTALL: 'Install', UPDATE: 'Update', REMOVE: 'Remove' };
const STATES: Record<WorkEntry['state'], string> = {
  QUEUED: 'Queued',
  CLAIMED: 'Started',
  PREPARING: 'Started',
  RUNNING: 'Running',
  FINISHING: 'Running',
  DONE: 'Done',
  FAILED: 'Failed',
  STOPPED: 'Stopped',
};

export type Tone = 'good' | 'bad' | 'neutral';

export interface WorkLine {
  readonly id: string;
  readonly what: string;
  readonly result: string;
  readonly tone: Tone;
  /** The fixed code of the machine; never a line of the log (CR-14, LOG-007). */
  readonly reason: string | null;
  readonly at: string;
  readonly by: string;
}

/** HOST-036: one line of the history: what, the result, the time it ended (or was queued) and the person who queued it. */
export function workLine(item: WorkEntry, format: (iso: string) => string): WorkLine {
  const tone: Tone = item.state === 'DONE' ? 'good' : item.state === 'FAILED' ? 'bad' : 'neutral';
  return {
    id: item.id,
    what: KINDS[item.kind],
    result: STATES[item.state],
    tone,
    reason: item.reason ?? null,
    at: format(item.endedAt ?? item.queuedAt),
    by: item.actorName,
  };
}

export function shortTime(iso: string): string {
  return new Date(iso).toLocaleString(undefined, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
}

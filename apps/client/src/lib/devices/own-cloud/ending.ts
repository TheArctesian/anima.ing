import type { CloudServerEndInput } from '$lib/hub/generated/graphql';
import type { Server } from './api';

/** One choice of when the hub deletes a server by itself. */
export interface Ending {
  readonly key: string;
  readonly words: string;
  readonly input: CloudServerEndInput;
}

const after = (hours: number, words: string): Ending => ({ key: `after-${String(hours)}`, words: `After ${words}`, input: { deleteAfterHours: hours, idleMinutes: null } });
const idle = (hours: number, words: string): Ending => ({ key: `idle-${String(hours)}`, words: `When idle for ${words}`, input: { deleteAfterHours: null, idleMinutes: hours * 60 } });

export const KEEP: Ending = { key: 'keep', words: 'Never', input: { deleteAfterHours: null, idleMinutes: null } };

export const ENDINGS: readonly Ending[] = [
  KEEP, after(1, '1 hour'), after(8, '8 hours'), after(24, '1 day'), after(168, '7 days'), after(720, '30 days'),
  idle(1, '1 hour'), idle(8, '8 hours'), idle(24, '1 day'), idle(72, '3 days'),
];

export const isIdle = (ending: Ending): boolean => ending.input.idleMinutes != null;

export const IDLE_RULE = 'Idle is under 5 percent of the processor with no session, job or agent. A server that only waits for visitors is idle too.';

function duration(minutes: number): string {
  const count = (value: number, unit: string) => `${String(value)} ${unit}${value === 1 ? '' : 's'}`;
  if (minutes % 1440 === 0) return count(minutes / 1440, 'day');
  return minutes % 60 === 0 ? count(minutes / 60, 'hour') : count(minutes, 'minute');
}

/** When the server goes by itself, in the person's own time; null when it stays. */
export function endOf(server: Pick<Server, 'deleteAt' | 'idleMinutes'>): string | null {
  const parts: string[] = [];
  if (server.deleteAt != null) parts.push(`on ${new Date(server.deleteAt).toLocaleString('en-GB', { dateStyle: 'medium', timeStyle: 'short' })}`);
  if (server.idleMinutes != null) parts.push(`when idle for ${duration(server.idleMinutes)}`);
  return parts.length === 0 ? null : `Anima deletes it ${parts.join(' or ')}`;
}

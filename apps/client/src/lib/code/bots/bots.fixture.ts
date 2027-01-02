/** A bot and a trigger as the hub sends them, for the tests of the screens of bots; each test changes what it reads. */
import type { Bot, BotTrigger } from './api';

export const NOW = new Date('2026-12-08T08:00:00Z');
export const ZONE = 'UTC';
export const NODES: ReadonlyMap<string, string> = new Map([['dev-1', 'studio-mac']]);

export function aBot(change: Partial<Bot> = {}): Bot {
  return {
    id: 'bot-1', name: 'triage', handle: '@anima-triage', program: 'claude_code', hubAccount: null, localModel: null, projectId: 'p1', repositoryId: 'r1',
    instructions: 'Read the new issues and label them.', events: ['MENTION'], workers: 2, workerCaution: 16,
    state: 'ACTIVE', reason: null, reasonUntil: null, nextAt: '2026-12-08T09:00:00Z', upcoming: ['2026-12-08T09:00:00Z', '2026-12-09T09:00:00Z'],
    activeRun: null, activeWorkers: 0, skippedWhilePaused: 0, pauseCause: null, pauseReason: null, hubLoadWarning: false, revision: 3,
    createdAt: '2026-12-01T08:00:00Z', changedAt: '2026-12-01T08:00:00Z',
    place: { anyDevice: false, deviceId: 'dev-1', folder: '/w/anima' },
    schedule: { time: '09:00', days: ['MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY'], everyHours: null, timeZone: 'UTC' },
    askers: [{ account: '1001', login: 'octo' }],
    terms: { confirmedAt: '2026-12-01T08:00:00Z', revision: 3, program: 'claude_code', place: { anyDevice: false, deviceId: 'dev-1', folder: '/w/anima' } },
    ...change,
  };
}

export function aTrigger(change: Partial<BotTrigger> = {}): BotTrigger {
  return {
    id: 'tr-1', bot: 'bot-1', kind: 'MENTION', reference: 'acme/web#12', repositoryId: 'r1', author: '1001', authorLogin: 'octo',
    at: '2026-12-08T07:30:00Z', outcome: 'STARTED', reason: null, thread: 'th-1',
    ...change,
  };
}

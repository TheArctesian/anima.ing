import { expect, it } from 'vitest';
import { allowed, afterEnd, HELD_BY_OFF_LINE, nextStepLine, stepViews, stoppedLine, summaryLine } from '../rollout/rollout';
import { machine, NOW, rollout } from './machines.fixture';

const at = (iso: string) => new Date(iso);
const ON = { automatically: 'MACHINES_AND_HUB' as const, window: null };
const machines = [machine('a', 'alpha', 'UP_TO_DATE'), machine('b', 'bravo', 'WAITING_FOR_STEP'), machine('c', 'charlie', 'NOT_CONNECTED')];

it('ROL-023: the steps are in order, each machine has its name and the words of its state', () => {
  const views = stepViews(rollout(), machines);
  expect(views.map((step) => [step.number, step.status])).toEqual([[1, 'Passed its check'], [2, 'Not started']]);
  expect(views[1]?.machines).toEqual([
    { id: 'b', name: 'bravo', state: 'Waiting for its step' },
    { id: 'c', name: 'charlie', state: 'Waiting: not connected' },
  ]);
});

it('ROL-026: the next step starts 10 minutes after a good step, and the line gives the time left', () => {
  expect(nextStepLine(rollout(), at('2026-12-18T09:08:00Z'), ON)).toBe('The next step starts in 7 minutes.');
  expect(nextStepLine(rollout(), at('2026-12-18T09:15:00Z'), ON)).toBe('The next step starts now.');
});

it('ROL-047: an automatic rollout waits 1 hour after its first step', () => {
  expect(nextStepLine(rollout({ automatic: true }), at('2026-12-18T09:08:00Z'), ON)).toBe('The next step starts in 57 minutes.');
  const later = rollout({
    automatic: true,
    steps: [
      { devices: ['a'], startedAt: 'x', goodAt: '2026-12-18T08:00:00Z' },
      { devices: ['b'], startedAt: '2026-12-18T09:00:00Z', goodAt: '2026-12-18T09:05:00Z' },
      { devices: ['c'], startedAt: null, goodAt: null },
    ],
  });
  expect(nextStepLine(later, at('2026-12-18T09:08:00Z'), ON)).toBe('The next step starts in 7 minutes.');
});

it('ROL-048: an automatic rollout outside its window waits for the window; a person\'s rollout does not', () => {
  const window = { days: ['MON' as const], start: '02:00', hours: 4, timeZone: 'UTC' };
  const setting = { ...ON, window };
  expect(nextStepLine(rollout({ automatic: true }), at('2026-12-18T10:00:00Z'), setting)).toBe('The next step waits for the window of automatic updates.');
  expect(nextStepLine(rollout({ automatic: false }), at('2026-12-18T10:00:00Z'), setting)).toBe('The next step starts now.');
});

it('OD-W74: "Off" holds the next step of an automatic rollout, in the window or not, and never the rollout of a person', () => {
  const off = { automatically: 'OFF' as const, window: null };
  const later = at('2026-12-18T10:30:00Z');
  expect(nextStepLine(rollout({ automatic: true }), later, off)).toBe(HELD_BY_OFF_LINE);
  expect(nextStepLine(rollout({ automatic: true }), later, { ...off, window: { days: ['FRI' as const], start: '09:00', hours: 4, timeZone: 'UTC' } })).toBe(HELD_BY_OFF_LINE);
  expect(nextStepLine(rollout({ automatic: false }), later, off)).toBe('The next step starts now.');
  expect(nextStepLine(rollout({ automatic: true, state: 'PAUSED' }), later, off)).toBe('Paused. The next step starts after Continue.');
  expect(nextStepLine(rollout({ automatic: true }), later, { ...off, automatically: 'MACHINES' })).toBe('The next step starts now.');
});

it('ROL-026: while the step before has not passed its check, the line says so; a paused rollout waits for Continue', () => {
  const running = rollout({ steps: [{ devices: ['a'], startedAt: 'x', goodAt: null }, { devices: ['b'], startedAt: null, goodAt: null }] });
  expect(nextStepLine(running, NOW, ON)).toBe('The next step starts after the step before it passes its check.');
  expect(nextStepLine(rollout({ state: 'PAUSED' }), NOW, ON)).toBe('Paused. The next step starts after Continue.');
  expect(nextStepLine(rollout({ state: 'FINISHED' }), NOW, ON)).toBeNull();
});

it('ROL-027: a rollout that stopped for a machine says which machine and why, and offers Continue, Stop and Roll back', () => {
  const stopped = rollout({ state: 'STOPPED', stoppedFor: 'b' });
  const list = [machine('b', 'bravo', 'ROLLED_BACK', { cause: 'NO_CHECK' })];
  expect(stoppedLine(stopped, list)).toBe('The rollout stopped for bravo. Rolled back: the new version passed no check in 3 minutes.');
  expect(stoppedLine(rollout(), list)).toBeNull();
  expect(allowed(stopped)).toEqual({ pause: false, continues: true, stop: true, rollBack: true });
  expect(allowed(rollout({ state: 'STOPPED', stoppedFor: null }))).toEqual({ pause: false, continues: false, stop: false, rollBack: true });
  expect(allowed(rollout())).toEqual({ pause: true, continues: false, stop: true, rollBack: true });
  expect(allowed(rollout({ state: 'PAUSED' })).continues).toBe(true);
});

it('ROL-039: after the end one line says how many machines wait', () => {
  expect(summaryLine(rollout({ state: 'FINISHED' }), [machine('c', 'c', 'NOT_CONNECTED'), machine('d', 'd', 'NOT_CONNECTED'), machine('a', 'a', 'UP_TO_DATE')])).toBe('Done. 2 machines wait.');
  expect(summaryLine(rollout({ state: 'FINISHED' }), [machine('c', 'c', 'NOT_CONNECTED')])).toBe('Done. 1 machine waits.');
  expect(summaryLine(rollout({ state: 'FINISHED' }), [machine('a', 'a', 'UP_TO_DATE')])).toBe('Done. 0.2.5 is on each machine that took part.');
});

it('ROL-039: a rollout that the hub no longer returns ends as Done, unless the last answer already said how it ended', () => {
  expect(afterEnd(rollout({ state: 'RUNNING' })).state).toBe('FINISHED');
  expect(afterEnd(rollout({ state: 'ROLLED_BACK' })).state).toBe('ROLLED_BACK');
});

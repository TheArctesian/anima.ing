import { expect, it } from 'vitest';
import type { BotReason } from '$lib/hub/generated/graphql';
import { aBot, NODES, NOW, ZONE } from './bots.fixture';
import { botOrder, botRow } from './row';
import { reasonWords } from './words';

const FACTS = { now: NOW, zone: ZONE, nodes: NODES };

it('THR-278: a working bot shows the count of its workers and says so on its second line', () => {
  const row = botRow(aBot({ activeRun: 'th-9', activeWorkers: 2 }), FACTS);
  expect(row.end).toEqual({ kind: 'working', count: 2 });
  expect(row.line).toBe('A run with 2 workers');
  expect(row.attention).toBe(false);
  expect(row.quiet).toBe(false);
});

it('THR-278: an idle bot shows its next time, today as a clock and another day with the day', () => {
  expect(botRow(aBot(), FACTS)).toMatchObject({ end: { kind: 'time', text: '09:00' }, line: 'Next run 09:00 on studio-mac', quiet: true });
  expect(botRow(aBot({ nextAt: '2026-12-09T09:00:00Z' }), FACTS).end).toEqual({ kind: 'time', text: 'Wed 09:00' });
});

it('THR-284: a waiting or broken bot draws the eye and gives its reason', () => {
  const waiting = botRow(aBot({ state: 'WAITING', reason: 'TERMS_NOT_CONFIRMED', terms: null }), FACTS);
  expect(waiting).toMatchObject({ end: { kind: 'state', text: 'Waits' }, line: 'Waits for your confirmation', attention: true });
  const broken = botRow(aBot({ state: 'BROKEN', reason: 'NOT_SIGNED_IN' }), FACTS);
  expect(broken.line).toBe('The program is not signed in on studio-mac');
});

it('THR-279: a paused bot counts the triggers that it skipped; with none, its line says what it starts on, not Paused again', () => {
  expect(botRow(aBot({ state: 'PAUSED', skippedWhilePaused: 3 }), FACTS)).toMatchObject({ end: { text: 'Paused' }, line: '3 skipped while paused' });
  expect(botRow(aBot({ state: 'PAUSED' }), FACTS).line).toBe('Mon, Tue, Wed, Thu, Fri at 09:00 (UTC)');
});

it('a bot on the hub names the hub, and a node that is not known is "its node"', () => {
  expect(botRow(aBot({ place: { anyDevice: false, deviceId: null, folder: null } }), FACTS).line).toBe('Next run 09:00 on the hub');
  expect(botRow(aBot({ place: { anyDevice: false, deviceId: 'gone', folder: '/w' } }), FACTS).line).toBe('Next run 09:00 on its node');
});

it('THR-278: the section puts working bots first, then those that need the person, then by name', () => {
  const order = botOrder([aBot({ id: 'a', name: 'alpha' }), aBot({ id: 'b', name: 'beta', state: 'BROKEN', reason: 'WORK_OFF' }), aBot({ id: 'c', name: 'gamma', activeRun: 'th' })]);
  expect(order.map((bot) => bot.name)).toEqual(['gamma', 'beta', 'alpha']);
});

it('THR-284: the limit says when it resets, on the clock of the zone', () => {
  expect(reasonWords('LIMITED', 'the hub', new Date('2026-12-08T13:45:00Z'), 'Europe/Berlin')).toBe('Waits for the limit: resets at 14:45');
  expect(reasonWords('LIMITED', 'the hub', null, ZONE)).toBe('Waits for the limit');
});

it('R-778: a trigger whose issue or comment changed after the check is refused in fixed words', () => {
  expect(reasonWords('EDITED', 'the hub', null, ZONE)).toBe('Refused: the issue or comment changed after the check');
  expect(reasonWords('NEW_IN_A_LATER_HUB' as BotReason, 'the hub', null, ZONE)).toBe('new in a later hub');
});

it('THR-291: a bot on any device that no machine can take says so, and its place is "any device"', () => {
  const row = botRow(aBot({ state: 'WAITING', reason: 'NO_MACHINE', place: { anyDevice: true, deviceId: null, folder: null } }), FACTS);
  expect(row.line).toBe('Waiting: no machine can take the run');
  expect(row.attention).toBe(true);
  expect(botRow(aBot({ place: { anyDevice: true, deviceId: null, folder: null } }), FACTS).line).toBe('Next run 09:00 on any device');
});

it('THR-297: a bot that the hub paused draws the eye, says why and comes before the quiet ones', () => {
  const paused = aBot({ id: 'p', name: 'zeta', state: 'PAUSED', skippedWhilePaused: 2, pauseCause: 'FAILURES', pauseReason: 'TURN_FAILED' });
  expect(botRow(paused, FACTS)).toMatchObject({ end: { text: 'Paused' }, line: 'Paused after 5 failures', attention: true, quiet: false });
  expect(botOrder([aBot({ id: 'a', name: 'alpha' }), paused]).map((bot) => bot.name)).toEqual(['zeta', 'alpha']);
});

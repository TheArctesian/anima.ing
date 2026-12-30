import { expect, it } from 'vitest';
import { aBot, aTrigger, NODES, NOW, ZONE } from './bots.fixture';
import { homeOf } from './home';

const FACTS = { now: NOW, zone: ZONE, nodes: NODES };

it('THR-277: the Home sorts the triggers into In progress, Waiting and Closed', () => {
  const bot = aBot({ activeRun: 'th-1', activeWorkers: 1 });
  const home = homeOf(bot, [
    aTrigger({ id: 'run', thread: 'th-1' }),
    aTrigger({ id: 'wait', outcome: 'WAITING', reason: 'NODE_DOWN', thread: null }),
    aTrigger({ id: 'done', thread: 'th-0', at: '2026-12-07T10:00:00Z' }),
    aTrigger({ id: 'skip', kind: 'SCHEDULE', outcome: 'SKIPPED', reason: 'ACTIVE_RUN', thread: null }),
  ], FACTS);
  expect(home.inProgress.map((line) => line.id)).toEqual(['run']);
  expect(home.waiting).toEqual([{ id: 'wait', title: 'Mention acme/web#12', detail: '07:30 · studio-mac · Waits for studio-mac', thread: null }]);
  expect(home.closed.map((line) => [line.id, line.title, line.detail])).toEqual([
    ['done', 'Mention acme/web#12', 'Mon 10:00 · studio-mac · Started'],
    ['skip', 'Schedule', '07:30 · studio-mac · Skipped: the last run is still working'],
  ]);
});

it('THR-277: an active run with no trigger read yet still shows in progress', () => {
  const home = homeOf(aBot({ activeRun: 'th-5', activeWorkers: 3 }), [], FACTS);
  expect(home.inProgress).toEqual([{ id: 'th-5', title: 'The active run', detail: 'studio-mac · 3 workers', thread: 'th-5' }]);
});

it('THR-273: a bot whose terms are not confirmed asks the person first', () => {
  const home = homeOf(aBot({ state: 'WAITING', reason: 'TERMS_NOT_CONFIRMED', terms: null }), [], FACTS);
  expect(home.needsYou.map((line) => line.id)).toEqual(['terms']);
  expect(home.state).toBe('Waits · Waits for your confirmation');
});

it('THR-268: an account that is not on the list shows one time, with how often it asked, and not under Closed', () => {
  const asked = { outcome: 'REFUSED', reason: 'NOT_ON_LIST', author: '777', authorLogin: 'stranger', thread: null } as const;
  const home = homeOf(aBot(), [aTrigger({ id: 'a', ...asked }), aTrigger({ id: 'b', ...asked })], FACTS);
  expect(home.notOnList).toEqual([{ account: '777', login: 'stranger', times: 2 }]);
  expect(home.closed).toEqual([]);
});

it('THR-277: Planned lists the next times, and Starts on lists each trigger', () => {
  const home = homeOf(aBot({ events: ['MENTION', 'LABEL'] }), [], FACTS);
  expect(home.next).toBe('Next run 09:00 on studio-mac');
  expect(home.planned.map((line) => line.title)).toEqual(['09:00', 'Wed 09:00']);
  expect(home.startsOn).toHaveLength(3);
  expect(home.startsOn.slice(1)).toEqual(['A comment that names @anima-triage', 'The label anima-triage on an issue or a pull request']);
});

it('THR-297, THR-338: a bot that the hub paused needs the person, with the last reason; a pause of the person does not', () => {
  const paused = aBot({ state: 'PAUSED', nextAt: null, pauseCause: 'FAILURES', pauseReason: 'PROGRAM_FAILED' });
  expect(homeOf(paused, [], FACTS).needsYou).toEqual([{ id: 'paused', title: 'Paused after 5 failures', detail: 'Last reason: the program ended with an error · studio-mac', thread: null }]);
  const off = aBot({ state: 'PAUSED', nextAt: null, pauseCause: 'COMPUTER_OFF' });
  expect(homeOf(off, [], FACTS).needsYou.map((line) => line.title)).toEqual(['Paused: its computer was off for 7 days']);
  expect(homeOf(aBot({ state: 'PAUSED', nextAt: null }), [], FACTS).needsYou).toEqual([]);
});

it('THR-298: a time that the hub missed shows under Closed as missed', () => {
  const home = homeOf(aBot(), [aTrigger({ id: 'gone', kind: 'SCHEDULE', outcome: 'MISSED', reason: 'NOT_HANDLED', thread: null })], FACTS);
  expect(home.closed.map((line) => line.detail)).toEqual(['07:30 · studio-mac · Missed: the hub did not start it on time']);
});

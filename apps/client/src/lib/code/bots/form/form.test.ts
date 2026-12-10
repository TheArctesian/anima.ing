import { expect, it } from 'vitest';
import { aBot } from '../bots.fixture';
import { draftOf, emptyDraft, foldersFor, inputOf, nodesFor, repositoriesOf, type BotDraft } from './form';

function filled(change: Partial<BotDraft> = {}): BotDraft {
  return { ...emptyDraft('Europe/Berlin'), name: 'triage', projectId: 'p1', repositoryId: 'r1', instructions: 'Label the issues.', ...change };
}

it('THR-261: a filled form gives the input of makeBot, with the days in the order of the week', () => {
  const read = inputOf(filled({ days: ['FRIDAY', 'MONDAY'] }));
  expect(read).toEqual({ ok: true, input: {
    name: 'triage', program: 'claude_code', projectId: 'p1', repositoryId: 'r1', place: null, instructions: 'Label the issues.',
    schedule: { time: '09:00', days: ['MONDAY', 'FRIDAY'], timeZone: 'Europe/Berlin' }, events: [], workers: 2,
  } });
});

it('THR-266: a schedule every few hours sends only the hours and the zone', () => {
  const read = inputOf(filled({ mode: 'every', everyHours: 6 }));
  expect(read.ok && read.input.schedule).toEqual({ everyHours: 6, timeZone: 'Europe/Berlin' });
});

it('THR-266: a bot needs a schedule or an event', () => {
  const read = inputOf(filled({ mode: 'none' }));
  expect(read.ok ? null : read.errors.schedule).toContain('needs a trigger');
  expect(inputOf(filled({ mode: 'none', events: ['LABEL'] })).ok).toBe(true);
});

it('each wrong field says what to write', () => {
  const read = inputOf(filled({ name: 'Triage!', projectId: '', place: 'dev-1', folder: '', instructions: 'a\u0007b', time: '9:00', workers: -1 }));
  expect(read.ok ? [] : Object.keys(read.errors).sort()).toEqual(['instructions', 'name', 'place', 'project', 'schedule', 'workers']);
});

it('THR-272: workers has no upper limit', () => {
  expect(inputOf(filled({ workers: 40 })).ok).toBe(true);
});

it('a node place sends its device and folder', () => {
  const read = inputOf(filled({ place: 'dev-1', folder: '/w/anima' }));
  expect(read.ok && read.input.place).toEqual({ deviceId: 'dev-1', folder: '/w/anima' });
});

it('a change starts from the bot as it is', () => {
  const draft = draftOf(aBot({ schedule: { time: null, days: [], everyHours: 3, timeZone: 'Asia/Tokyo' } }), 'UTC');
  expect(draft).toMatchObject({ name: 'triage', place: 'dev-1', folder: '/w/anima', mode: 'every', everyHours: 3, timeZone: 'Asia/Tokyo' });
  expect(draftOf(aBot({ schedule: null, place: { deviceId: null, folder: null } }), 'UTC')).toMatchObject({ mode: 'none', place: 'hub', timeZone: 'UTC' });
});

it('THR-262: the form offers only live repositories, and only nodes that offered a folder for the program', () => {
  const projects = [{ id: 'p1', name: 'Web', repositories: [
    { id: 'r1', fullName: 'acme/web', archived: false, gone: false },
    { id: 'r2', fullName: 'acme/old', archived: true, gone: false },
  ] }];
  expect(repositoriesOf(projects, 'p1').map((repository) => repository.id)).toEqual(['r1']);
  const target = { device: 'dev-1', project: 'github.com/acme/web', folder: '/w/web', program: 'claude_code' as const, expiresAt: '' };
  const targets = [target, { ...target, folder: '/w/web-2' }, { ...target, device: 'dev-2', program: 'codex' as const }];
  expect(nodesFor(targets, 'claude_code', 'acme/web')).toEqual(['dev-1']);
  expect(foldersFor(targets, 'dev-1', 'claude_code', 'acme/web')).toEqual(['/w/web', '/w/web-2']);
  expect(nodesFor(targets, 'claude_code', undefined)).toEqual([]);
});

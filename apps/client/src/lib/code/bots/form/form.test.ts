import { expect, it } from 'vitest';
import { anAccount } from '$lib/integrations/agents/accounts.fixture';
import { aBot } from '../bots.fixture';
import type { BotChoices } from '../api';
import { draftOf, emptyDraft, formPlaces, inputOf, withImported, type BotDraft } from './form';

function filled(change: Partial<BotDraft> = {}): BotDraft {
  return { ...emptyDraft('Europe/Berlin'), name: 'triage', projectId: 'p1', repositoryId: 'r1', instructions: 'Label the issues.', ...change };
}

it('THR-261, THR-293: a new bot runs on the hub when it is mentioned; the input names no place and not any device', () => {
  expect(inputOf(filled())).toEqual({ ok: true, input: {
    name: 'triage', program: 'claude_code', projectId: 'p1', repositoryId: 'r1', place: null, anyDevice: false, instructions: 'Label the issues.',
    schedule: null, events: ['MENTION'], workers: 2,
  } });
});

it('THR-291: "Any device" sends anyDevice with no place', () => {
  const read = inputOf(filled({ place: 'any' }));
  expect(read.ok && { place: read.input.place, anyDevice: read.input.anyDevice }).toEqual({ place: null, anyDevice: true });
});

it('THR-266: a schedule at a time sends its days in the order of the week', () => {
  const read = inputOf(filled({ mode: 'time', days: ['FRIDAY', 'MONDAY'] }));
  expect(read.ok && read.input.schedule).toEqual({ time: '09:00', days: ['MONDAY', 'FRIDAY'], timeZone: 'Europe/Berlin' });
});

it('THR-266: a schedule every few hours sends only the hours and the zone', () => {
  const read = inputOf(filled({ mode: 'every', everyHours: 6 }));
  expect(read.ok && read.input.schedule).toEqual({ everyHours: 6, timeZone: 'Europe/Berlin' });
});

it('THR-266: a bot needs a schedule or an event', () => {
  const read = inputOf(filled({ mode: 'none', events: [] }));
  expect(read.ok ? null : read.errors.schedule).toContain('needs a trigger');
  expect(inputOf(filled({ mode: 'none', events: ['LABEL'] })).ok).toBe(true);
});

it('each wrong field says what to write', () => {
  const read = inputOf(filled({ name: 'Triage!', projectId: '', place: 'dev-1', folder: '', instructions: 'a\u0007b', mode: 'time', time: '9:00', workers: -1 }));
  expect(read.ok ? [] : Object.keys(read.errors).sort()).toEqual(['instructions', 'name', 'place', 'project', 'schedule', 'workers']);
});

it('THR-272: workers has no upper limit', () => {
  expect(inputOf(filled({ workers: 40 })).ok).toBe(true);
});

it('a node place sends its device and folder, and is not any device', () => {
  const read = inputOf(filled({ place: 'dev-1', folder: '/w/anima' }));
  expect(read.ok && { place: read.input.place, anyDevice: read.input.anyDevice }).toEqual({ place: { deviceId: 'dev-1', folder: '/w/anima' }, anyDevice: false });
});

it('a change starts from the bot as it is, also a bot on any device', () => {
  const draft = draftOf(aBot({ schedule: { time: null, days: [], everyHours: 3, timeZone: 'Asia/Tokyo' } }), 'UTC');
  expect(draft).toMatchObject({ name: 'triage', place: 'dev-1', folder: '/w/anima', mode: 'every', everyHours: 3, timeZone: 'Asia/Tokyo' });
  expect(draftOf(aBot({ schedule: null, place: { anyDevice: false, deviceId: null, folder: null } }), 'UTC')).toMatchObject({ mode: 'none', place: 'hub', timeZone: 'UTC' });
  expect(draftOf(aBot({ place: { anyDevice: true, deviceId: null, folder: null } }), 'UTC').place).toBe('any');
});

it('THR-292: a template fills what it does, the program and the triggers, and keeps the name and the place that the person gave', () => {
  const imported = { origin: 'triage.json', name: 'imported', program: 'codex' as const, instructions: 'Sort the issues.', events: ['LABEL' as const], leftOut: [],
    schedule: { time: '07:30', days: ['MONDAY' as const], everyHours: null, timeZone: 'UTC' } };
  const draft = withImported(filled({ place: 'any' }), imported, 'Europe/Berlin');
  expect(draft).toMatchObject({ name: 'triage', place: 'any', program: 'codex', instructions: 'Sort the issues.', mode: 'time', time: '07:30', days: ['MONDAY'], events: ['LABEL'] });
  expect(withImported(emptyDraft('UTC'), imported, 'UTC').name).toBe('imported');
});

const target = { device: 'dev-1', project: 'github.com/acme/web', folder: '/w/web', program: 'claude_code' as const, expiresAt: '' };
const TARGETS = [target, { ...target, folder: '/w/web-2' }, { ...target, device: 'dev-2', program: 'codex' as const }];

it('THR-291: "Runs on" offers any device and the hub, and greys a node that is down or offers no folder', () => {
  const node = (id: string, name: string, status: 'UP' | 'DOWN') => ({ node: { id, name, os: 'LINUX' as const, status } });
  const choices = { projects: { edges: [] }, agentThreadStartTargets: TARGETS, devices: { edges: [node('dev-1', 'framework', 'UP'), node('dev-2', 'mac', 'UP'), node('dev-3', 'bazzite', 'DOWN')] } } as unknown as BotChoices;
  const places = formPlaces(choices, true, 'claude_code', 'acme/web');
  expect(places.entries.map((entry) => [entry.id, entry.choosable])).toEqual([['any', true], ['hub', true], ['dev-1', true], ['dev-3', false], ['dev-2', false]]);
  expect(places.folders('dev-1')).toEqual([{ path: '/w/web' }, { path: '/w/web-2' }]);
});

it('keeps a local model on edits and requires a specific node and complete runtime ID', () => {
  const localModel = '@ollama/demo:7b';
  const draft = draftOf(aBot({ localModel }), 'UTC');
  expect(inputOf(draft)).toMatchObject({ ok: true, input: { localModel, place: { deviceId: 'dev-1' } } });
  for (const place of ['hub', 'any']) expect(inputOf({ ...draft, place }).ok).toBe(false);
  for (const invalid of ['@ollama/', 'vendor', 'https://example.org']) {
    expect(inputOf({ ...draft, localModel: invalid }).ok).toBe(false);
  }
});

const WORK = anAccount({ label: 'Work' });
const PERSONAL = anAccount({ id: 'a2', label: 'Personal', isDefault: false });

it('THR-342: the input names the chosen account of the hub, null for the default, and none for a computer', () => {
  const account = (change: Partial<BotDraft>, held = [WORK, PERSONAL]) => {
    const read = inputOf(filled(change), held);
    return read.ok ? read.input : read.errors;
  };
  expect(account({})).toHaveProperty('account', null);
  expect(account({ account: 'a2', place: 'any' })).toHaveProperty('account', 'a2');
  expect(account({ account: 'a2', place: 'dev-1', folder: '/w' })).not.toHaveProperty('account');
  expect(account({}, []), 'an older hub does not know the field').not.toHaveProperty('account');
  expect(account({ account: 'gone' })).toEqual({ account: 'Choose an account.' });
});

it('THR-342: the form of a bot keeps the account of the bot', () => {
  expect(draftOf(aBot({ hubAccount: 'a2' }), 'UTC').account).toBe('a2');
});

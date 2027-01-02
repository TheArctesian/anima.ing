import { expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { botsApi, type BotInput } from './api';
import { aBot } from './bots.fixture';
import { formPlaces } from './form/form';

const UNSERVED = { code: 'unserved', message: 'Unknown field' } as const;
const devices = { edges: [{ node: { id: 'dev-1', name: 'Studio' } }] };
const fixed = {
  ...aBot(), place: { deviceId: 'dev-1', folder: '/w/anima' },
  terms: { ...aBot().terms, place: { deviceId: null, folder: null } },
};
const input: BotInput = {
  name: 'review', workers: 1, program: 'claude_code', instructions: 'Read the changes.',
  repositoryId: 'r1', projectId: 'p1', anyDevice: false, place: fixed.place,
};
const older = {
  CodeBots: UNSERVED, CodeOneAccountBots: UNSERVED, CodeUnpausedBots: UNSERVED, CodeAnyBots: UNSERVED, CodeFixedBots: { bots: [fixed], devices },
  CodeBotChoices: { devices: { edges: [] }, projects: { edges: [] }, agentThreadStartTargets: [] },
};

it('reads pre-TH221 destinations and confirmed terms, and remembers the working query for polling', async () => {
  const fake = fakeHub(older);
  const api = botsApi(fake.hub);
  const result = await api.bots();
  expect(result).toMatchObject({ ok: true, value: { bots: [{
    place: { ...fixed.place, anyDevice: false }, terms: { place: { anyDevice: false, deviceId: null, folder: null } },
  }] } });
  expect(result.ok && result.value.nodes.get('dev-1')).toBe('Studio');
  await api.bots();
  expect(fake.requests.map((r) => r.operation)).toEqual(['CodeBots', 'CodeOneAccountBots', 'CodeUnpausedBots', 'CodeAnyBots', 'CodeFixedBots', 'CodeFixedBots']);
  const choices = await api.choices();
  expect(choices.ok && formPlaces(choices.value, true, 'claude_code', undefined).entries.some((e) => e.kind === 'any')).toBe(false);
});

it('preserves Any device on current hubs and never retries a failed mutation', async () => {
  const bot = aBot({ place: { anyDevice: true, deviceId: null, folder: null } });
  const fake = fakeHub({ CodeBots: { bots: [bot], devices }, CodeBotMake: UNSERVED });
  const api = botsApi(fake.hub);
  expect(await api.bots()).toMatchObject({ ok: true, value: { bots: [bot] } });
  expect(await api.make(input)).toEqual({ ok: false, error: UNSERVED });
  expect(fake.requests.map((r) => r.operation)).toEqual(['CodeBots', 'CodeBotMake']);
});

it('keeps access errors and genuine unsupported hubs visible', async () => {
  const refused = { code: 'FORBIDDEN', message: 'No access.' };
  const fake = fakeHub({ CodeBots: refused });
  expect(await botsApi(fake.hub).bots()).toEqual({ ok: false, error: refused });
  expect(fake.requests).toHaveLength(1);
  const missing = fakeHub({ CodeBots: UNSERVED, CodeOneAccountBots: UNSERVED, CodeUnpausedBots: UNSERVED, CodeAnyBots: UNSERVED, CodeFixedBots: UNSERVED });
  expect(await botsApi(missing.hub).bots()).toEqual({ ok: false, error: UNSERVED });
});

it('never redirects an automatic run to the hub and only omits an explicit false flag for fixed placements', async () => {
  const fake = fakeHub({ ...older, CodeFixedBotMake: { makeBot: { ...fixed, terms: null } } });
  const api = botsApi(fake.hub);
  await api.bots();
  expect((await api.make({ ...input, anyDevice: true, place: null })).ok).toBe(false);
  expect((await api.change('bot', 2, { ...input, anyDevice: true, place: null })).ok).toBe(false);
  expect(fake.requests).toHaveLength(5);
  expect(await api.make(input)).toMatchObject({ ok: true, value: { place: { anyDevice: false }, terms: null } });
  expect(fake.requests[5]?.variables.input).toMatchObject({ place: fixed.place });
  expect(fake.requests[5]?.variables.input).not.toHaveProperty('anyDevice');
  expect(input.anyDevice).toBe(false);
});

it('keeps automatic placement on hubs predating local models and never drops requested model IDs', async () => {
  const bot = aBot({ place: { anyDevice: true, deviceId: null, folder: null } });
  const fake = fakeHub({ CodeBots: UNSERVED, CodeOneAccountBots: UNSERVED, CodeUnpausedBots: UNSERVED, CodeAnyBots: { bots: [bot], devices }, CodeBotMake: UNSERVED });
  const api = botsApi(fake.hub);
  expect(await api.bots()).toMatchObject({ ok: true, value: { bots: [bot] } });
  const localModel = '@ollama/demo';
  expect((await api.make({ ...input, localModel })).ok).toBe(false);
  expect(fake.requests.at(-1)?.variables.input).toMatchObject({ localModel });
});

it('THR-297: a hub that does not say why it paused a bot keeps its local models and its changes', async () => {
  const bot = aBot({ localModel: '@ollama/demo' });
  const fake = fakeHub({ CodeBots: UNSERVED, CodeOneAccountBots: UNSERVED, CodeUnpausedBots: { bots: [bot], devices }, CodeBotPause: { pauseBot: bot } });
  const api = botsApi(fake.hub);
  expect(await api.bots()).toMatchObject({ ok: true, value: { bots: [{ localModel: '@ollama/demo' }] } });
  expect((await api.pause('bot-1')).ok).toBe(true);
  await api.bots();
  expect(fake.requests.map((r) => r.operation)).toEqual(['CodeBots', 'CodeOneAccountBots', 'CodeUnpausedBots', 'CodeBotPause', 'CodeUnpausedBots']);
});

import { expect, it } from 'vitest';
import { CopiesStore } from '../store.svelte';
import { fakeCopies } from './copies.fixture';

const make = (calls = fakeCopies()) => ({ calls, store: new CopiesStore(calls) });

it('HSE-013: the list keeps what the hub answers, and a refusal keeps its words', async () => {
  const { calls, store } = make();
  await store.load();
  expect([store.status, store.copies.length, store.moving]).toEqual(['ready', 3, true]);
  calls.list = () => Promise.resolve({ ok: false, error: { code: 'unreachable', message: 'The hub did not answer.' } });
  await store.load();
  expect([store.status, store.problem]).toEqual(['failed', 'The hub did not answer.']);
});

it('PULL-001: a pull names the machine and the variant, and its copy joins the list', async () => {
  const { calls, store } = make();
  await store.load();
  const result = await store.pull('m-nas', 'gemma3:4b-q8_0');
  expect(result.ok).toBe(true);
  expect(calls.pulls).toEqual([['m-nas', 'gemma3:4b-q8_0']]);
  expect(store.copies.find((copy) => copy.id === 'c-m-nas-new')?.state).toBe('QUEUED');
});

it('PULL-001: a pull that the hub refuses changes nothing and gives the words of the hub', async () => {
  const { calls, store } = make();
  await store.load();
  calls.pullFails = { code: 'VALIDATION', message: 'That machine already has this variant.', fields: [] };
  const result = await store.pull('m-pop', 'qwen3:8b-q4_k_m');
  expect(result.ok ? '' : result.error.message).toBe('That machine already has this variant.');
  expect(store.copies.length).toBe(3);
});

it('PULL-009: a removal keeps the row as Removing, and a copy that went at once leaves the list', async () => {
  const { calls, store } = make();
  await store.load();
  await store.remove('c-pop-gemma');
  expect(store.copies.find((copy) => copy.id === 'c-pop-gemma')?.state).toBe('REMOVING');
  calls.removeAnswer = { ok: true, value: null };
  await store.remove('c-nas-qwen');
  expect(store.copies.some((copy) => copy.id === 'c-nas-qwen')).toBe(false);
  expect(calls.removals).toEqual(['c-pop-gemma', 'c-nas-qwen']);
});

it('HSE-013: the choice of a machine that has no copy any more goes back to all machines', async () => {
  const { calls, store } = make();
  await store.load();
  store.machine = 'm-nas';
  calls.copies = calls.copies.filter((copy) => copy.place.id !== 'm-nas');
  await store.load(true);
  expect(store.machine).toBe('');
});

it('PULL-012: the list keeps the found models, and Use adds the copy and takes the model off the found list', async () => {
  const { calls, store } = make();
  await store.load();
  expect(store.found.map((model) => model.name)).toEqual(['qwen3:8b', 'Qwen/Qwen3-8B/model.safetensors']);
  const model = store.found[0];
  if (model === undefined) throw new Error('no found model');
  const result = await store.use(model);
  expect(result.ok).toBe(true);
  expect(calls.uses).toEqual([['m-pop', 'a'.repeat(64)]]);
  expect(store.copies.find((copy) => copy.origin === 'FOUND')?.address).toBe('qwen3:8b');
  expect(store.found.map((each) => each.found)).toEqual(['b'.repeat(64)]);
});

it('H98: tracks only accepted scan IDs and reloads the reports after a completed scan', async () => {
  const { calls, store } = make();
  await store.load();
  await store.scans.loadTargets();
  await store.scans.start();
  expect(calls.finds).toEqual(['m-nas', 'm-pop']);
  expect(store.scans.tracking).toBe(true);

  await store.scans.read();
  expect(calls.scansRead).toEqual(['job-m-nas', 'job-m-pop']);
  expect(calls.listAsked).toBe(1);

  calls.foundModels = calls.foundModels.filter((model) => model.place.id === 'm-pop');
  calls.scanStates['job-m-nas'] = 'FAILED';
  calls.scanStates['job-m-pop'] = 'DONE';
  await store.scans.read();
  expect(store.scans.runs.map((run) => run.state)).toEqual(['FAILED', 'DONE']);
  expect(store.scans.tracking).toBe(false);
  expect(calls.listAsked).toBe(2);
  expect(store.found).toEqual(calls.foundModels);
});

it('H98: scopes the scan to the chosen machine and resumes the exact pending job', async () => {
  const { calls, store } = make();
  await store.scans.loadTargets();
  store.scans.selected = 'm-pop';
  await store.scans.start();
  for (let i = 0; i < 12; i += 1) await store.scans.read();
  expect(store.scans.paused).toBe(true);
  expect(store.scans.tracking).toBe(false);
  await store.scans.start();
  expect(calls.finds).toEqual(['m-pop']);
  const reads = calls.scansRead.length;
  store.scans.resume();
  expect(calls.scansRead.slice(reads)).toEqual(['job-m-pop']);
});

it('PULL-001: a refusal with a reason for a field gives that reason, not the general sentence', async () => {
  const { calls, store } = make();
  await store.load();
  calls.pullFails = {
    code: 'VALIDATION',
    message: 'Some input is not valid.',
    fields: [{ field: 'deviceId', message: 'the machine never asked this hub for work' }],
  };
  const result = await store.pull('m-nas', 'gemma3:4b-q8_0');
  expect(result.ok ? '' : result.error.message).toBe('The machine never asked this hub for work.');
});

it('PULL-012: the refusal of Use stays on the page until the next action', async () => {
  const { store } = make();
  await store.load();
  const model = store.found[0];
  if (model === undefined) throw new Error('no found model');
  await store.use({ ...model, found: 'c'.repeat(64) });
  expect(store.refusal).toBe('The last model report of that machine lists no such model.');
  await store.remove('c-pop-gemma');
  expect(store.refusal).toBe('');
});

it('H100 retains the exact request even when the existing load matches its pin and reports a different idle timeout', async () => {
  const calls = fakeCopies();
  const store = new CopiesStore(calls);
  await store.load();
  await store.keep('c-pop-gemma', false, 86400);
  await store.load();
  expect(calls.keeps).toEqual([['c-pop-gemma', false, 86400]]);
  expect(calls.keepJobs).toEqual(['job-keep-c-pop-gemma']);
  expect(store.keepRequests.get('c-pop-gemma')).toMatchObject({ deviceId: 'm-pop', pinned: false, idleSeconds: 86400, status: null });
  calls.keepJobResult = { id: 'job-keep-c-pop-gemma', kind: 'model', type: 'model_keep', deviceId: 'm-nas', reason: null, state: 'DONE', endedAt: '2026-12-11T18:30:00Z' };
  await store.readKeepJob('c-pop-gemma');
  expect(store.keepRequests.get('c-pop-gemma')?.status).toBeNull();
  calls.keepJobResult = { ...calls.keepJobResult, deviceId: 'm-pop', state: 'FAILED', reason: 'limit_disk' };
  await store.readKeepJob('c-pop-gemma');
  expect(store.keepRequests.get('c-pop-gemma')?.status).toMatchObject({ state: 'FAILED', reason: 'limit_disk' });
  calls.keepJobError = { code: 'FORBIDDEN', message: 'Read denied.' };
  await store.readKeepJob('c-pop-gemma');
  expect(store.keepRequests.get('c-pop-gemma')).toMatchObject({ job: 'job-keep-c-pop-gemma', status: null, error: 'Read denied.' });
  expect(store.copies.find((item) => item.id === 'c-pop-gemma')?.load).toMatchObject({ pinned: false, idleSeconds: 900 });
});

it('FIT-023: a Pin that the hub refuses changes no row and gives the words of the hub', async () => {
  const { calls, store } = make();
  await store.load();
  calls.keepFails = { code: 'VALIDATION', message: 'The machine does not have this copy now.', fields: [] };
  await store.keep('c-pop-gemma', true, 900);
  expect([store.keepRequests.size, store.keepRefusal]).toEqual([0, 'The machine does not have this copy now.']);
});

it('H97: a confirmed removal reports the exact target only after a successful read sees it gone', async () => {
  const calls = fakeCopies();
  const store = new CopiesStore(calls);
  await store.load();
  await store.remove('c-pop-qwen');
  expect(store.removalNotice).toBe('');
  const removing = store.copies.find((copy) => copy.id === 'c-pop-qwen');
  expect(removing?.state).toBe('REMOVING');
  if (removing === undefined) throw new Error('The requested copy remains while the machine removes it');
  calls.copies = calls.copies.map((copy) => copy.id === removing.id ? removing : copy);
  await store.load(true);
  expect(store.removalNotice).toBe('');
  calls.copies = calls.copies.filter((copy) => copy.id !== removing.id);
  await store.load(true);
  expect(store.removalNotice).toBe('Removed qwen3:8b-q4_k_m from pop-os.');
  expect(store.copies.some((copy) => copy.id === 'c-nas-qwen')).toBe(true);
});

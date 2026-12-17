// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import LibraryView from '../LibraryView.svelte';
import { LibraryStore } from '../store.svelte';
import { fakeLibrary } from './library.fixture';

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

const text = (selector: string) => [...document.querySelectorAll(selector)].map((each) => each.textContent.replace(/\s+/g, ' ').trim());

function openRow(name: string) {
  flushSync();
  const row = [...document.querySelectorAll<HTMLButtonElement>('[aria-label="The models of the library"] li button')]
    .find((candidate) => candidate.querySelector('.name')?.textContent === name);
  if (!row) throw new Error('Missing model row');
  row.click();
}

it('FIT-005: each model has its best fit, and the selected variant has a row with the reason for each machine', async () => {
  const store = new LibraryStore(fakeLibrary());
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  openRow('qwen3');
  flushSync();

  expect(text('[aria-label="The models of the library"] li .badge')).toEqual(['Too large', 'Fits on the GPU']);
  expect(text('.variants [aria-checked="true"]')).toEqual(['8b-q4_k_m GGUF · q4_k_m · 4.4 GiB Fits on the GPU']);
  expect(text('.machines li')).toEqual(['nasqwen3:8b-q4_k_m on nasCPU only', 'pop-osqwen3:8b-q4_k_m on pop-osFits on the GPU']);
  expect(text('.head button')).toEqual(['Pull to pop-os']);
});

it('H93: switching variants changes the displayed pinned manifest and the concrete pull address', async () => {
  const calls = fakeLibrary();
  const store = new LibraryStore(calls);
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  const qwen = [...document.querySelectorAll<HTMLButtonElement>('[aria-label="The models of the library"] button')]
    .find((row) => row.textContent.includes('qwen3'));
  if (qwen === undefined) throw new Error('Qwen model row');
  qwen.click();
  const detail = '[aria-label="qwen3 details"]';
  const files = `${detail} [aria-label^="Files for"]`;

  await vi.waitFor(() => expect(text(`${files} .hash`)).toEqual([`SHA-256 ${'2'.repeat(64)}`]));
  expect(document.activeElement).toBe(document.querySelector(`${detail} h2`));
  expect(text(`${files} dd`)).toEqual(['qwen3:8b-q4_k_m', 'unsloth/Qwen3-8B-GGUF', 'a'.repeat(40)]);
  expect(calls.reads).toEqual(['llama3.3', 'qwen3']);

  const checked = document.querySelector<HTMLButtonElement>('.variants [aria-checked="true"]');
  checked?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true }));
  await vi.waitFor(() => expect(text(`${files} .hash`)).toEqual([`SHA-256 ${'1'.repeat(64)}`]));
  expect(document.activeElement).toBe(document.querySelector('.variants [aria-checked="true"]'));
  expect(store.variant).toBe('qwen3:8b-q8_0');
  expect(calls.reads).toEqual(['llama3.3', 'qwen3']);

  document.querySelector<HTMLButtonElement>('.head button')?.click();
  await vi.waitFor(() => expect(calls.pulls).toEqual([['m-pop-os', 'qwen3:8b-q8_0']]));
});

it('H96: compares one selected variant and machine at a custom context without changing pull settings', async () => {
  const calls = fakeLibrary();
  const store = new LibraryStore(calls);
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  openRow('qwen3');
  flushSync();

  const disclosure = [...document.querySelectorAll('details')]
    .find((section) => section.querySelector('summary')?.textContent === 'Compare fit on a machine');
  if (disclosure === undefined) throw new Error('Fit comparison');
  disclosure.open = true;
  disclosure.dispatchEvent(new Event('toggle'));

  await vi.waitFor(() => expect(disclosure.querySelector('select')).not.toBeNull());
  const machine = disclosure.querySelector('select');
  const context = disclosure.querySelector<HTMLInputElement>('input[type="number"]');
  const form = disclosure.querySelector('form');
  if (machine === null || context === null || form === null) throw new Error('Fit input controls');

  machine.value = 'm-pop-os';
  machine.dispatchEvent(new Event('change', { bubbles: true }));
  context.value = '16384';
  context.dispatchEvent(new Event('input', { bubbles: true }));
  form.dispatchEvent(new SubmitEvent('submit', { bubbles: true, cancelable: true }));

  await vi.waitFor(() => expect(disclosure.textContent).toContain('Fits on the GPU'));
  expect(calls.comparisons).toEqual([{ address: 'qwen3:8b-q4_k_m', deviceId: 'm-pop-os', contextTokens: 16384 }]);
  expect(calls.pulls).toEqual([]);
  expect(store.context).toBeNull();

  machine.value = 'm-no-reading';
  machine.dispatchEvent(new Event('change', { bubbles: true }));
  form.dispatchEvent(new SubmitEvent('submit', { bubbles: true, cancelable: true }));
  await vi.waitFor(() => expect(disclosure.textContent).toContain('The hub has no hardware estimate for this machine.'));
  expect(calls.comparisons.at(-1)?.deviceId).toBe('m-no-reading');
  expect(disclosure.textContent).not.toContain('Fits on the GPU');
});

it('FIT-005 labels per-machine decode rates and keeps a reference for a variant without hardware', async () => {
  const calls = fakeLibrary();
  const fits = calls.fits;
  calls.fits = async (...args) => {
    const answer = await fits(...args);
    if (!answer.ok) return answer;
    return { ok: true, value: answer.value.filter((fit) => fit.address.endsWith('8b-q4_k_m')).map((fit) => ({ ...fit, speed: { low: 21, high: 52, basis: 'GPU' } })) };
  };
  const models = calls.models;
  calls.models = async () => {
    const answer = await models();
    if (!answer.ok) return answer;
    return { ok: true, value: answer.value.map((model) => ({
      ...model,
      variants: model.variants.map((variant) => ({ ...variant, referenceSpeed: { low: 4, high: 9, basis: 'Reference GPU' } })),
    })) };
  };
  const store = new LibraryStore(calls);
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  openRow('qwen3');
  flushSync();
  expect(text('.machines li').join(' ')).toContain('Est. 21–52 tok/s · GPU');
  expect(text('.variants [aria-checked="true"] .basis')).toEqual(['GPU']);
  expect(text('.variants button').join(' ')).toContain('Ref. GPU est. 4.0–9.0 tok/s');
  expect(text('.variants [aria-checked="true"]').join(' ')).toContain('Est. 21–52 tok/s');
});

it('H148 filters names and variant tags without replacing the model under review', async () => {
  const store = new LibraryStore(fakeLibrary());
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  openRow('llama3.3');
  flushSync();
  const search = document.querySelector<HTMLInputElement>('input[aria-label="Search library"]');
  if (search === null) throw new Error('Missing library search');
  for (const query of [' QWEN ', '8b-q4_k_m', 'unknown-model', '']) {
    search.value = query;
    search.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    const names = text('[aria-label="The models of the library"] li .name');
    expect(names).toEqual(query === '' ? ['llama3.3', 'qwen3'] : query === 'unknown-model' ? [] : ['qwen3']);
    expect(store.selected).toBe('llama3.3');
  }
});

it('H165 keeps one pending pull while switching the same model into full details', async () => {
  const calls = fakeLibrary();
  const pending = Promise.withResolvers<Awaited<ReturnType<typeof calls.pull>>>();
  const pull = vi.spyOn(calls, 'pull').mockReturnValue(pending.promise);
  const store = new LibraryStore(calls);
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  openRow('qwen3');
  flushSync();
  const request = () => {
    const button = document.querySelector<HTMLButtonElement>('.head button');
    if (!button) throw new Error('Missing pull');
    button.click();
    flushSync();
  };
  request();
  const full = document.querySelector<HTMLButtonElement>('button.full-link');
  if (!full) throw new Error('Missing full details');
  full.click();
  flushSync();
  expect(store.pulling).toBe(true);
  request();
  expect(pull).toHaveBeenCalledTimes(1);
  pending.resolve({ ok: true, value: null });
  await vi.waitFor(() => expect(store.pulling).toBe(false));
});

it('H165 keeps a late refusal with the reviewed variant even after filtering and changing models', async () => {
  const calls = fakeLibrary();
  const pending = Promise.withResolvers<Awaited<ReturnType<typeof calls.pull>>>();
  const pull = vi.spyOn(calls, 'pull').mockReturnValue(pending.promise);
  const store = new LibraryStore(calls);
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  openRow('qwen3');
  store.query = 'llama';
  flushSync();
  expect(text('[aria-label="The models of the library"] li .name')).toEqual(['llama3.3']);
  expect(text('[aria-label="qwen3 details"] p[role="status"]')).toContain('This model is outside the current filters.');
  document.querySelector<HTMLButtonElement>('.head button')?.click();
  expect(pull).toHaveBeenCalledWith('m-pop-os', 'qwen3:8b-q4_k_m');
  openRow('llama3.3');
  flushSync();
  pending.resolve({ ok: false, error: { code: 'VALIDATION', message: 'Refused this pull.', fields: [] } });
  await vi.waitFor(() => expect(store.pulling).toBe(false));
  expect(text('.refusal')).toEqual([]);
  store.query = '';
  openRow('qwen3');
  flushSync();
  expect(text('.refusal')).toEqual(['Refused this pull.']);
  expect(pull).toHaveBeenCalledTimes(1);
});

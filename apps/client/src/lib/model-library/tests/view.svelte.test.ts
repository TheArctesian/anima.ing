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

it('FIT-005: each model has its best fit, and the selected variant has a row with the reason for each machine', async () => {
  const store = new LibraryStore(fakeLibrary());
  app = mount(LibraryView, { target: document.body, props: { store } });
  await store.load();
  store.select('qwen3');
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

// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import CopyList from '../CopyList.svelte';
import FoundList from '../FoundList.svelte';
import { CopiesStore } from '../store.svelte';
import { fakeCopies, type FakeCopies } from './copies.fixture';

let app: ReturnType<typeof mount> | undefined;
let calls: FakeCopies;

beforeEach(() => {
  installAnimations();
  calls = fakeCopies();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function open(): Promise<CopiesStore> {
  const store = new CopiesStore(calls);
  app = mount(CopyList, { target: document.body, props: { store } });
  await store.load();
  flushSync();
  return store;
}

const text = (selector: string) => [...document.querySelectorAll(selector)].map((each) => each.textContent.replace(/\s+/g, ' ').trim());

it('HSE-013 and HSE-014: one group for each machine, and each row has its model, its state and its progress', async () => {
  await open();
  expect(text('tr.group th')).toEqual(['nas 1 model · 5.0 GiB', 'pop-os 2 models · 9.0 GiB']);
  expect(text('tbody th[scope="row"]')).toEqual(['qwen3:8b-q4_k_m GGUF · Q4_K_M · 1 file · 5.0 GiB', 'gemma3:4b-q8_0 GGUF · Q8_0 · 1 file · 4.0 GiB', 'qwen3:8b-q4_k_m GGUF · Q4_K_M · 1 file · 5.0 GiB']);
  expect(text('tbody td:nth-of-type(1)')).toEqual(['Failed A file did not match its SHA-256 value.', 'Runtime validated Last reported in memory · 15 min idle timeout', 'Downloading 40 % · 2.0 GiB of 5.0 GiB · 10.0 MiB/s · 5 min left']);
  expect(document.querySelector('progress')?.getAttribute('value')).toBe('40');
});

it('PULL-009: Remove asks first, then the row says Removing and offers no second removal', async () => {
  await open();
  document.querySelector<HTMLButtonElement>('button[aria-label="Remove gemma3:4b-q8_0 from pop-os"]')?.click();
  flushSync();
  const confirm = [...document.querySelectorAll<HTMLButtonElement>('[role="dialog"] button, [role="alertdialog"] button')].find((button) => button.textContent.trim() === 'Remove');
  confirm?.click();
  await Promise.resolve();
  await Promise.resolve();
  flushSync();
  expect(calls.removals).toEqual(['c-pop-gemma']);
  expect(text('tbody td:nth-of-type(1)').some((cell) => cell.startsWith('Removing'))).toBe(true);
  expect(document.querySelector('button[aria-label="Remove gemma3:4b-q8_0 from pop-os"]')).toBeNull();

  await vi.waitFor(() => expect(document.querySelector('[role="dialog"]')).toBeNull());
  document.querySelector<HTMLButtonElement>('button[aria-label="Remove qwen3:8b-q4_k_m from nas"]')?.click();
  flushSync();
  const second = [...document.querySelectorAll<HTMLButtonElement>('[role="dialog"] button')]
    .find((button) => button.textContent.trim() === 'Remove');
  expect(second?.getAttribute('aria-disabled')).toBe('false');
  second?.click();
  await vi.waitFor(() => expect(calls.removals).toEqual(['c-pop-gemma', 'c-nas-qwen']));
});

it('H100 shows the exact keep request separately from unknown persistence and the existing load', async () => {
  await open();
  document.querySelector<HTMLButtonElement>('button[aria-label="Details for gemma3:4b-q8_0 on pop-os"]')?.click();
  flushSync();
  const region = [...document.querySelectorAll('section')].find((node) => node.querySelector('h4')?.textContent === 'Memory policy');
  if (region === undefined) throw new Error('Missing memory policy');
  const input = region.querySelector('input');
  if (input === null) throw new Error('Missing idle timeout');
  input.value = '60';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  const pin = [...region.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Request pin');
  pin?.click();
  await vi.waitFor(() => expect(calls.keeps).toEqual([['c-pop-gemma', true, 60]]));
  await vi.waitFor(() => expect(region.textContent).toContain('Pin · 60 s idle'));
  expect(region.textContent).toContain('900 s idle');
  expect(region.textContent).toContain('Persisted policyUnknown');
  expect(calls.keepJobs).toEqual(['job-keep-c-pop-gemma']);
});

it('HSE-013: a hub with no copy says so and how to get one', async () => {
  calls.copies = [];
  await open();
  expect(text('p.empty')[0]).toContain('No models installed through Anima.');
});

async function openFound(): Promise<CopiesStore> {
  const store = new CopiesStore(calls);
  app = mount(FoundList, { target: document.body, props: { store } });
  await store.load();
  flushSync();
  return store;
}

it('PULL-012: each found model says where it is, a GGUF model has Use, and Use asks for that model', async () => {
  await openFound();
  expect(text('tbody th[scope="row"]')).toEqual(['Qwen/Qwen3-8B/model.safetensors Hugging Face · SAFETENSORS · 1 file · 5.0 GiB', 'qwen3:8b Ollama · GGUF · 1 file · 5.0 GiB']);
  expect(text('td.action')).toEqual(['GGUF required', 'Use in place']);
  document.querySelector<HTMLButtonElement>('button[aria-label="Use qwen3:8b on pop-os where it is"]')?.click();
  await Promise.resolve();
  await Promise.resolve();
  flushSync();
  expect(calls.uses).toEqual([['m-pop', 'a'.repeat(64)]]);
  expect(text('tbody th[scope="row"]')).toEqual(['Qwen/Qwen3-8B/model.safetensors Hugging Face · SAFETENSORS · 1 file · 5.0 GiB']);
});

it('H97: details follow one copy and removal waits for its separate confirmation', async () => {
  await open();
  const nas = document.querySelector<HTMLButtonElement>('button[aria-label="Details for qwen3:8b-q4_k_m on nas"]');
  const pop = document.querySelector<HTMLButtonElement>('button[aria-label="Details for qwen3:8b-q4_k_m on pop-os"]');
  if (nas === null || pop === null) throw new Error('The same variant appears on two machines');

  pop.click();
  flushSync();
  expect(pop.getAttribute('aria-expanded')).toBe('true');
  expect(text('.review')).toEqual([expect.stringContaining('c-pop-qwen')]);
  expect(text('.review')[0]).toContain('2.0 GiB of 5.0 GiB');

  nas.click();
  flushSync();
  expect(pop.getAttribute('aria-expanded')).toBe('false');
  expect(text('.review')).toEqual([expect.stringContaining('c-nas-qwen')]);
  expect(text('.review')[0]).toContain('A file did not match its SHA-256 value.');
  expect(text('.review')[0]).not.toContain('Transferred');
  expect(calls.removals).toEqual([]);

  document.querySelector<HTMLButtonElement>('button[aria-label="Remove qwen3:8b-q4_k_m from nas"]')?.click();
  flushSync();
  const dialog = document.querySelector('[role="dialog"], [role="alertdialog"]');
  expect(dialog?.textContent).toContain('Remove qwen3:8b-q4_k_m from nas?');
  expect(calls.removals).toEqual([]);
});

it('H99: follows the fixed runtime result independently of file integrity and the observed load', async () => {
  const id = 'c-pop-gemma';
  const target = calls.copies.find((entry) => entry.id === id);
  if (target === undefined) throw new Error('Fixture needs the loaded copy');
  calls.copies = calls.copies.map((entry) => entry.id === id ? { ...target, state: 'DOWNLOADED', load: null } : entry);
  const store = await open();
  const details = document.querySelector<HTMLButtonElement>('button[aria-label="Details for gemma3:4b-q8_0 on pop-os"]');
  if (details === null) throw new Error('Missing exact copy controls');
  details.click();
  flushSync();
  const validate = () => [...document.querySelectorAll<HTMLButtonElement>('button')]
    .find((button) => button.textContent.trim() === 'Validate runtime');
  expect(validate()?.disabled).toBe(true);
  expect(document.body.textContent).toContain('Load this copy before validating it.');

  calls.copies = calls.copies.map((entry) => entry.id === id ? { ...entry, load: target.load } : entry);
  await store.load(true);
  flushSync();
  expect(validate()?.disabled).toBe(false);
  validate()?.click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Validating runtime'));
  expect(calls.validations).toEqual([id]);
  expect(store.copies.find((entry) => entry.id === id)?.load).toEqual(target.load);
  expect(store.copies.find((entry) => entry.id === 'c-pop-qwen')?.state).toBe('DOWNLOADING');

  const combination = { copyId: id, deviceId: 'm-pop', runtime: 'llama_server', version: 'b8100', backend: 'cuda', state: 'DOWNLOADED' as const, validatedAt: null };
  calls.combinations = [{ ...combination, deviceId: 'm-nas', version: 'other-version' }, combination];
  calls.copies = calls.copies.map((entry) => entry.id === id ? { ...entry, reason: 'probe_failed' } : entry);
  await store.load(true);
  await vi.waitFor(() => expect(text('section header [role="status"]')).toContain('Failed'));
  expect(document.body.textContent).toContain('b8100');
  expect(document.body.textContent).not.toContain('other-version');
  expect(document.body.textContent).toContain('Download reported complete');

  calls.copies = calls.copies.map((entry) => entry.id === id ? { ...entry, reason: 'runtime_changed' } : entry);
  calls.combinations = [{ ...combination, validatedAt: '2026-12-11T10:00:00Z' }];
  await store.load(true);
  await vi.waitFor(() => expect(document.body.textContent).toContain('Previous pass'));
  expect(text('section header [role="status"]')).toContain('Runtime changed');
});

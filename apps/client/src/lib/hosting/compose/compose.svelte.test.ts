// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeHosting } from '../hosting.fixture';
import ComposeApply from './ComposeApply.svelte';
import type { ApplyStatus } from './api';

let mounted: ReturnType<typeof mount> | undefined;

beforeEach(installAnimations);

afterEach(async () => {
  if (mounted !== undefined) await unmount(mounted);
  mounted = undefined;
  document.body.replaceChildren();
  vi.useRealTimers();
});

function button(label: string): HTMLButtonElement {
  const found = [...document.querySelectorAll('button')].find((element) => element.textContent.trim() === label);
  if (found === undefined) throw new Error(`Missing button ${label}`);
  return found;
}

function text(field: HTMLTextAreaElement | HTMLInputElement, value: string): void {
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

it('queues once on the selected device, exposes secret_failed, and opens a fresh form bound to the same application', async () => {
  vi.useFakeTimers();
  const apply: ApplyStatus = { id: 'attempt-1', applicationId: 'app-1', deviceId: 'm-pop', state: 'queued', reason: null, health: null };
  const queue = vi.fn(async () => ({ ok: true as const, value: apply }));
  const status = vi.fn(async () => ({ ok: true as const, value: { ...apply, state: 'failed', reason: 'secret_failed' } }));
  const calls = { ...fakeHosting().apply, queue, status };
  mounted = mount(ComposeApply, { target: document.body, props: { calls, onlyId: 'm-pop', preferredId: 'm-pop', onApplied: vi.fn() } });

  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  const fields = document.querySelectorAll<HTMLTextAreaElement>('textarea');
  expect(document.querySelector('select')?.value).toBe('m-pop');
  const [composeFile, environmentFile] = fields;
  if (composeFile === undefined || environmentFile === undefined) throw new Error('Missing apply editors');
  text(composeFile, 'services:\n  web:\n    image: example/web:1');
  text(environmentFile, 'TOKEN=synthetic');
  button('Queue apply').click();
  await Promise.resolve();
  flushSync();

  expect(queue).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ deviceId: 'm-pop', environmentFile: 'TOKEN=synthetic' }));
  expect(document.body.textContent).toContain('Queued for the device.');
  await vi.advanceTimersByTimeAsync(2500);
  flushSync();
  expect(status).toHaveBeenCalledExactlyOnceWith('attempt-1');
  expect(document.body.textContent).toContain('Submit a fresh apply');
  button('Prepare fresh apply').click();
  await Promise.resolve();
  flushSync();
  expect(document.querySelector<HTMLInputElement>('input[type=text]')?.value).toBe('app-1');
  expect(document.querySelectorAll<HTMLTextAreaElement>('textarea')[1]?.value).toBe('');
  expect(queue).toHaveBeenCalledTimes(1);
});

function choose(field: HTMLSelectElement, value: string): void {
  field.value = value;
  field.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
}

it('queues from a repository by its path and branch, warns before Auto, and keeps a commit pinned', async () => {
  const queueFromRepository = vi.fn(async () => ({ ok: true as const, value: { id: 'apply-2', applicationId: 'app-2', deviceId: 'm-pop', state: 'queued', reason: null, health: null } }));
  const queue = vi.fn();
  const calls = { ...fakeHosting().apply, queue, queueFromRepository };
  mounted = mount(ComposeApply, { target: document.body, props: { calls, onlyId: 'm-pop', preferredId: 'm-pop', onApplied: vi.fn() } });

  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  const fromRepository = [...document.querySelectorAll<HTMLInputElement>('input[type=radio]')].find((radio) => radio.parentElement?.textContent.includes('From a repository'));
  if (fromRepository === undefined) throw new Error('Missing the repository choice');
  fromRepository.click();
  flushSync();
  await Promise.resolve();
  flushSync();
  expect(document.querySelector('textarea')?.closest('label')?.textContent).not.toContain('Compose file');
  const [, repository, follow] = document.querySelectorAll<HTMLSelectElement>('select');
  const [reference, path] = document.querySelectorAll<HTMLInputElement>('.grid input');
  if (repository === undefined || follow === undefined || reference === undefined || path === undefined) throw new Error('Missing source fields');
  expect(repository.value).toBe('repo-1');

  text(reference, 'a'.repeat(40));
  expect(follow.disabled).toBe(true);
  text(reference, 'main');
  choose(follow, 'AUTO');
  expect(document.querySelector('[role=note]')?.textContent).toContain('controls what this device runs');
  text(path, 'deploy/compose.yaml');
  button('Queue apply').click();
  await Promise.resolve();
  flushSync();

  expect(queue).not.toHaveBeenCalled();
  expect(queueFromRepository).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ deviceId: 'm-pop', repository: 'repo-1', ref: 'main', path: 'deploy/compose.yaml', follow: 'AUTO', environmentFile: null }));
  expect(document.body.textContent).toContain('Queued for the device.');
});

it('converts a docker run command and puts the file in the Compose editor', async () => {
  const fromRun = vi.fn(async () => ({ ok: true as const, value: { composeFile: 'services:\n  nginx:\n    image: nginx:1.27\n', refusal: null, refusedAt: null, notes: ['DETACH_NOT_NEEDED' as const], notConverted: [] } }));
  const calls = { ...fakeHosting().apply, fromRun };
  mounted = mount(ComposeApply, { target: document.body, props: { calls, onlyId: 'm-pop', preferredId: 'm-pop', onApplied: vi.fn() } });

  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  const [composeFile, , runCommand] = document.querySelectorAll<HTMLTextAreaElement>('textarea');
  if (composeFile === undefined || runCommand === undefined) throw new Error('Missing editors');
  text(runCommand, 'docker run -d nginx:1.27');
  button('Convert').click();
  await Promise.resolve();
  flushSync();

  expect(fromRun).toHaveBeenCalledExactlyOnceWith('docker run -d nginx:1.27');
  expect(document.body.textContent).toContain('Detach not needed');
  button('Use this file').click();
  flushSync();
  expect(composeFile.value).toContain('image: nginx:1.27');
});

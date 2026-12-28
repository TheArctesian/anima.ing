// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeHosting } from '../hosting.fixture';
import type { ApplyCalls } from './api';
import ComposeApply from './ComposeApply.svelte';

let mounted: ReturnType<typeof mount> | undefined;

beforeEach(installAnimations);

afterEach(async () => {
  if (mounted !== undefined) await unmount(mounted);
  mounted = undefined;
  document.body.replaceChildren();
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

function choose(field: HTMLSelectElement, value: string): void {
  field.value = value;
  field.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
}

it('queues from a repository by its path and branch, warns before Auto, and keeps a commit pinned', async () => {
  const queueFromRepository = vi.fn<ApplyCalls['queueFromRepository']>(async input => ({
    ok: true as const, value: { id: 'apply-2', applicationId: input.applicationId ?? '', deviceId: 'm-pop', state: 'queued', reason: null, health: null },
  }));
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

it('H86 reads an exact branch and freezes only the selected commit for the existing deployment', async () => {
  const sha = 'a'.repeat(40);
  const read = { at: '2026-12-11T20:00:00Z', stale: false, problem: null };
  const sourceBranches = vi.fn<NonNullable<import('./api').ApplyCalls['sourceBranches']>>()
    .mockResolvedValueOnce({ ok: true, value: { rows: [{ name: 'main', sha, protected: true, default: true }], next: null, read: { ...read, stale: true } } })
    .mockResolvedValueOnce({ ok: true, value: { rows: [{ name: 'main', sha, protected: true, default: true }], next: null, read } });
  const queueFromRepository = vi.fn<ApplyCalls['queueFromRepository']>(async input => ({
    ok: true as const, value: { id: 'apply-86', applicationId: input.applicationId ?? '', deviceId: 'm-pop', state: 'queued', reason: null, health: null },
  }));
  const calls = { ...fakeHosting().apply, queueFromRepository, sourceBranches };
  mounted = mount(ComposeApply, { target: document.body, props: { calls, onlyId: 'm-pop', preferredId: 'm-pop', onApplied: vi.fn() } });
  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  const source = [...document.querySelectorAll<HTMLInputElement>('input[type=radio]')].find((radio) => radio.parentElement?.textContent.includes('From a repository'));
  if (source === undefined) throw new Error('Missing repository choice');
  source.click();
  flushSync();
  await Promise.resolve();
  flushSync();
  const [reference, path] = document.querySelectorAll<HTMLInputElement>('.grid input');
  if (reference === undefined || path === undefined) throw new Error('Missing source fields');
  text(reference, 'main');
  text(path, 'deploy/compose.yaml');
  button('Read branch commit').click();
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('earlier observation');
  expect(document.querySelector('time')?.dateTime).toBe(read.at);
  expect(document.body.textContent).not.toContain('Use this commit');
  button('Read branch commit').click();
  await Promise.resolve();
  flushSync();
  expect(queueFromRepository).not.toHaveBeenCalled();
  button('Use this commit').click();
  flushSync();
  expect(reference.value).toBe(sha);
  button('Queue apply').click();
  await Promise.resolve();
  flushSync();
  expect(queueFromRepository).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({
    repository: 'repo-1', ref: sha, path: 'deploy/compose.yaml', follow: 'PINNED',
  }));
  expect(document.body.textContent).toContain('apply-86');
});

it('H86 withholds another application’s receipt and blocks a repeat update after preparing a different apply', async () => {
  const application = '0190a000-0000-7000-8009-000000000086';
  const queueFromRepository = vi.fn<ApplyCalls['queueFromRepository']>(async () => ({
    ok: true as const, value: { id: 'wrong', applicationId: 'other', deviceId: 'm-pop', state: 'done', reason: null, health: 'healthy' },
  }));
  const onQueued = vi.fn();
  const calls = { ...fakeHosting().apply, queueFromRepository, status: vi.fn() };
  mounted = mount(ComposeApply, { target: document.body, props: { calls, onlyId: 'm-pop', preferredId: 'm-pop', onApplied: vi.fn(), onQueued } });
  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  const source = [...document.querySelectorAll<HTMLInputElement>('input[type=radio]')].find(radio => radio.parentElement?.textContent.includes('From a repository'));
  if (!source) throw new Error('Missing repository choice');
  source.click();
  flushSync();
  await Promise.resolve();
  flushSync();
  const reference = document.querySelector<HTMLInputElement>('.grid input');
  if (!reference) throw new Error('Missing reference');
  text(reference, 'main');
  const update = (id: string) => {
    const field = [...document.querySelectorAll<HTMLInputElement>('input')].find(input => input.parentElement?.textContent.includes('Application ID'));
    if (!field) throw new Error('Missing application ID');
    text(field, id);
    button('Queue apply').click();
    flushSync();
  };
  update(application);
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('did not confirm');
  expect(document.body.textContent).not.toContain('wrong');
  button('Prepare a different apply').click();
  await Promise.resolve();
  flushSync();
  await Promise.resolve();
  flushSync();
  update(application.toUpperCase());
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('Track the earlier apply');
  expect(queueFromRepository).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ applicationId: application }));
  expect(onQueued).not.toHaveBeenCalled();
  expect(calls.status).not.toHaveBeenCalled();
});

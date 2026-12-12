// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeHosting } from '../hosting.fixture';
import ComposeApply from './ComposeApply.svelte';
import type { ApplyStatus, BackCalls, BackStatus } from './api';

let mounted: ReturnType<typeof mount> | undefined;
const APPLICATION = '0190a000-0000-7000-8009-000000000002';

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
  const apply: ApplyStatus = { id: 'attempt-1', applicationId: APPLICATION, deviceId: 'm-pop', state: 'queued', reason: null, health: null };
  const queue = vi.fn(async (input: Parameters<ReturnType<typeof fakeHosting>['apply']['queue']>[0]) => {
    apply.applicationId = input.applicationId ?? APPLICATION;
    return { ok: true as const, value: apply };
  });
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
  button('Review deployment').click();
  flushSync();
  expect(queue).not.toHaveBeenCalled();
  expect(document.body.textContent).toContain('New application');
  expect(document.body.textContent).toContain('Attached');
  expect(document.body.textContent).not.toContain('TOKEN=synthetic');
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
  expect(document.querySelector<HTMLInputElement>('input[type=text]')?.value).toBe(apply.applicationId);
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

async function applied(applicationId: string, keep: boolean, readBack: BackCalls['status'] = vi.fn()) {
  const apply: ApplyStatus = { id: 'apply-3', applicationId, deviceId: 'm-pop', state: 'done', reason: null, health: 'healthy' };
  const queue = vi.fn(async (input: Parameters<ReturnType<typeof fakeHosting>['apply']['queue']>[0]) => {
    apply.applicationId = input.applicationId ?? APPLICATION;
    return { ok: true as const, value: apply };
  });
  const goBack = vi.fn(async () => ({ ok: true as const, value: { id: 'back-1', applicationId: apply.applicationId, deviceId: 'm-pop', state: 'queued', reason: null, health: null, dataNotRestored: null } }));
  const calls = { ...fakeHosting().apply, queue, back: { queue: goBack, status: readBack } };
  mounted = mount(ComposeApply, { target: document.body, props: { calls, onlyId: 'm-pop', preferredId: 'm-pop', onApplied: vi.fn() } });
  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  const [composeFile] = document.querySelectorAll<HTMLTextAreaElement>('textarea');
  if (composeFile === undefined) throw new Error('Missing the Compose editor');
  text(composeFile, 'services:\n  web:\n    image: example/web:2');
  const fields = [...document.querySelectorAll<HTMLInputElement>('input')];
  const id = fields.find((field) => field.type === 'text');
  if (id === undefined) throw new Error('Missing Application ID');
  text(id, applicationId);
  const keepBox = fields.find((field) => field.type === 'checkbox' && field.parentElement?.textContent.includes('Keep the previous version') === true);
  if (keepBox === undefined) throw new Error('Missing Keep the previous version');
  if (keepBox.checked !== keep) {
    keepBox.click();
    flushSync();
  }
  button('Review deployment').click();
  flushSync();
  button('Queue apply').click();
  await Promise.resolve();
  flushSync();
  return goBack;
}

it('offers the way back after an update that kept the earlier version, and says that data does not come back (HOST-032)', async () => {
  const goBack = await applied(APPLICATION, true);
  expect(document.body.textContent).toContain('This does not bring back data');
  button('Go back to earlier images').click();
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('may be incompatible with the earlier version');
  expect(goBack).not.toHaveBeenCalled();
  button('Queue image rollback').click();
  await Promise.resolve();
  flushSync();
  expect(goBack).toHaveBeenCalledExactlyOnceWith(APPLICATION);
});

it('does not offer the way back after a first install or an update that kept nothing (HOST-032)', async () => {
  await applied('', true);
  expect(document.body.textContent).not.toContain('Go back to earlier images');
  if (mounted !== undefined) await unmount(mounted);
  mounted = undefined;
  document.body.replaceChildren();
  await applied(APPLICATION, false);
  expect(document.body.textContent).not.toContain('Go back to earlier images');
});

it('H91: reads the same rollback receipt after a temporary refusal and rejects another device', async () => {
  const finished: BackStatus = {
    id: 'back-1', applicationId: APPLICATION, deviceId: 'm-pop', state: 'done',
    reason: null, health: 'healthy', dataNotRestored: true,
  };
  const status = vi.fn<BackCalls['status']>()
    .mockResolvedValueOnce({ ok: false, error: { code: 'UNAVAILABLE', message: 'No answer' } })
    .mockResolvedValueOnce({ ok: true, value: { ...finished, deviceId: 'wrong-device' } })
    .mockResolvedValueOnce({ ok: true, value: finished });
  const queued = await applied(APPLICATION, true, status);
  button('Go back to earlier images').click();
  flushSync();
  button('Queue image rollback').click();
  await Promise.resolve();
  flushSync();
  button('Read rollback status').click();
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('Read the same receipt again.');
  button('Read rollback status again').click();
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('different rollback receipt');
  button('Read rollback status again').click();
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('The application is healthy.');
  expect(document.body.textContent).toContain('The data in its volumes was not brought back.');
  expect(status.mock.calls).toEqual([['back-1'], ['back-1'], ['back-1']]);
  expect(queued).toHaveBeenCalledExactlyOnceWith(APPLICATION);
});

it('H91: does not offer a second queue after an unbound acknowledgement', async () => {
  const queued = await applied(APPLICATION, true);
  queued.mockResolvedValueOnce({ ok: true, value: {
    id: 'incorrect', applicationId: APPLICATION, deviceId: 'different-device', state: 'queued',
    reason: null, health: null, dataNotRestored: null,
  } });
  button('Go back to earlier images').click();
  flushSync();
  button('Queue image rollback').click();
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('Check the application before trying again.');
  button('Queue image rollback').click();
  expect(queued).toHaveBeenCalledExactlyOnceWith(APPLICATION);
});

it('H85 withholds a different queue receipt and never treats it as the submitted app', async () => {
  const unbound: ApplyStatus = { id: 'unbound', applicationId: APPLICATION, deviceId: 'wrong-device', state: 'done', reason: null, health: 'healthy' };
  const queue = vi.fn(async () => ({ ok: true as const, value: unbound }));
  const status = vi.fn();
  const onApplied = vi.fn();
  const calls = { ...fakeHosting().apply, queue, status };
  mounted = mount(ComposeApply, { target: document.body, props: { calls, onlyId: 'm-pop', preferredId: 'm-pop', onApplied } });

  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  const [composeFile] = document.querySelectorAll<HTMLTextAreaElement>('textarea');
  if (composeFile === undefined) throw new Error('Missing the Compose editor');
  text(composeFile, 'services:\n  web:\n    image: example.invalid/web:1');
  const input = document.querySelector<HTMLInputElement>('input[type=text]');
  if (input === null) throw new Error('Missing application ID');
  text(input, APPLICATION);
  button('Review deployment').click();
  flushSync();
  button('Queue apply').click();
  await Promise.resolve();
  flushSync();

  expect(document.body.textContent).toContain('The Hub did not confirm this deployment.');
  expect(document.body.textContent).not.toContain('unbound');
  expect([...document.querySelectorAll('button')].some((node) => node.textContent.trim() === 'Queue apply')).toBe(false);
  expect(status).not.toHaveBeenCalled();
  expect(onApplied).not.toHaveBeenCalled();
  button('Close').click();
  await vi.waitFor(() => { expect(document.querySelector('[role=dialog]')).toBeNull(); });
  button('Deploy Compose').click();
  await Promise.resolve();
  flushSync();
  expect(document.body.textContent).toContain('The Hub did not confirm this deployment.');
  button('Prepare a different apply').click();
  await Promise.resolve();
  flushSync();
  const [nextCompose] = document.querySelectorAll<HTMLTextAreaElement>('textarea');
  const nextId = document.querySelector<HTMLInputElement>('input[type=text]');
  if (nextCompose === undefined || nextId === null) throw new Error('Missing draft fields');
  text(nextCompose, 'services:\n  web:\n    image: example.invalid/web:2');
  text(nextId, APPLICATION);
  button('Review deployment').click();
  flushSync();
  expect(document.body.textContent).toContain('Track the earlier apply before trying this application and machine again.');
  text(nextId, APPLICATION.replace(/2$/u, '3'));
  button('Review deployment').click();
  flushSync();
  expect(button('Queue apply')).toBeTruthy();
  expect(queue).toHaveBeenCalledTimes(1);
});

it('H86 reads an exact branch and freezes only the selected commit for the existing deployment', async () => {
  const sha = 'a'.repeat(40);
  const read = { at: '2026-12-11T20:00:00Z', stale: false, problem: null };
  const sourceBranches = vi.fn<NonNullable<import('./api').ApplyCalls['sourceBranches']>>()
    .mockResolvedValueOnce({ ok: true, value: { rows: [{ name: 'main', sha, protected: true, default: true }], next: null, read: { ...read, stale: true } } })
    .mockResolvedValueOnce({ ok: true, value: { rows: [{ name: 'main', sha, protected: true, default: true }], next: null, read } });
  const queueFromRepository = vi.fn(async () => ({
    ok: true as const, value: { id: 'apply-86', applicationId: 'app-86', deviceId: 'm-pop', state: 'queued', reason: null, health: null },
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
});

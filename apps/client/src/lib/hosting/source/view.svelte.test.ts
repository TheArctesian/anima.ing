// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubResult } from '$lib/hub/hub';
import ApplicationSource from './ApplicationSource.svelte';
import type { AppliedRepositorySource, ReadApplied, RecordedSource, SourceCalls } from './api';

const APP = '0190a000-0000-7000-8009-000000000087';
const DEVICE = '0190a000-0000-7000-8009-000000000007';
const OTHER_DEVICE = '0190a000-0000-7000-8009-000000000008';
const OTHER = '0190a000-0000-7000-8009-000000000088';
const QUEUED = '1'.repeat(40);
const PENDING = '2'.repeat(40);
const READ = '2026-12-11T18:00:00Z';
const OBSERVATION: RecordedSource = {
  applicationId: APP, repository: 'repository-1', path: 'deploy/compose.yaml', branch: 'main',
  commit: QUEUED, follow: 'AUTO', pending: PENDING, held: 'NEW_VARIABLE', checkedAt: READ,
  problem: 'The repository could not be read.',
};

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => { installAnimations(); });
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  flushSync();
  await Promise.resolve();
  flushSync();
}

const text = () => document.body.textContent;

it('H87 distinguishes the queued SHA, retained pending observation and existing hold', async () => {
  const read = vi.fn<SourceCalls['read']>().mockResolvedValue({ ok: true, value: OBSERVATION });
  app = mount(ApplicationSource, { target: document.body, props: { calls: { read }, applicationId: APP, deviceId: DEVICE } });
  await settle();
  expect(read).toHaveBeenCalledExactlyOnceWith(APP);
  const fields = [...document.querySelectorAll('dt')].map((term) => [term.textContent, term.nextElementSibling?.textContent]);
  expect(fields).toContainEqual(['Last queued commit', QUEUED]);
  expect(fields).toContainEqual(['Last observed pending commit', PENDING]);
  expect(fields).toContainEqual(['Last recorded source check', new Date(READ).toLocaleString()]);
  expect(fields).toContainEqual(['Hold', 'New environment variable reference']);
  expect(text()).toContain('The repository could not be read.');
});

it('H87 ignores old results and refuses an observation for another application', async () => {
  const late = Promise.withResolvers<HubResult<RecordedSource | null>>();
  const read = vi.fn<SourceCalls['read']>()
    .mockReturnValueOnce(late.promise)
    .mockResolvedValueOnce({ ok: true, value: OBSERVATION })
    .mockResolvedValueOnce({ ok: true, value: null })
    .mockResolvedValueOnce({ ok: true, value: { ...OBSERVATION, commit: '3'.repeat(40), pending: null, held: null, problem: null } });
  const props = $state({ calls: { read }, applicationId: APP, deviceId: DEVICE });
  app = mount(ApplicationSource, { target: document.body, props });
  await settle();
  props.applicationId = OTHER;
  await settle();
  expect(text()).toContain('could not verify the saved source');
  const retry = [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Read source again');
  if (retry === undefined) throw new Error('Missing source retry');
  retry.click();
  await settle();
  expect(text()).toContain('No repository source is recorded for this application.');
  props.applicationId = APP;
  await settle();
  expect(text()).toContain('3'.repeat(40));
  late.resolve({ ok: true, value: OBSERVATION });
  await settle();
  expect(text()).toContain('3'.repeat(40));
  expect(text()).not.toContain(QUEUED);
  expect(read.mock.calls).toEqual([[APP], [OTHER], [OTHER], [APP]]);
});

it('H87 refreshes both reads in the same row and discards a late applied commit', async () => {
  const late = Promise.withResolvers<HubResult<AppliedRepositorySource | null>>();
  const prior = Promise.withResolvers<HubResult<AppliedRepositorySource | null>>();
  const old = '4'.repeat(40);
  const current = '5'.repeat(40);
  const next = '6'.repeat(40);
  const read = vi.fn<SourceCalls['read']>().mockResolvedValue({ ok: true, value: OBSERVATION });
  const readApplied = vi.fn<ReadApplied>()
    .mockResolvedValueOnce({ ok: true, value: { commit: old, settledAt: READ } })
    .mockReturnValueOnce(late.promise)
    .mockResolvedValueOnce({ ok: true, value: null })
    .mockResolvedValueOnce({ ok: true, value: { commit: current, settledAt: READ } })
    .mockReturnValueOnce(prior.promise)
    .mockResolvedValueOnce({ ok: true, value: null })
    .mockResolvedValueOnce({ ok: true, value: { commit: next, settledAt: READ } });
  const props = $state({ calls: { read, readApplied }, applicationId: APP, deviceId: DEVICE });
  app = mount(ApplicationSource, { target: document.body, props });
  await settle();
  const applied = () => document.querySelector('[aria-label="Applied repository evidence"]');
  async function refresh(): Promise<void> {
    const button = document.querySelector<HTMLButtonElement>('[aria-label="Repository source"] button');
    if (button === null) throw new Error('Missing source refresh');
    button.click();
    await settle();
  }
  expect(applied()?.textContent).toContain(old);
  await refresh();
  expect(applied()?.textContent).toContain('Reading');
  expect(applied()?.textContent).not.toContain(old);
  expect(applied()?.querySelector('time')).toBeNull();
  await refresh();
  expect(applied()?.textContent).toContain('Unavailable');
  await refresh();
  late.resolve({ ok: true, value: { commit: old, settledAt: READ } });
  await settle();
  expect(applied()?.textContent).toContain(current);
  expect(applied()?.textContent).not.toContain(old);
  expect(applied()?.querySelector('time')?.dateTime).toBe(READ);
  expect(read.mock.calls).toEqual([[APP], [APP], [APP], [APP]]);
  expect(readApplied.mock.calls).toEqual([[APP, DEVICE], [APP, DEVICE], [APP, DEVICE], [APP, DEVICE]]);

  await refresh();
  props.deviceId = OTHER_DEVICE;
  await settle();
  expect(applied()?.textContent).toContain('Unavailable');
  expect(applied()?.querySelector('time')).toBeNull();
  props.applicationId = OTHER;
  await settle();
  prior.resolve({ ok: true, value: { commit: old, settledAt: READ } });
  await settle();
  expect(applied()?.textContent).toContain(next);
  expect(applied()?.textContent).not.toContain(old);
  expect(readApplied.mock.calls.slice(4)).toEqual([[APP, DEVICE], [APP, OTHER_DEVICE], [OTHER, OTHER_DEVICE]]);
});

// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubResult } from '$lib/hub/hub';
import ApplicationSource from './ApplicationSource.svelte';
import type { RecordedSource, SourceCalls } from './api';

const APP = '0190a000-0000-7000-8009-000000000087';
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
  app = mount(ApplicationSource, { target: document.body, props: { calls: { read }, applicationId: APP } });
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
  const props = $state({ calls: { read }, applicationId: APP });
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

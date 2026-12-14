// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import { WORK } from '../hosting.fixture';
import type { HistoryCalls, WorkEntry } from './api';
import ApplicationHistory from './ApplicationHistory.svelte';

let mounted: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (mounted !== undefined) await unmount(mounted);
  mounted = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 4; i += 1) await Promise.resolve();
  flushSync();
}

function show(answers: HubResult<readonly WorkEntry[]>[]): string[] {
  const asked: string[] = [];
  const calls: HistoryCalls = {
    work: (applicationId) => {
      asked.push(applicationId);
      return Promise.resolve(answers.shift() ?? { ok: true, value: [] });
    },
  };
  mounted = mount(ApplicationHistory, { target: document.body, props: { calls, applicationId: 'app-1' } });
  return asked;
}

it('HOST-036: each item says what it was, its result, the code of a failure and the person who queued it, newest first', async () => {
  const asked = show([{ ok: true, value: WORK }]);
  await settle();
  expect(asked).toEqual(['app-1']);
  const items = [...document.querySelectorAll('li')].map((item) => item.textContent.replace(/\s+/g, ' ').trim());
  expect(items).toHaveLength(2);
  expect(items[0]).toMatch(/^Update Failed limit_disk .+ · by Sam$/);
  expect(items[1]).toMatch(/^Install Done .+ · by Sam$/);
});

it('HOST-036: an application with no work says so, and a read that failed can be read again', async () => {
  show([{ ok: false, error: { code: 'unreachable', message: 'The hub did not answer.' } }, { ok: true, value: [] }]);
  await settle();
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('The hub did not answer.');
  const again = [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Read again');
  again?.click();
  await settle();
  expect(document.body.textContent).toContain('No install, update, rollback or removal yet.');
});

it('H128: identifies a rollback separately from its outcome', async () => {
  const [update] = WORK;
  if (update === undefined) throw new Error('Missing update fixture');
  show([{ ok: true, value: [{ ...update, kind: 'BACK' }] }]);
  await settle();
  expect(document.querySelector('li')?.textContent.replace(/\s+/g, ' ').trim()).toMatch(/^Back to earlier images Failed limit_disk .+ · by Sam$/);
});

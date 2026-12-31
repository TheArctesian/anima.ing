// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { fromStore, writable } from 'svelte/store';
import { invalidateSession } from '$lib/access/session';
import { afterEach, expect, it, vi } from 'vitest';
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
  expect(document.body.textContent).toContain('No history returned.');
});

it('H128: identifies a rollback separately from its outcome', async () => {
  const [update] = WORK;
  if (update === undefined) throw new Error('Missing update fixture');
  show([{ ok: true, value: [{ ...update, kind: 'BACK' }] }]);
  await settle();
  expect(document.querySelector('li')?.textContent.replace(/\s+/g, ' ').trim()).toMatch(/^Back to earlier images Failed limit_disk .+ · by Sam$/);
});

it('H128: browser readers opt into a fresh older-Hub read and retain the coverage notice', async () => {
  const asked = show([
    { ok: false, error: { code: 'unserved', legacyHistory: true, message: 'Rollbacks unavailable.' } },
    { ok: true, value: [] },
  ]);
  await settle();
  expect(asked).toEqual(['app-1']);
  const button = document.querySelector('button');
  expect(button?.textContent).toBe('Read history without rollbacks');
  button?.click();
  await settle();
  expect(asked).toEqual(['app-1', 'app-1']);
  expect(document.body.textContent).toContain('History excludes rollbacks');
  expect(document.body.textContent).toContain('No history returned.');
});

it('H142: a session reset clears actors and discards any outstanding response', async () => {
  let finish!: (result: HubResult<readonly WorkEntry[]>) => void;
  const calls: HistoryCalls = { work: () => new Promise((resolve) => { finish = resolve; }) };
  mounted = mount(ApplicationHistory, { target: document.body, props: { calls, applicationId: 'app' } });
  await settle();
  finish({ ok: true, value: WORK });
  await settle();
  expect(document.body.textContent).toContain('by Sam');
  invalidateSession();
  await settle();
  expect(document.body.textContent).not.toContain('by Sam');
  document.querySelector('button')?.click();
  invalidateSession();
  finish({ ok: true, value: WORK });
  await settle();
  expect(document.body.textContent).toContain('The session changed');
  expect(document.body.textContent).not.toContain('by Sam');
});

it('H142: an older response cannot replace another application’s history', async () => {
  const target = fromStore(writable('old'));
  let finish!: (result: HubResult<readonly WorkEntry[]>) => void;
  const calls: HistoryCalls = { work: (id) => id === 'old'
    ? new Promise((resolve) => { finish = resolve; })
    : Promise.resolve({ ok: true, value: [] }) };
  mounted = mount(ApplicationHistory, { target: document.body, props: { calls, get applicationId() { return target.current; } } });
  await settle();
  target.current = 'new';
  await settle();
  finish({ ok: true, value: WORK });
  await settle();
  expect(document.body.textContent).toContain('No history returned.');
  expect(document.body.textContent).not.toContain('by Sam');
});

it('H142: a late retry cannot scroll a replacement application or take focus back', async () => {
  const target = fromStore(writable('old'));
  let finish!: (result: HubResult<readonly WorkEntry[]>) => void;
  const calls: HistoryCalls = { work: (id) => id === 'old'
    ? new Promise((resolve) => { finish = resolve; })
    : Promise.resolve({ ok: true, value: [] }) };
  mounted = mount(ApplicationHistory, { target: document.body, props: { calls, get applicationId() { return target.current; } } });
  await settle();
  finish({ ok: false, error: { code: 'unreachable', message: 'The hub did not answer.' } });
  await settle();
  const history = document.querySelector('section');
  if (!history) throw new Error('Missing history region');
  history.scrollIntoView = vi.fn();
  history.querySelector('button')?.click();
  await settle();
  expect(document.activeElement).toBe(history);
  target.current = 'new';
  await settle();
  expect(history.textContent).toContain('No history returned.');
  finish({ ok: true, value: WORK });
  await settle();
  expect(history.scrollIntoView).not.toHaveBeenCalled();
  expect(history.textContent).toContain('No history returned.');
});

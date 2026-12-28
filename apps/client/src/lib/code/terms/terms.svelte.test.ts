// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { Hub, HubError, HubResult } from '$lib/hub/hub';
import { remoteCodeApi } from '../mobile/api';
import TermsDialog from './TermsDialog.svelte';
import { afterTerms, asking, confirmHere } from './gate.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;
beforeEach(() => {
  installAnimations();
  localStorage.clear();
});
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  asking.question = null;
  document.body.replaceChildren();
});

const WAITS: HubError = { code: 'INTERNAL', message: 'Confirm first.', reason: 'TERMS_NOT_CONFIRMED', terms: { program: 'codex', device: 'd1' } };

/** A hub that keeps one confirmation of Codex and refuses a start without it. */
function fakeHub() {
  const answers: unknown[] = [];
  let confirmedAt: string | null = null;
  let failure: HubError | null = null;
  const row = () => ({
    program: 'codex', vendor: 'OpenAI', verdict: 'restricted', checkedOn: '2026-11-29',
    url: 'https://openai.com/policies/row-terms-of-use/', revision: 'r1', confirmedAt,
  });
  const request = (_document: unknown, variables: { input?: { answer: string } }): Promise<HubResult<unknown>> => {
    if (failure !== null) return Promise.resolve({ ok: false, error: failure });
    if (variables.input === undefined) return Promise.resolve({ ok: true, value: { agentTerms: [row()], device: { name: 'studio' } } });
    answers.push(variables.input);
    if (variables.input.answer === 'confirm') confirmedAt = '2026-12-27T09:00:00Z';
    return Promise.resolve({ ok: true, value: { answerAgentTerms: row() } });
  };
  const start = vi.fn((): Promise<HubResult<string>> => Promise.resolve(confirmedAt === null ? { ok: false, error: WAITS } : { ok: true, value: 'queued' }));
  return { hub: { request } as unknown as Hub, answers, start, fail: (error: HubError) => (failure = error) };
}

async function dialog(): Promise<HTMLElement> {
  await vi.waitFor(() => {
    expect(asking.question).not.toBeNull();
  });
  const question = asking.question;
  if (question === null) throw new Error('No question');
  app = mount(TermsDialog, { target: document.body, props: { question } });
  flushSync();
  const shown = document.querySelector<HTMLElement>('[role="dialog"]');
  if (shown === null) throw new Error('No dialog');
  return shown;
}

function press(name: string): void {
  [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === name)?.click();
}

it('names who receives the messages before anything is sent, and Confirm sends the same start again (THR-233, THR-234)', async () => {
  const { hub, answers, start } = fakeHub();
  const result = afterTerms(hub, start);
  const shown = await dialog();
  expect(shown.textContent).toContain('Use Codex on studio?');
  expect(shown.textContent).toContain('Your messages, attached files and what Codex reads on this device go to OpenAI.');
  expect(shown.querySelector('a')?.getAttribute('href')).toBe('https://openai.com/policies/row-terms-of-use/');
  press('Confirm');
  expect(await result).toEqual({ ok: true, value: 'queued' });
  expect(answers).toEqual([{ device: 'd1', program: 'codex', revision: 'r1', answer: 'confirm' }]);
  expect(start).toHaveBeenCalledTimes(2);
});

it('Not now records the answer and starts nothing (THR-234, THR-235)', async () => {
  const { hub, answers, start } = fakeHub();
  const result = afterTerms(hub, start);
  await dialog();
  press('Not now');
  expect(await result).toMatchObject({ ok: false, error: { code: 'FORBIDDEN' } });
  expect(answers).toEqual([{ device: 'd1', program: 'codex', revision: 'r1', answer: 'not_now' }]);
  expect(start).toHaveBeenCalledTimes(1);
});

it('a computer that the hub does not know keeps its answer here, also when the hub is away later', async () => {
  const { hub, answers, fail } = fakeHub();
  const here = { device: null, program: 'codex' } as const;
  const first = confirmHere(hub, here, localStorage);
  expect((await dialog()).textContent).toContain('Use Codex on this computer?');
  press('Confirm');
  expect(await first).toEqual({ ok: true, value: true });
  expect(answers).toEqual([]);
  expect(await confirmHere(hub, here, localStorage)).toEqual({ ok: true, value: true });
  fail({ code: 'unreachable', message: 'The hub did not answer.' });
  expect((await confirmHere(hub, here, localStorage)).ok).toBe(true);
  expect((await confirmHere(hub, { device: null, program: 'grok' }, localStorage)).ok).toBe(false);
});

it('an older hub, which has no confirmation, stops nothing', async () => {
  const { hub, fail } = fakeHub();
  fail({ code: 'unserved', message: 'Older hub' });
  expect((await confirmHere(hub, { device: 'd1', program: 'codex' }, null)).ok).toBe(true);
});

it('a prompt to a thread from before the confirmation waits for it too', async () => {
  const { hub, answers } = fakeHub();
  const sent = remoteCodeApi(hub).prompt({ command: 'c1', thread: 't1', prompt: 'Synthetic prompt' }, undefined, { device: 'd1', program: 'codex' });
  await dialog();
  press('Not now');
  expect(await sent).toMatchObject({ ok: false, error: { code: 'FORBIDDEN' } });
  expect(answers).toHaveLength(1);
});

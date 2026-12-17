// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import type { CallResult, LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, type Action } from '$lib/agent-threads/live/run';
import { draftCatalogue, FIRST_CHOICE } from './choice';
import DraftThread from './DraftThread.svelte';
import { ThreadDraft } from './thread-draft.svelte';
// The runner's answer to `models` on a Mac with Claude Code and Codex: `anima agents models --json` (daemon 0.10.72),
// put in the socket's `outcome` form. Claude Code lists its own "default".
import REAL_MODELS_ANSWER from './real-models-answer.json';

let app: ReturnType<typeof mount> | undefined;

beforeAll(() => {
  window.matchMedia = (query: string) => ({ matches: false, media: query, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
  Element.prototype.scrollTo ??= () => undefined;
  URL.createObjectURL ??= () => 'blob:draft-image';
  URL.revokeObjectURL ??= () => undefined;
  globalThis.ResizeObserver ??= class {
    observe = (): undefined => undefined;
    unobserve = (): undefined => undefined;
    disconnect = (): undefined => undefined;
  };
});

it('pastes an image and a file before the thread exists and keeps them if the first send fails', async () => {
  const calls: Action[] = [];
  const onStarted = vi.fn<(thread: string) => void>();
  let starts = 0;
  const live = {
    call: (action: Action): Promise<CallResult> => {
      calls.push(action);
      if (action.call === 'attach') return Promise.resolve({ ok: true, outcome: { outcome: 'attached', id: action.name, received: action.size } });
      if (action.call === 'projects') return Promise.resolve({ ok: true, outcome: { outcome: 'projects', projects: [] } });
      if (action.call === 'start') {
        starts += 1;
        if (starts === 1) return Promise.resolve({ ok: false, words: 'Code could not start the agent.' });
        return Promise.resolve({ ok: true, outcome: { outcome: 'started', thread: 'new-thread' } });
      }
      return Promise.resolve({ ok: true, outcome: { outcome: 'ok' } });
    },
  } as unknown as LiveThreads;
  app = mount(DraftThread, { target: document.body, props: { draft: new ThreadDraft(null), live, projects: [], onStarted } });
  flushSync();

  const event = new Event('paste', { bubbles: true, cancelable: true });
  const png = Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAACklEQVR4nGMAAQAABQABDQottAAAAABJRU5ErkJggg=='), (byte) => byte.charCodeAt(0));
  const image = new File([png], 'shot.png', { type: 'image/png' });
  const file = new File(['abc'], 'notes.txt', { type: 'text/plain' });
  Object.defineProperty(event, 'clipboardData', { value: { files: [image, file], getData: () => '' } });
  document.querySelector('[role="textbox"][contenteditable="true"]')?.dispatchEvent(event);
  await vi.waitFor(() => expect(document.querySelector('button[aria-label="Remove shot.png"]')).not.toBeNull());

  const submit = document.querySelector<HTMLButtonElement>('button[aria-label="Submit message"]');
  await vi.waitFor(() => expect(submit?.getAttribute('aria-disabled')).toBe('false'));
  submit?.click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Code could not start the agent.'));
  expect(document.querySelector('button[aria-label="Remove shot.png"]')).not.toBeNull();
  expect(document.querySelector('button[aria-label="Remove notes.txt"]')).not.toBeNull();
  [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Retry')?.click();
  await vi.waitFor(() => expect(onStarted).toHaveBeenCalledWith('new-thread'));
  const uploads = calls.filter((call) => call.call === 'attach');
  expect(uploads).toMatchObject([
    { draft: true, name: 'shot.png', mime: 'image/png' },
    { draft: true, name: 'notes.txt', mime: 'text/plain', bytes: 'YWJj', thread: uploads[0]?.thread },
  ]);
  const startCalls = calls.filter((call) => call.call === 'start');
  expect(startCalls).toHaveLength(2);
  for (const call of startCalls) expect(call).toMatchObject({ draft: uploads[0]?.thread, attachments: ['shot.png', 'notes.txt'], prompt: '' });
});

afterEach(() => {
  if (app) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

/** A runner that answers `models` as this Mac's did, through the page's own reading of the answer; `silent` never answers. */
function realRunner(calls: Action[], silent = false, modelAnswer = (): unknown => REAL_MODELS_ANSWER): LiveThreads {
  return {
    call: (action: Action) => {
      calls.push(action);
      if (silent) return new Promise(() => undefined);
      const outcome = action.call === 'models' ? outcomeFrom(modelAnswer()) : { outcome: 'ok' as const };
      return Promise.resolve(outcome === null ? { ok: false, words: 'did not read' } : { ok: true, outcome });
    },
  } as unknown as LiveThreads;
}

async function openPage(live: LiveThreads): Promise<void> {
  app = mount(DraftThread, { target: document.body, props: { draft: new ThreadDraft('/work/anima'), live, projects: [], onStarted: () => undefined } });
  flushSync();
  await tick();
  await tick();
  flushSync();
}

function togglePicker(): void {
  document.querySelector<HTMLButtonElement>('button[aria-haspopup="dialog"]')?.click();
  flushSync();
}

it("lists this Mac's real models in the draft page's picker, Claude Code's own default once", async () => {
  const calls: Action[] = [];
  await openPage(realRunner(calls));
  togglePicker();
  const names = [...document.querySelectorAll('[role="option"] .name')].map((row) => row.firstChild?.textContent);
  expect(names).toContain('Opus 5.5');
  expect(names.filter((name) => name?.includes('Default') || name?.includes('default'))).toHaveLength(1);
  expect(document.body.textContent).not.toContain('Grok listed no models.');
  document.querySelector<HTMLButtonElement>('button[aria-label="Grok"]')?.click();
  flushSync();
  expect(document.body.textContent).toContain('Grok listed no models.');
  document.querySelector<HTMLButtonElement>('button[aria-label="Codex"]')?.click();
  flushSync();
  expect(document.body.textContent).not.toContain('Grok listed no models.');
});

it('asks for the models again each time the picker opens, and keeps the list shown meanwhile', async () => {
  const calls: Action[] = [];
  await openPage(realRunner(calls));
  togglePicker();
  togglePicker();
  togglePicker();
  expect(calls.filter((call) => call.call === 'models')).toHaveLength(3);
  expect(document.querySelectorAll('[role="option"]').length).toBeGreaterThan(2);
});

it('shows the selected provider’s runner status and refreshes it on Retry', async () => {
  const calls: Action[] = [];
  const missing = { program: 'grok', state: 'missing' };
  const failed = { program: 'grok', state: 'failed', reason: 'The program ended before it answered.' };
  let program: { program: string; state: string; reason?: string } = failed;
  await openPage(realRunner(calls, false, () => ({ ...REAL_MODELS_ANSWER, programs: [program] })));
  togglePicker();
  expect(document.body.textContent).not.toContain(failed.reason);

  document.querySelector<HTMLButtonElement>('button[aria-label="Grok"]')?.click();
  await tick();
  expect(document.querySelector('.notice')?.textContent).toContain(failed.reason);
  const retry = document.querySelector<HTMLButtonElement>('.notice button');
  expect(retry?.textContent).toBe('Retry');
  const asked = calls.filter((call) => call.call === 'models').length;

  program = missing;
  retry?.click();
  await tick();
  flushSync();
  expect(calls.filter((call) => call.call === 'models')).toHaveLength(asked + 1);
  expect(document.querySelector('.notice')?.textContent).toContain('The runner could not find Grok on this device.');
});

it('counts the seconds while the runner does not answer', async () => {
  vi.useFakeTimers();
  try {
    await openPage(realRunner([], true));
    togglePicker();
    vi.advanceTimersByTime(4000);
    flushSync();
    expect(document.querySelector('.notice')?.textContent).toMatch(/Models load when the programs answer\.\s*Waited 4 s/);
  } finally {
    vi.useRealTimers();
  }
});

it('offers Ultra for a Codex model that lists it, and only there (the runner takes "ultra" since threads/codex-rollout-items)', () => {
  const answer = outcomeFrom(REAL_MODELS_ANSWER);
  if (answer?.outcome !== 'models') throw new Error('the capture did not read');
  const { catalogue } = draftCatalogue(FIRST_CHOICE, { state: 'listed', lists: answer.models });
  const levels = (id: string) => catalogue.models.find((model) => model.id === id)?.efforts.map((effort) => effort.label);
  expect(levels('gpt-6.2-sol')).toEqual(['Low', 'Medium', 'High', 'Extra High', 'Max', 'Ultra']);
  expect(catalogue.models.filter((model) => model.provider === 'claude_code').flatMap((model) => model.efforts.map((effort) => effort.id))).not.toContain('ultra');
});

it('groups models explicitly reported as legacy under Show more', async () => {
  await openPage(realRunner([], false, () => ({ outcome: 'models', models: [{
    program: 'codex',
    models: [
      { value: 'current', name: 'Current model', efforts: [] },
      { value: 'legacy', name: 'Earlier model', efforts: [], legacy: true },
      { value: 'unclassified', name: 'Unclassified model', efforts: [], legacy: 'true' },
    ],
  }] })));
  togglePicker();
  document.querySelector<HTMLButtonElement>('button[aria-label="Codex"]')?.click();
  flushSync();
  const options = () => [...document.querySelectorAll<HTMLElement>('[role="option"]')];
  const option = (name: string) => options().find((row) => row.textContent?.trim().startsWith(name));
  expect(option('Current model')).toBeDefined();
  expect(option('Unclassified model')).toBeDefined();
  expect(option('Earlier model')).toBeUndefined();
  (option('Show more') ?? expect.fail('Missing Show more')).click();
  flushSync();
  expect(option('Earlier model')).toBeDefined();
  (option('Show less') ?? expect.fail('Missing Show less')).click();
  flushSync();
  expect(option('Earlier model')).toBeUndefined();
});

it('shows the handoff in the editable prompt without starting a thread', async () => {
  const calls: Action[] = [];
  const draft = new ThreadDraft('/work/anima');
  draft.choice = { program: 'codex', model: 'gemma', mode: 'ask', effort: null, localOrigin: 'https://hub.example.test' };
  draft.handoff = 'Recent conversation for context only\n\nUser: Check the lock';
  app = mount(DraftThread, { target: document.body, props: { draft, live: realRunner(calls), projects: [], onStarted: () => undefined } });
  flushSync();
  await tick();
  expect(document.querySelector('h1')?.textContent).toContain('Continue in Codex');
  expect(document.querySelector('[role="textbox"][contenteditable="true"]')?.textContent).toContain('Check the lock');
  expect(calls.some(({ call }) => call === 'start' || call === 'send')).toBe(false);
});

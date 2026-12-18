// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import type { Action, RunRow } from '$lib/agent-threads/live/run';
import { begun, type LiveThread } from '$lib/agent-threads/live/timeline';
import { MODELS_WAITING } from '../../draft/choice';
import { CAN } from '../draft';
import ModelPicker from '../picker/ModelPicker.svelte';
import { catalogueOf } from './choice';
import { HANDOFF, handoffDraft } from './handoff';

const origin = 'https://hub.example.test';
const row: RunRow = {
  id: 'original', program: 'codex', folder: '/work/project', mode: 'full_access', model: 'qwen', localModel: true,
  state: 'idle', session: null, title: 'Fix', started: new Date(0), ended: null, open: [],
};
const thread: LiveThread = {
  ...begun(row, new Date(0)),
  entries: [
    { kind: 'prompt', at: null, text: 'Fix it', images: 1 },
    { kind: 'reasoning', at: null, text: 'private reasoning' },
    { kind: 'notice', at: null, text: 'internal notice' },
    { kind: 'reply', at: null, text: 'Check the lock' },
  ],
};

it('opens an editable supervised draft and starts only with the reviewed text in the same project', async () => {
  const draft = handoffDraft(thread, 'claude_code', 'gemma', origin) ?? expect.fail('missing draft');
  expect(draft.handoff).toBe('Recent conversation for context only\n\nUser: Fix it\n\nCodex: Check the lock\n\nNext request\n');
  const calls: Action[] = [];
  const engine = draft.engine((action) => {
    calls.push(action);
    if (action.call === 'folder') return Promise.resolve({ ok: true, outcome: { outcome: 'folder', notice: [] } });
    return Promise.resolve({ ok: true, outcome: { outcome: 'started', thread: 'new' } });
  }, () => undefined, MODELS_WAITING);
  expect(calls).toEqual([]);
  await engine.send({ prompt: 'Review the lock', attachments: [] });
  expect(calls).toEqual([
    { call: 'folder', folder: row.folder },
    { call: 'start', program: 'claude_code', folder: row.folder, mode: 'ask', effort: null, model: null,
      provider_address: { local: { origin, model: 'gemma' } }, prompt: 'Review the lock' },
  ]);
});

it('refuses working threads, children and same-runner handoffs', () => {
  expect(handoffDraft(thread, 'codex', 'qwen', origin)).toBeNull();
  expect(handoffDraft({ ...thread, row: { ...row, state: 'working' } }, 'claude_code', 'qwen', origin)).toBeNull();
  expect(handoffDraft({ ...thread, row: { ...row, parent: 'root' } }, 'claude_code', 'qwen', origin)).toBeNull();
});

let app: ReturnType<typeof mount> | undefined;
beforeAll(() => {
  window.matchMedia = (query: string) => ({ matches: false, media: query }) as MediaQueryList;
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
});
afterEach(async () => {
  if (app) await unmount(app);
  document.body.replaceChildren();
});

it.each([
  ['codex', 'claude_code', 'Claude Code', false],
  ['claude_code', 'codex', 'Codex', true],
] as const)('probes the destination tools before opening a draft from %s', async (program, target, label, codex) => {
  const { catalogue, choice } = catalogueOf({ ...row, program }, true);
  const check = vi.fn<(codex: boolean) => Promise<boolean>>().mockResolvedValueOnce(false).mockResolvedValueOnce(true);
  const models = catalogue.models.map((model) => ({ ...model, local: { check, chat: () => undefined } }));
  const open = vi.fn();
  const onChange = vi.fn();
  app = mount(ModelPicker, {
    target: document.body, context: new Map([[HANDOFF, () => open]]),
    props: { catalogue: { ...catalogue, models }, value: choice, can: CAN, open: true, onChange },
  });
  flushSync();
  const button = [...document.querySelectorAll('button')].find((node) => node.textContent.includes('Continue in ' + label)) ?? expect.fail(label);
  button.click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Tool check failed'));
  expect(open).not.toHaveBeenCalled();
  button.click();
  await vi.waitFor(() => expect(open).toHaveBeenCalledWith(target, row.model));
  expect(check.mock.calls).toEqual([[codex], [codex]]);
  expect(onChange).not.toHaveBeenCalled();
});

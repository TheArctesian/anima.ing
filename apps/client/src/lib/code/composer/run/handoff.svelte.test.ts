// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import type { Action, RunRow } from '$lib/agent-threads/live/run';
import { begun, type LiveThread } from '$lib/agent-threads/live/timeline';
import { MODELS_WAITING } from '../../draft/choice';
import { CAN } from '../draft';
import ModelPicker from '../picker/ModelPicker.svelte';
import { catalogueOf } from './choice';
import { HANDOFF, handoffDraft, HandoffLinks } from './handoff';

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
  const draft = handoffDraft(thread, 'claude_code', 'gemma', { origin }) ?? expect.fail('missing draft');
  expect(draft.handoff).toBe('Conversation for context only\n\nUser: Fix it\n\nCodex: Check the lock\n\nNext request\n');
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
  expect(handoffDraft(thread, 'codex', 'qwen', { origin })).toBeNull();
  expect(handoffDraft({ ...thread, row: { ...row, state: 'working' } }, 'claude_code', 'qwen', { origin })).toBeNull();
  expect(handoffDraft({ ...thread, row: { ...row, parent: 'root' } }, 'claude_code', 'qwen', { origin })).toBeNull();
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

it('keeps all visible turns, long responses and indentation when moving from Claude Code', () => {
  const long = '    ' + '📎'.repeat(1400) + '\nlast line';
  const replies = Array.from({ length: 8 }, (_, index) => ({ kind: 'reply' as const, at: null, text: index === 0 ? long : String(index) }));
  const draft = handoffDraft({
    ...thread, row: { ...row, program: 'claude_code' }, entries: [...replies, ...thread.entries], dropped: 2,
  }, 'codex', 'gemma', { origin });
  expect(draft?.handoff).toEqual([
    'Conversation for context only', ...replies.map(({ text }) => 'Claude Code: ' + text),
    'User: Fix it', 'Claude Code: Check the lock', 'Next request\n',
  ].join('\n\n'));
  expect(draft?.handoffNotice).toContain('Earlier turns may be missing');
});

it('never silently clips a handoff or sends an oversized edit', async () => {
  const prompt = 'x'.repeat(120_001);
  const draft = handoffDraft({
    ...thread, entries: [...thread.entries, { kind: 'reply', at: null, text: prompt }],
  }, 'claude_code', 'gemma', { origin }) ?? expect.fail('missing draft');
  expect(draft.handoff).toBe('');
  expect(draft.handoffNotice).toContain('Nothing was copied');
  const call = vi.fn();
  const engine = draft.engine(call, () => undefined, MODELS_WAITING);
  expect(await engine.send({ prompt, attachments: [] })).toMatchObject({ ok: false });
  expect(call).not.toHaveBeenCalled();
});

it('links successful starts in both directions and carries each turn only once on the return trip', async () => {
  const open = vi.fn();
  const links = new HandoffLinks(open);
  const request = 'Please check permissions';
  const draft = handoffDraft(thread, 'claude_code', 'gemma', { origin, links, request }) ?? expect.fail();
  const prompt = draft.handoff ?? expect.fail();
  expect(prompt).toContain('Next request\n' + request);
  const child: LiveThread = {
    ...thread, row: { ...row, id: 'child', program: 'claude_code' },
    entries: [{ kind: 'prompt', at: null, text: prompt, images: 0 }, { kind: 'reply', at: null, text: 'Done' }],
  };
  const threads = new Map([[row.id, thread], ['child', child]]);
  const engine = draft.engine((action) => {
    if (action.call === 'folder') return Promise.resolve({ ok: true, outcome: { outcome: 'folder', notice: [] } });
    return Promise.resolve({ ok: true, outcome: { outcome: 'started', thread: 'child' } });
  }, open, MODELS_WAITING);
  expect(links.neighbours(row.id, threads)).toEqual([]);
  await engine.send({ prompt, attachments: [] });
  expect(open).toHaveBeenCalledWith('child');
  expect(links.neighbours(row.id, threads)).toEqual([{ source: false, row: child.row }]);
  expect(links.neighbours('child', threads)).toEqual([{ source: true, row }]);
  expect(new HandoffLinks(open).neighbours('child', threads)).toEqual([]);
  const back = handoffDraft(child, 'codex', 'qwen', { origin, links });
  expect(back?.handoff).toBe([
    'Conversation for context only', 'User: Fix it', 'Codex: Check the lock',
    'User: ' + request, 'Claude Code: Done', 'Next request\n',
  ].join('\n\n'));
});

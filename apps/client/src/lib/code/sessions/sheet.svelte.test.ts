// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '../screen.fixture';
import type { SessionContent, SessionsApi } from './api';
import { aReference, NODES } from './sessions.fixture';
import { SessionsState } from './sessions.svelte';
import SessionSheet from './SessionSheet.svelte';

vi.mock('motion', async (original) => (await import('../screen.fixture')).fakeMotion(original));

const showScreen = useScreen();

function open(answer: Omit<SessionContent, 'reference'>): ReturnType<typeof vi.fn> {
  const content = vi.fn(() => Promise.resolve({ ok: true as const, value: { reference: aReference(), ...answer } }));
  const sessions = new SessionsState({ references: () => Promise.resolve({ ok: true, value: { references: [aReference()], nodes: NODES, after: null } }), content } as unknown as SessionsApi);
  sessions.imported = [aReference()];
  sessions.nodes = NODES;
  showScreen(SessionSheet, { sessions });
  sessions.chosen = 'ref-1';
  flushSync();
  return content;
}

const dialog = (): string => document.querySelector('[role="dialog"]')?.textContent?.replace(/\s+/g, ' ') ?? '';

it('THR-288: a node that is down says so, and no content shows', async () => {
  open({ state: 'NODE_DOWN', entries: [], more: false });
  await vi.waitFor(() => expect(dialog()).toContain('On studio-mac, which is down'));
  expect(document.querySelectorAll('[aria-label="Content of the session"] li')).toHaveLength(0);
});

it('R-769: a node that does not share its sessions says so', async () => {
  open({ state: 'NOT_SHARED', entries: [], more: false });
  await vi.waitFor(() => expect(dialog()).toContain('Not shared on studio-mac'));
});

it('THR-288: the content of a node is drawn as text, never as markup, and reads on from its last entry', async () => {
  const content = open({ state: 'READ', more: true, entries: [
    { sequence: '1', content: { change: 'prompt', text: '<img src=x onerror="alert(1)">' } },
    { sequence: '2', content: { change: 'said', event: { kind: 'message', text: 'Done.' } } },
  ] });
  await vi.waitFor(() => expect(document.querySelectorAll('[aria-label="Content of the session"] li')).toHaveLength(2));
  expect(document.querySelector('[aria-label="Content of the session"] img')).toBeNull();
  expect(dialog()).toContain('<img src=x onerror="alert(1)">');
  [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Read more')?.click();
  await vi.waitFor(() => expect(content).toHaveBeenLastCalledWith('ref-1', '2'));
});

it('CH23 resumes with the original computer, program and local model and reuses the launch on retry', async () => {
  const reference = aReference({ localModel: '@ollama/demo:7b', program: 'codex' });
  const start = vi.fn().mockResolvedValueOnce({ ok: false, error: { message: 'Offline' } })
    .mockResolvedValueOnce({ ok: true, value: { state: 'claimed', cause: null } });
  const content = async () => ({ ok: true, value: { reference, state: 'READ', more: false, entries: [] } });
  const sessions = new SessionsState({ start, content, choices: async () => ({ ok: false }) } as unknown as SessionsApi);
  sessions.imported = [reference];
  sessions.chosen = reference.id;
  showScreen(SessionSheet, { sessions });
  flushSync();
  const prompt = document.querySelector<HTMLTextAreaElement>('[aria-label="Next prompt"]');
  if (!prompt) throw new Error('Missing next prompt');
  prompt.value = 'Review the changes';
  prompt.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  const button = [...document.querySelectorAll('button')].find((node) => node.textContent.trim() === 'Resume session');
  if (!button) throw new Error('Missing resume button');
  button.click();
  await vi.waitFor(() => expect(dialog()).toContain('Offline'));
  button.click();
  await vi.waitFor(() => expect(dialog()).toContain('The session starts'));
  expect(start.mock.calls[0]).toEqual(start.mock.calls[1]);
  expect(start).toHaveBeenCalledWith({
    launch: expect.any(String), device: reference.deviceId, project: reference.repository, program: 'codex',
    continues: reference.id, access: 'local_ask', localModel: reference.localModel, prompt: prompt.value,
  });
});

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

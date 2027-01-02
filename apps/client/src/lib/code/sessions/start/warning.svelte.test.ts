// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '../../screen.fixture';
import type { SessionsApi } from '../api';
import { SessionsState } from '../sessions.svelte';
import SessionStart from './SessionStart.svelte';
import { HUB_LOAD_COPY, HUB_LOAD_LINE } from './start';

const mocks = vi.hoisted(() => ({ hub: { request: () => Promise.resolve({ ok: false, error: { code: 'unserved', message: '' } }) } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (original) => (await import('../../screen.fixture')).fakeMotion(original));

const showScreen = useScreen();

it('THR-290, TH227: the short words of the hub warning show its whole text under the line, where a touch screen has no title', () => {
  const choices = vi.fn(() => Promise.resolve({ ok: true as const, value: { targets: [], hubProjects: [], projects: [], devices: [] } }));
  const sessions = new SessionsState({ choices } as unknown as SessionsApi);
  showScreen(SessionStart, { sessions });
  const words = [...document.querySelectorAll('button')].find((button) => button.textContent === HUB_LOAD_LINE);
  const copy = document.getElementById('hub-load-copy');
  expect(words?.getAttribute('aria-expanded')).toBe('false');
  expect(copy?.textContent).toBe(HUB_LOAD_COPY);
  expect(copy?.classList.contains('whole')).toBe(false);
  words?.click();
  flushSync();
  expect(words?.getAttribute('aria-expanded')).toBe('true');
  expect(copy?.classList.contains('whole')).toBe(true);
});

// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { SessionsApi } from '../api';
import { SessionsState } from '../sessions.svelte';
import SessionStart from './SessionStart.svelte';
import { HUB_LOAD_COPY, HUB_LOAD_LINE } from './start';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

it('THR-290, TH227: the short words of the hub warning show its whole text under the line, where a touch screen has no title', () => {
  const choices = vi.fn(() => Promise.resolve({ ok: true as const, value: { targets: [], hubProjects: [], projects: [], devices: [] } }));
  const sessions = new SessionsState({ choices } as unknown as SessionsApi);
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(SessionStart, { target, props: { sessions } });
  flushSync();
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

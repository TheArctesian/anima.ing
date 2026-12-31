// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import type { LiveEntry } from '$lib/agent-threads/live/timeline';
import TurnView from '../../timeline/TurnView.svelte';
import { turnsOf } from '../../timeline/turns';
import type { BotsApi } from '../api';
import { BotsState } from '../bots.svelte';
import DraftCard from './DraftCard.svelte';

// THR-295: the card of a bot draft opens the form New bot with the draft in it and makes no bot itself.

const at = (seconds: number): Date => new Date(Date.UTC(2026, 11, 16, 9, 0, seconds));
const RESULT = { draft: { name: 'nightly-tests', instructions: 'Fix the failing tests.' }, missing: ['repository', 'trigger'] };

let app: ReturnType<typeof mount> | undefined;

beforeAll(() => {
  window.matchMedia = (query: string) => ({ matches: false, media: query, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  globalThis.ResizeObserver ??= class {
    observe = (): undefined => undefined;
    unobserve = (): undefined => undefined;
    disconnect = (): undefined => undefined;
  };
});

afterEach(() => {
  if (app) void unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

function button(name: string): HTMLButtonElement | undefined {
  return [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === name);
}

it('Review in New bot opens the form with the draft in it and makes no bot', () => {
  const make = vi.fn();
  // A thread opened from a link can come before the list of bots: the review reads it, and the form opens on it.
  const list = vi.fn(() => Promise.resolve({ ok: true as const, value: { bots: [], nodes: new Map<string, string>() } }));
  const bots = new BotsState({ make, bots: list } as unknown as BotsApi, () => new Date(0), 'UTC');
  const seed = { name: 'nightly-tests', instructions: 'Fix the failing tests.', missing: ['repository', 'trigger'] } as const;
  app = mount(DraftCard, { target: document.body, props: { seed, bots } });
  expect(document.body.textContent).toContain('Still to choose: the repository and when it runs.');
  button('Review in New bot')?.click();
  flushSync();
  expect(bots.editing).toBe('new');
  expect(bots.seed).toBe(seed);
  expect(list).toHaveBeenCalledTimes(1);
  expect(make).not.toHaveBeenCalled();
});

it('a finished turn keeps the card of its draft under the answer, after the fold', () => {
  const entries: LiveEntry[] = [
    { kind: 'prompt', at: at(0), text: 'Make a bot that fixes the tests each night', images: 0 },
    {
      kind: 'tool', at: at(2), call: 'c2',
      tool: { name: 'mcp__anima__anima_bot_draft', kind: 'other', summary: '', input: '{}', patch: null, output: JSON.stringify(RESULT), failed: false },
    },
    { kind: 'reply', at: at(3), text: 'The draft is ready: choose the repository in the form.' },
    { kind: 'turn_end', at: at(3), stopped: false },
  ];
  const [turn] = turnsOf(entries, { streaming: '', asks: [], working: false });
  if (turn === undefined) throw new Error('no turn');
  app = mount(TurnView, { target: document.body, props: { turn, now: at(10), onDecide: () => undefined } });
  const card = document.querySelector('[aria-label="Bot draft"]');
  expect(card?.textContent).toContain('nightly-tests');
  expect(card?.textContent).toContain('Sign in to a hub to make this bot.');
  const answer = document.querySelector('.final');
  expect(answer?.compareDocumentPosition(card as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
});

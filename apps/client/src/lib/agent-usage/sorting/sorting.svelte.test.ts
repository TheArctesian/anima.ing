// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { sums } from '../agent-usage.fixture';
import ShareTable, { type ShareRow } from '../view/ShareTable.svelte';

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
  document.body.replaceChildren();
});

const MODELS: ShareRow[] = [
  { key: 'opus', name: 'Claude Code', detail: 'claude-opus-4', sums: sums({ sessions: 12, estimatedCostUsd: 9.3 }) },
  { key: 'codex', name: 'Codex', detail: 'gpt-5-codex', sums: sums({ sessions: 5, estimatedCostUsd: 3.1 }) },
  { key: 'nas', name: 'nas', sums: null },
];

const heading = (words: string) => [...document.querySelectorAll('thead th')].find((each) => each.textContent.trim() === words);
const click = (words: string) => {
  heading(words)?.querySelector('button')?.click();
  flushSync();
};
const firsts = () => [...document.querySelectorAll('tbody th')].map((each) => each.textContent.replace(/\s+/g, ' ').trim().slice(0, 13));
const caption = () => document.querySelector('caption')?.textContent;

it('AU-13: a heading sorts its table from the largest, again from the smallest; a line with no counts stands last', () => {
  app = mount(ShareTable, { target: document.body, props: { label: 'By model', note: '', head: 'Model', rows: MODELS, count: 'cost' } });
  expect(heading('Cost')?.hasAttribute('aria-sort')).toBe(false);
  click('Cost');
  click('Cost');
  expect(firsts()).toEqual(['Codex gpt-5-c', 'Claude Code c', 'nas']);
  expect(heading('Cost')?.getAttribute('aria-sort')).toBe('ascending');
  expect(caption()).toBe('By model, by Cost, smallest first');
});

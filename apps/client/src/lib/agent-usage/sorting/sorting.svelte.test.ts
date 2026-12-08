// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { SessionRow } from '../api';
import { sums } from '../agent-usage.fixture';
import SessionList from '../view/SessionList.svelte';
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

function session(id: string, repository: string, prompts: number, estimatedCostUsd: number | null): SessionRow {
  const device = { id: 'd-mac', name: 'mac-mini', os: 'MACOS', distribution: null } as const;
  return { ...sums({ prompts, estimatedCostUsd }), id, device, source: 'CODEX', model: 'gpt-5-codex', repository, startedAt: '2026-11-17T08:00:00Z', lastUseAt: `2026-11-17T09:0${id}:00Z`, recent: false };
}

const heading = (words: string) => [...document.querySelectorAll('thead th')].find((each) => each.textContent.trim() === words);
const click = (words: string) => {
  heading(words)?.querySelector('button')?.click();
  flushSync();
};
const firsts = () => [...document.querySelectorAll('tbody th')].map((each) => each.textContent.replace(/\s+/g, ' ').trim().slice(0, 13));
const caption = () => document.querySelector('caption')?.textContent;

it('AU-13: a heading sorts its table from the largest, again from the smallest; a line with no counts stands last', () => {
  app = mount(ShareTable, { target: document.body, props: { label: 'By program and model', note: '', head: 'Program', rows: MODELS, count: 'cost' } });
  expect(heading('Cost')?.hasAttribute('aria-sort')).toBe(false);
  click('Cost');
  click('Cost');
  expect(firsts()).toEqual(['Codex gpt-5-c', 'Claude Code c', 'nas']);
  expect(heading('Cost')?.getAttribute('aria-sort')).toBe('ascending');
  expect(caption()).toBe('By program and model, by Cost, smallest first');
});

it('AU-13: the sessions sort by a heading and say their order, in place of the newest use first', () => {
  const rows = [session('3', 'github.com/acme/anima', 4, null), session('2', 'github.com/acme/blog', 9, 0.5), session('1', 'github.com/acme/site', 1, 2)];
  app = mount(SessionList, { target: document.body, props: { rows, leftOut: 0, host: 'github.com/', now: Date.parse('2026-11-17T10:00:00Z') } });
  expect(caption()).toBe('Sessions, the newest use first');
  click('Prompts');
  expect(firsts()).toEqual(['acme/blog gpt', 'acme/anima gp', 'acme/site gpt']);
  click('Repository and model');
  click('Repository and model');
  expect(firsts()).toEqual(['acme/site gpt', 'acme/blog gpt', 'acme/anima gp']);
  expect(document.body.textContent).toContain('by Repository and model, Z to A; Recent: used in the last 30 minutes');
});

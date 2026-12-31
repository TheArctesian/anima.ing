// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { usageDialog } from '$lib/agent-usage/modal/dialog.svelte';
import { DEFAULT_QUERY } from '$lib/agent-usage/query';
import Page from './+page.svelte';

const mocks = vi.hoisted(() => ({ search: '', goto: vi.fn(() => Promise.resolve()) }));

vi.mock('$app/navigation', () => ({ goto: mocks.goto }));
vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
vi.mock('$app/state', () => ({ page: { get url() { return new URL(`https://hub.test/agents/usage${mocks.search}`); } } }));

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  usageDialog.hide();
  usageDialog.choose(DEFAULT_QUERY);
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  mocks.goto.mockClear();
});

function visit(search: string): void {
  mocks.search = search;
  app = mount(Page, { target: document.body });
  flushSync();
}

it('AU-14: the address of the old page opens the dialog with the choices of its query, over Devices', () => {
  visit('?days=90&source=CODEX&repository=github.com%2Facme%2Fblog');
  expect(usageDialog.open).toBe(true);
  expect(usageDialog.query).toMatchObject({ days: 90, source: 'CODEX', repository: 'github.com/acme/blog' });
  expect(mocks.goto).toHaveBeenCalledWith('/devices', { replaceState: true, keepFocus: true });
});

it('AU-14: the address with no query keeps the last choices of the dialog', () => {
  usageDialog.choose({ ...DEFAULT_QUERY, count: 'tokens' });
  visit('');
  expect(usageDialog.open).toBe(true);
  expect(usageDialog.query.count).toBe('tokens');
  expect(mocks.goto).toHaveBeenCalledWith('/devices', { replaceState: true, keepFocus: true });
});

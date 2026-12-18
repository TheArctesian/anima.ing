import type { Page } from '@playwright/test';
import { readers, selectors, libraryPage, sites, type Entry, type Provider } from './pages.ts';

export class LoginRequired extends Error {}

export async function collect(page: Page, provider: Provider, start = sites[provider]) {
  const seen = new Set<string>();
  const rows = new Map<string, Entry>();
  let url: string | undefined = start;
  while (url) {
    if (!libraryPage(provider, new URL(url)) || seen.has(url) || seen.size >= 100) throw new Error('Unexpected pagination');
    seen.add(url);
    const result = await visit(page, provider, url);
    for (const row of result.entries) {
      if (!row.external_id || !row.title || rows.has(row.external_id)) throw new Error('Invalid or repeated record');
      rows.set(row.external_id, row);
    }
    if (rows.size > 2500) throw new Error('Library too large');
    url = result.next;
  }
  return Array.from(rows.values());
}

async function visit(page: Page, provider: Provider, url: string) {
  const response = await page.goto(url, { waitUntil: 'domcontentloaded' });
  if (response?.status() === 401 || !libraryPage(provider, new URL(page.url()))) throw new LoginRequired();
  if (!response?.ok()) throw new Error('Page unavailable');
  await waitForBooks(page, provider);
  // Audible streams the controls after the title rows. Don't treat a partial document as the last page.
  if (provider === 'Audible') await page.waitForLoadState('load', { timeout: 30000 });
  const complete = provider === 'Goodreads' && (await expandBooks(page));
  const entries = await page.locator(selectors[provider]).evaluateAll(readers[provider]);
  if (complete) return { entries, next: undefined };
  if (!entries.length) throw new Error('No recognizable rows');
  const next = await page.evaluate(
    () =>
      document.querySelector<HTMLAnchorElement>(
        'a[rel="next"], a.next_page, a.next, .bc-pagination-next a, .nextButton:not(.bc-button-disabled) a',
      )?.href,
  );
  if (!next) return { entries, next };
  const href = nextPage(provider, page.url(), next);
  await page.waitForTimeout(1500);
  return { entries, next: href };
}

function nextPage(provider: Provider, url: string, next: string) {
  const target = new URL(next);
  if (!libraryPage(provider, target)) throw new Error('Unexpected pagination');
  if (provider === 'Audible' || provider === 'Goodreads') {
    const current = new URL(url);
    if (current.pathname !== target.pathname) throw new Error('Library changed');
    if (provider === 'Audible') {
      const number = target.searchParams.get('page');
      if (!number || !/^\d+$/.test(number)) throw new Error('Missing page number');
      target.search = new URLSearchParams({ page: number }).toString();
    }
  }
  return target.href;
}

// The hidden pager keeps linking to page 2 after the last infinite-scroll batch.
// Refuse partial results if the site stalls or the account changes during a read.
async function expandBooks(page: Page) {
  const expected = Number((await page.title()).match(/\(([0-9,]+) books?\)/i)?.[1]?.replaceAll(',', ''));
  if (!expected) return false;
  if (expected > 2500) throw new Error('Library too large');
  const rows = page.locator(selectors.Goodreads);
  const start = page.url();
  for (let batch = 1; batch <= 100; batch++) {
    const count = await rows.count();
    if (page.url() !== start || count > expected) throw new Error('Library changed');
    if (count === expected) return true;
    if (await page.locator('a.next_page').isVisible()) return false;
    await page.waitForTimeout(1500);
    await page.keyboard.press('PageUp');
    await page.keyboard.press('End');
    await rows.nth(count).waitFor({ state: 'attached', timeout: 15000 });
  }
  throw new Error('Incomplete book list');
}

export class EmptyNotebook extends Error {}
export async function emptyNotebook(page: Page) {
  return page.getByText(/it looks like you haven[’']t created any notes/i).isVisible();
}

async function waitForBooks(page: Page, provider: Provider) {
  const login = page.locator('input[type="password"]:visible, form[name="signIn"]:visible');
  const list = page.locator(selectors[provider]).or(login);
  const candidates = provider === 'Kindle' ? list.or(page.getByText(/it looks like you haven[’']t created any notes/i)) : list;
  await candidates.first().waitFor({ state: 'attached', timeout: 15000 });
  if ((await login.count()) || !libraryPage(provider, new URL(page.url()))) throw new LoginRequired();
  if (provider === 'Kindle' && (await emptyNotebook(page))) throw new EmptyNotebook();
}

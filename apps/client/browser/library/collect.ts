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
  const login = 'input[type="password"], form[name="signIn"]';
  await page
    .locator(selectors[provider] + ', ' + login)
    .first()
    .waitFor({ state: 'attached', timeout: 15000 });
  if (await page.locator(login).count()) throw new LoginRequired();
  if (!libraryPage(provider, new URL(page.url()))) throw new LoginRequired();
  const entries = await page.locator(selectors[provider]).evaluateAll(readers[provider]);
  if (!entries.length) throw new Error('No recognizable rows');
  const next = await page.evaluate(
    () => document.querySelector<HTMLAnchorElement>('a[rel="next"], a.next_page, a.next, .bc-pagination-next a')?.href,
  );
  if (next) await page.waitForTimeout(1500);
  return { entries, next };
}

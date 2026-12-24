// Interactive smoke test. Use an ephemeral browser without a hub login.
import { chromium } from '@playwright/test';
import { libraryPage, readers, selectors, signInPages, type Provider } from './pages.ts';
import { setTimeout as sleep } from 'node:timers/promises';

import { emptyNotebook } from './collect.ts';

async function preview(provider: Provider) {
  if (!Object.hasOwn(signInPages, provider)) throw new Error('Unknown provider');
  const browser = await chromium.launch({ headless: false });
  try {
    const page = await browser.newPage({ acceptDownloads: false });
    await page.goto(signInPages[provider], { waitUntil: 'domcontentloaded' });
    console.log('Open the first library page after signing in. Only field counts will be reported.');
    const limit = Date.now() + 15 * 60_000;
    while (!page.isClosed() && Date.now() < limit) {
      await sleep(3000);
      if (page.isClosed() || !libraryPage(provider, new URL(page.url()))) continue;
      if (provider === 'Kindle' && (await emptyNotebook(page))) {
        console.log('Notebook has no annotated books.');
        return;
      }
      const list = page.locator(selectors[provider]).filter({ visible: true });
      if (!(await list.count())) continue;
      const entries = await list.evaluateAll(readers[provider]);
      const count = (key: keyof (typeof entries)[number]) => entries.filter((row) => !!row[key]).length;
      console.log({
        rows: entries.length,
        ids: count('external_id'),
        titles: count('title'),
        authors: count('author'),
        status: count('status'),
        dates: count('finished'),
        ratings: count('rating'),
        isbn: count('isbn'),
      });
      return;
    }
    throw new Error('No records');
  } finally {
    await browser.close();
  }
}
preview(process.argv[2] as Provider).catch(() => {
  console.error('No matching library rows confirmed. Check the site, connection or sign-in.');
  process.exitCode = 1;
});

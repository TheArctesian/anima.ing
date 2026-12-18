import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { chromium } from '@playwright/test';
import { collect, LoginRequired } from './collect.ts';
import { sites, type Provider, type Entry } from './pages.ts';

const samples: [Provider, string, Partial<Entry>][] = [
  [
    'Audible',
    '<div class="adbl-library-content-row" data-asin="A012345678"><h3><a>One</a></h3><a href="/author/a">Ada</a><span class="adbl-library-progress">Finished</span></div>',
    { external_id: 'A012345678', author: 'Ada', status: 'finished' },
  ],
  [
    'Goodreads',
    '<table><tr class="bookalike"><td class="field title"><a href="/book/show/42-one">One</a></td><td class="field rating"><i class="staticStar p10"></i></td><td class="field date_read"><span class="date_read_value">Feb 2, 2024</span></td></tr></table>',
    { external_id: '42', finished: '2024-02-02', rating: 1 },
  ],
  [
    'StoryGraph',
    '<div class="book-pane"><h3><a href="/books/uuid">One</a></h3></div>',
    { external_id: 'uuid', status: 'finished' },
  ],
  [
    'Kindle',
    '<div class="kp-notebook-library-each-book" id="asin"><h2>One</h2><p>By: Ada</p></div>',
    { external_id: 'asin', author: 'Ada' },
  ],
  [
    'Letterboxd',
    '<table><tr class="diary-entry-row" data-viewing-id="x"><td class="name"><a>One</a></td><td class="td-released">2020</td><td class="td-day"><a href="/me/films/diary/for/2025/04/03/">3</a></td></tr></table>',
    { external_id: 'x', released: 2020, finished: '2025-04-03' },
  ],
];
void test('local reading accounts', async (t) => {
  const browser = await chromium.launch();
  try {
    for (const [provider, body, want] of samples) {
      await t.test(provider, async () => {
        const page = await browser.newPage();
        await page.route('**/*', (r) => r.fulfill({ contentType: 'text/html', body }));
        const start = provider === 'Letterboxd' ? 'https://letterboxd.com/me/films/diary/' : sites[provider];
        const rows = await collect(page, provider, start);
        assert.equal(rows.length, 1);
        assert.deepEqual({ ...rows[0], title: 'One', ...want }, rows[0]);
        await page.close();
      });
    }
    await t.test('pagination, site boundaries and sign-in expiry', async () => {
      const page = await browser.newPage();
      let body = samples[0]?.[1] ?? '';
      await page.route('**/*', (r) =>
        r.fulfill({
          contentType: 'text/html',
          body: r.request().url().endsWith('?page=2') ? body.replace('A012345678', 'B012345678').split('<a rel')[0] : body,
        }),
      );
      body += '<a rel="next" href="?page=2">Next</a>';
      assert.equal((await collect(page, 'Audible')).length, 2);
      body = body.replace('?page=2', 'https://example.org/');
      await assert.rejects(collect(page, 'Audible'), /Unexpected pagination/);
      body = '<input type="password">';
      await assert.rejects(collect(page, 'Audible'), LoginRequired);
    });
  } finally {
    await browser.close();
  }
});

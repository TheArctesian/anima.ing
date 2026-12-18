import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { chromium } from '@playwright/test';
import { collect, LoginRequired, EmptyNotebook } from './collect.ts';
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

void test('Audible ignores cover links, tracking parameters and the disabled final pager', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    const visits: string[] = [];
    await page.route('**/*', (route) => {
      const url = new URL(route.request().url());
      visits.push(url.search);
      const last = url.searchParams.get('page') === '2';
      const href = '/pd/One/' + (last ? 'B012345678' : 'A012345678');
      const body = `<div class="adbl-library-content-row">
       <a href="${href}"><img alt="Cover"></a><ul><li><a href="${href}">One</a></li></ul>
       <span class="authorLabel"><a href="/author/test">Ada</a></span>
       <span class="bc-color-secondary bc-pub-hidden">Finished</span>
       <span class="bc-color-secondary">${last ? 'Finished' : '7h 22m left'}</span></div>
       <span class="nextButton ${last ? 'bc-button-disabled' : ''}"><a href="?page=2&ref=test">Next</a></span>`;
      return route.fulfill({ contentType: 'text/html', body });
    });
    const rows = await collect(page, 'Audible');
    assert.deepEqual(visits, ['', '?page=2']);
    assert.deepEqual(
      rows.map((r) => [r.title, r.author, r.status]),
      [
        ['One', 'Ada', 'reading'],
        ['One', 'Ada', 'finished'],
      ],
    );
  } finally {
    await browser.close();
  }
});

void test('Goodreads stops at the declared total despite a stale hidden link', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.route('**/*', (route) =>
      route.fulfill({
        contentType: 'text/html',
        body: `<title>My books (2 books)</title>
    <a hidden class="next_page" href="?page=2">next</a>
    <table id="books"><tbody><tr class="bookalike"><td class="field title"><a href="/book/show/1">One</a></td>
    <td class="field date_read"><span class="date_read_value">Jan 2025</span></td></tr></tbody></table>
    <script>document.addEventListener('keydown',e=>{if(e.key==='End') document.querySelector('tbody').insertAdjacentHTML('beforeend',
    '<tr class="bookalike"><td class="field title"><a href="/book/show/2">Two</a></td></tr>')})</script>`,
      }),
    );
    const rows = await collect(page, 'Goodreads');
    assert.deepEqual(
      rows.map((r) => r.external_id),
      ['1', '2'],
    );
    assert.equal(rows[0]?.finished, undefined);
  } finally {
    await browser.close();
  }
});

void test('Kindle distinguishes an empty notebook from an expired login', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.route('**/*', (r) =>
      r.fulfill({
        contentType: 'text/html',
        body: '<meta charset="utf-8"><div hidden><input type="password"></div><p>It looks like you haven’t created any notes just yet.</p>',
      }),
    );
    await assert.rejects(collect(page, 'Kindle'), EmptyNotebook);
  } finally {
    await browser.close();
  }
});

void test('Audible waits for the pager and reads plain titles and alternate links', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.route('**/*', async (route) => {
      if (route.request().resourceType() === 'script') {
        await new Promise((resolve) => setTimeout(resolve, 300));
        await route.fulfill({
          contentType: 'text/javascript',
          body: `document.body.insertAdjacentHTML('beforeend','<span class="nextButton"><a href="?page=2">Next</a></span>')`,
        });
        return;
      }
      const body = route.request().url().endsWith('page=2')
        ? '<div class="adbl-library-content-row"><a href="/ac/book/C012345678">Alternate</a></div>'
        : '<div class="adbl-library-content-row" data-asin="D012345678"><ul><li><span class="bc-size-headline3">Plain</span></li></ul></div><script async src="/pager.js"></script>';
      await route.fulfill({ contentType: 'text/html', body });
    });
    const books = await collect(page, 'Audible');
    assert.deepEqual(
      books.map((b) => [b.title, b.external_id]),
      [
        ['Plain', 'D012345678'],
        ['Alternate', 'C012345678'],
      ],
    );
  } finally {
    await browser.close();
  }
});

void test('Letterboxd uses viewing identity for repeat watches in the current diary layout', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    const rows = ['02', '03'].map(
      (day) => `<tr class="diary-entry-row" data-viewing-id="watch-${day}">
   <td class="col-daydate"><a href="/me/diary/films/for/2025/04/${day}/">${day}</a></td>
   <td class="col-production"><h2 class="primaryname"><a href="/film/one/">One</a></h2></td>
   <td class="col-releaseyear">1960</td></tr>`,
    );
    await page.route('**/*', (r) => r.fulfill({ contentType: 'text/html', body: '<table>' + rows.join('') + '</table>' }));
    const films = await collect(page, 'Letterboxd', 'https://letterboxd.com/me/diary/');
    assert.deepEqual(
      films.map((f) => [f.external_id, f.title, f.released, f.finished]),
      [
        ['watch-02', 'One', 1960, '2025-04-02'],
        ['watch-03', 'One', 1960, '2025-04-03'],
      ],
    );
  } finally {
    await browser.close();
  }
});

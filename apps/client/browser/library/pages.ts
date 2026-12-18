// Only visible library metadata crosses the browser boundary. Never read browser storage.
export const sites = {
  Audible: 'https://www.audible.com/library/titles',
  Goodreads: 'https://www.goodreads.com/review/list',
  StoryGraph: 'https://app.thestorygraph.com/books-read',
  Kindle: 'https://read.amazon.com/notebook',
  Letterboxd: 'https://letterboxd.com/diary/',
};
// Some services only expose the library under an account-specific path.
export const signInPages = {
  ...sites,
  StoryGraph: 'https://app.thestorygraph.com/users/sign_in',
  Letterboxd: 'https://letterboxd.com/',
};
export type Provider = keyof typeof sites;
export interface Entry {
  external_id: string;
  title: string;
  author: string;
  status?: string;
  rating?: number;
  finished?: string;
  released?: number;
  isbn?: string;
}

export function libraryPage(provider: Provider, url: URL) {
  if (url.origin !== new URL(sites[provider]).origin || url.username || url.password) return false;
  switch (provider) {
    case 'Audible':
      return /^\/library(\/titles)?\/?$/.test(url.pathname);
    case 'Goodreads':
      return /^\/review\/list(\/\d+[\w.-]*)?\/?$/.test(url.pathname);
    case 'StoryGraph':
      return /^\/books-read(\/[\w-]+)?\/?$/.test(url.pathname);
    case 'Kindle':
      return /^\/notebook\/?$/.test(url.pathname);
    case 'Letterboxd':
      return /^\/[\w-]+\/(?:films\/)?diary\/(page\/\d+\/)?$/.test(url.pathname);
  }
}

// Executed by Playwright in an isolated browser profile. Keep functions self-contained.
export const selectors = {
  Audible: '.adbl-library-content-row, .bc-list-item.productListItem, [id^="adbl-library-content-row-"]',
  Goodreads: '#booksBody tr.book, tr.bookalike',
  StoryGraph: '.book-pane, .book-pane-content:not(.book-pane .book-pane-content)',
  Kindle: '.kp-notebook-library-each-book',
  Letterboxd: 'tr.diary-entry-row',
};

function audible(elements: Element[]): Entry[] {
  const clean = (s?: string | null) => s?.replace(/\s+/g, ' ').trim() ?? '';
  return elements.map((el) => {
    const text = (selector: string) => clean(el.querySelector(selector)?.textContent);
    const link = (selector: string) => el.querySelector(selector)?.getAttribute('href') ?? '';

    const a = 'a[href*="/pd/"], a[href*="/ac/"]';
    const title = Array.from(el.querySelectorAll(a), (x) => clean(x.textContent)).find(Boolean);
    const asin =
      el.getAttribute('data-asin') ||
      el.querySelector('[data-asin]')?.getAttribute('data-asin') ||
      link(a).match(/\/([A-Z0-9]{10})(?:[/?#]|$)/)?.[1];
    const progress =
      Array.from(
        el.querySelectorAll(
          '.bc-progress-bar-label, .adbl-library-progress, [data-testid="progress"], span.bc-color-secondary:not(.bc-pub-hidden)',
        ),
        (x) => clean(x.textContent),
      ).find((s) => /^(finished|completed|(?:[0-9]+[hms]\s*)+ left)$/i.test(s)) ?? '';
    const authors = el.querySelectorAll('.authorLabel a');
    return {
      external_id: asin ?? '',
      title: title || text('li .bc-size-headline3, h3 a, .bc-heading a, .adbl-library-content-title'),
      author: Array.from(authors.length ? authors : el.querySelectorAll('a[href*="/author/"], a[href*="searchAuthor="]'), (x) =>
        clean(x.textContent),
      ).join(', '),
      status: /^(finished|completed)$/i.test(progress) ? 'finished' : /\bleft\b/i.test(progress) ? 'reading' : undefined,
    };
  });
}

function goodreads(elements: Element[]): Entry[] {
  const clean = (s?: string | null) => s?.replace(/\s+/g, ' ').trim() ?? '';
  const day = (s: string) => {
    if (/^\d{4}-\d\d-\d\d/.test(s)) return s.slice(0, 10);
    if (!/^[A-Za-z]+ \d{1,2}, \d{4}$/.test(s)) return undefined;
    const n = Date.parse(s + ' UTC');
    return Number.isFinite(n) ? new Date(n).toISOString().slice(0, 10) : undefined;
  };
  return elements.map((el) => {
    const text = (selector: string) => clean(el.querySelector(selector)?.textContent);
    const link = (selector: string) => el.querySelector(selector)?.getAttribute('href') ?? '';

    const a = '.field.title a[href*="/book/show/"]';
    const stars = el.querySelectorAll('.field.rating .staticStar.p10, .field.rating .star.on').length;
    const shelf = text('.field.shelves .value');
    const finished = day(text('.field.date_read .date_read_value') || text('.field.date_read .value'));
    const raw = text('.field.isbn13 .value') || text('.field.isbn .value');
    return {
      external_id: link(a).match(/book\/show\/(\d+)/)?.[1] ?? '',
      title: text(a),
      author: text('.field.author a'),
      isbn: /^[\dX-]{10,17}$/.test(raw) ? raw : undefined,
      rating: stars || undefined,
      finished,
      status: finished
        ? 'finished'
        : /currently-reading/.test(shelf)
          ? 'reading'
          : /to-read/.test(shelf)
            ? 'unread'
            : /(^|,\s*)read(,|$)/.test(shelf)
              ? 'finished'
              : undefined,
    };
  });
}

function storygraph(elements: Element[]): Entry[] {
  const clean = (s?: string | null) => s?.replace(/\s+/g, ' ').trim() ?? '';
  return elements.map((el) => {
    const text = (selector: string) => clean(el.querySelector(selector)?.textContent);
    const link = (selector: string) => el.querySelector(selector)?.getAttribute('href') ?? '';

    const a = 'a[href*="/books/"]';
    return {
      external_id: link(a).match(/books\/([\w-]+)/)?.[1] ?? '',
      title: text('.book-title-author a, h3 a') || text(a),
      author: text('a[href*="/authors/"]'),
      status: 'finished',
    };
  });
}

function kindle(elements: Element[]): Entry[] {
  const clean = (s?: string | null) => s?.replace(/\s+/g, ' ').trim() ?? '';
  return elements.map((el) => {
    const text = (selector: string) => clean(el.querySelector(selector)?.textContent);

    return { external_id: el.id, title: text('h2'), author: text('p.kp-notebook-searchable, p').replace(/^By:\s*/i, '') };
  });
}

function letterboxd(elements: Element[]): Entry[] {
  const clean = (s?: string | null) => s?.replace(/\s+/g, ' ').trim() ?? '';
  return elements.map((el) => {
    const text = (selector: string) => clean(el.querySelector(selector)?.textContent);
    const link = (selector: string) => el.querySelector(selector)?.getAttribute('href') ?? '';

    const date = link('.col-daydate a, td.td-day a, .daydate a').match(/diary\/(?:films\/)?for\/(\d{4}\/\d\d\/\d\d)/)?.[1];
    return {
      external_id: el.getAttribute('data-viewing-id') || el.id,
      title: text('.col-production .primaryname a, .td-film-details h2 a, .headline-3 a, .name a'),
      author: '',
      released: Number(text('.col-releaseyear, .td-released span, .td-released')),
      finished: date?.replaceAll('/', '-'),
    };
  });
}
export const readers = { Audible: audible, Goodreads: goodreads, StoryGraph: storygraph, Kindle: kindle, Letterboxd: letterboxd };

import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

const book = {
  id: 'copy-one', workId: 'work', editionId: 'edition', revision: 1, title: 'Sea Glass', author: 'J. Dale',
  written: 1970, firstPublished: 1974, editionYear: 2010, approximate: false, origin: '', synopsis: '', notes: '',
  format: 'physical', spot: '', ownership: 'lent', personId: 'Morgan', lentOn: '2020-07-01', status: 'finished',
};
const passage = 'We followed the tide to the end of the beach.';

test.use({
  hasTouch: true, reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, { fixtures: loaded => ({ ...loaded, extensionsOn: ['library'] }) });
    await hub.signIn();
    await use(hub);
  },
});

async function shelf(page: Page) {
  const writes: string[] = [];
  await onOperations(page, ['LibraryRemind', 'LibraryAnnotate', 'LibrarySave'], async route => {
    writes.push(route.request().postData() ?? '');
    await route.fulfill({ json: { errors: [{ message: 'Read-only shelf' }] } });
  });
  await onOperations(page, ['LibraryList'], route => route.fulfill({ json: { data: { libraryBooks: [book] } } }));
  await onOperations(page, ['LibraryPlaces'], route => route.fulfill({ json: { data: { places: [] } } }));
  await onOperations(page, ['LibraryRegions'], route => route.fulfill({ json: { data: { libraryRegions: [] } } }));
  await onOperations(page, ['LibraryNotes'], route => route.fulfill({ json: { data: { libraryNotes: [] } } }));
  await onOperations(page, ['LibrarySearch'], route => route.fulfill({
    json: { data: { librarySearch: [{ copyId: book.id, locator: 'Page 42', excerpt: passage, score: 1 }] } },
  }));
  await page.goto('/library');
  await expect(page.getByText('1 of 1 copies')).toBeVisible();
  await expectPhoneFrame(page);
  await page.evaluate(async () => { await document.fonts.ready; });
  return writes;
}

async function capture(target: Locator, name: string) {
  await expect(target).toBeVisible();
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return box.left >= 0 && box.right <= innerWidth && [0.1, 0.9].every(y =>
      node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height * y)));
  })).toBe(true);
  // Native tap feedback can outlast the DOM change. Keep the last frame only after
  // two stable intervals, without overriding tap styles or hiding the focused control.
  const page = target.page();
  const shot = { scale: 'css', animations: 'disabled' } as const;
  const path = test.info().outputPath(name + '.png');
  let previous = await page.screenshot(shot);
  let stable = 0;
  await expect.poll(async () => {
    const current = await page.screenshot({ ...shot, path });
    stable = current.equals(previous) ? stable + 1 : 0;
    previous = current;
    return stable;
  }, { intervals: [180], timeout: 4000 }).toBe(2);
}

async function findLoan(page: Page) {
  await page.getByText('Search by idea', { exact: true }).tap();
  await page.getByRole('searchbox', { name: 'Concept' }).fill('shoreline');
  await page.getByRole('button', { name: 'Search by meaning' }).tap();
  const hit = page.getByRole('button', { name: 'Sea Glass Page 42' });
  await expect(page.getByText(passage, { exact: true })).toBeVisible();
  await capture(hit, 'idea');
  await hit.tap();
  const dialog = page.getByRole('dialog', { name: 'Library' });
  await expect(dialog.getByRole('heading', { name: book.title })).toBeVisible();
  await expect(dialog.getByText('Lent 2020-07-01 · Morgan')).toBeVisible();
  const remind = dialog.getByRole('button', { name: 'Set reminder' });
  await expect(remind).toBeDisabled();
  const date = dialog.getByLabel('Check on return');
  await date.fill('2021-01-01T12:00');
  await remind.tap();
  await capture(dialog.getByText('Choose a future time.'), 'past-date');
  await expect(date).toHaveValue('2021-01-01T12:00');
  await expect(date).toBeInViewport({ ratio: 1 });
  // The native segments live in browser chrome. Guard their available content
  // width here and review the rendered PM and picker together in past-date.png.
  const room = await date.evaluate(node => {
    const style = getComputedStyle(node);
    return node.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  });
  expect(room).toBeGreaterThanOrEqual(228);
  return dialog;
}

async function reviewHighlight(dialog: Locator) {
  await dialog.getByText('Add a passage or margin note').tap();
  await dialog.getByText('Import a Kindle clipping').tap();
  await dialog.getByLabel('My Clippings.txt').setInputFiles({
    name: 'My Clippings.txt', mimeType: 'text/plain',
    buffer: Buffer.from('Sea Glass\n- Your Highlight on Page 42 | Added today\n\n' + passage + '\n==========\n'),
  });
  const save = dialog.getByRole('button', { name: 'Save annotation' });
  await expect(save).toBeDisabled();
  await dialog.getByRole('button', { name: 'Review for this copy' }).tap();
  await expect(dialog.getByLabel('Page or chapter')).toHaveValue('Page 42');
  await expect(dialog.getByLabel('Printed passage')).toHaveValue(passage);
  await expect(dialog.getByLabel('Handwriting or note')).toHaveValue('');
  await expect(save).toBeEnabled();
  await capture(dialog.getByLabel('Printed passage'), 'review-highlight');
  await dialog.page().keyboard.press('Escape');
  await expect(dialog).toBeHidden();
}

async function reopenFromTimeline(page: Page) {
  await page.getByText('Search by idea', { exact: true }).tap();
  await page.getByRole('button', { name: 'Historical timeline' }).tap();
  const events = page.locator('.chronology button');
  await expect(events).toHaveText([
    /1970\s*Written\s*Sea Glass/, /1974\s*First published\s*Sea Glass/, /2010\s*Edition released\s*Sea Glass/,
  ]);
  await capture(events.nth(1), 'timeline');
  const titles = events.locator('span:last-child');
  await expect(titles).toHaveText(Array<string>(3).fill('Sea Glass · J. Dale'));
  expect(await titles.evaluateAll(nodes => nodes.map(node => {
    const text = document.createRange();
    text.selectNodeContents(node);
    return new Set(Array.from(text.getClientRects(), rect => Math.round(rect.top))).size;
  }))).toEqual([1, 1, 1]);
  await events.nth(1).tap();
  const dialog = page.getByRole('dialog', { name: 'Library' });
  await expect(dialog.getByRole('heading', { name: book.title })).toBeVisible();
  await expect(dialog.getByLabel('Check on return')).toHaveValue('');
  await expect(dialog.locator('.summary .jacket svg')).toBeVisible();
  await capture(dialog.locator('.summary'), 'reopened');
  const close = dialog.getByRole('button', { name: 'Close', exact: true });
  await expect(close).toBeInViewport({ ratio: 1 });
  expect(await close.evaluate(node => {
    const heading = node.closest('header')?.querySelector('h2')?.getBoundingClientRect();
    const box = node.getBoundingClientRect();
    return heading && heading.right <= box.left && box.top < heading.bottom && box.bottom > heading.top;
  })).toBe(true);
  await close.tap();
  await expect(dialog).toBeHidden();
  await expect(page.getByRole('button', { name: 'Show covers' })).toHaveAttribute('aria-pressed', 'true');
}

for (const width of [320, 390]) {
  test.describe('Phone Library at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: width === 320 ? 740 : 844 }, userAgent: width === 320 ? ANDROID : IPHONE });

    test('review a loan and a clipping without saving, then reopen the copy from its timeline', async ({ page, watch }) => {
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
      const writes = await shelf(page);
      const dialog = await findLoan(page);
      await reviewHighlight(dialog);
      await reopenFromTimeline(page);
      expect(writes).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { expect, test } from '../../test-hub';

const owner = 'independent-research-collective';
const name = owner + '/LongContext-Reasoner-Instruct-32B-Q4_K_M-GGUF';
const task = '<em>text-generation</em>';

async function search(page: Page, scale: number) {
  await page.addInitScript(() => {
    localStorage.setItem('anima.theme', innerWidth === 320 ? 'dark' : 'light');
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  });
  await onOperations(page, ['HostingLibrary'], route => route.fulfill({ json: { data: { libraryModels: [] } } }));
  await onOperations(page, ['HostingModelHubSettings'], route => route.fulfill({
    json: { data: { featuredModelRepositories: ['example/demo'], modelHubCommunitySearch: true, libraryModels: [] } },
  }));
  await onOperations(page, ['HostingModelHubSearch'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { scope: string } };
    const approved = { repository: 'example/demo', organisation: 'example', approved: true, featured: true,
      formats: ['GGUF'], downloads: 8200, likes: 300, task: 'text-generation', baseModel: null,
      licence: 'apache-2.0', createdAt: '2026-12-09T09:30:00Z' };
    const community = { ...approved, repository: name, organisation: owner, approved: false,
      featured: false, formats: ['GGUF', 'MLX'], task, baseModel: 'example/demo' };
    const repositories = variables.scope === 'COMMUNITY' ? [community, approved] : [approved];
    return route.fulfill({ json: { data: { modelHubSearch: { repositories, readAt: '2026-12-11T10:00:00Z', organisationsLeftOut: 0 } } } });
  });
  await page.goto('/hosting/hugging-face');
  await expect(page.getByText('example/demo', { exact: true }).last()).toBeVisible();
  await page.evaluate(async size => {
    document.documentElement.style.fontSize = String(size) + '%';
    await document.fonts.ready;
  }, scale);
  await page.getByRole('combobox', { name: 'Search scope' }).selectOption('COMMUNITY');
  await page.getByRole('searchbox').press('Enter');
  await expect(page.getByText(name, { exact: true })).toBeVisible();
}

async function fits(node: Locator) {
  await expect(node).toBeVisible();
  await node.evaluate(el => el.scrollIntoView({ block: 'center' }));
  await expect.poll(() => node.evaluate(el => {
    const r = el.getBoundingClientRect();
    return { width: el.scrollWidth - el.clientWidth, fits: r.left >= 0 && r.right <= innerWidth,
      touch: r.height >= 44 && r.width >= 44, hit: el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)) };
  }), { timeout: 2000, message: node.toString() }).toEqual({ width: 0, fits: true, touch: true, hit: true });
}

async function checkWarning(dialog: Locator, page: Page) {
  const warning = dialog.getByRole('note');
  const body = dialog.locator('.body');
  await expect(warning).toHaveText(`Unapproved source. A model from ${owner} may be unsafe to load. Continue only if you trust the publisher.`);
  expect(await body.evaluate(el => el.clientHeight)).toBeGreaterThanOrEqual(96);
  for (const block of ['start', 'end'] as const) {
    await warning.evaluate((el, edge) => el.scrollIntoView({ block: edge }), block);
    await expect(warning).toBeInViewport();
    const file = block === 'start' ? 'review.png' : 'review-end.png';
    await page.screenshot({ path: test.info().outputPath(file), scale: 'css', animations: 'disabled' });
    await expect(body).toHaveCSS('mask-image', 'none');
    await expect.poll(() => warning.evaluate((el, edge) => {
      const box = el.getBoundingClientRect();
      const scroll = el.closest('.body')?.getBoundingClientRect();
      return scroll && (edge === 'start' ? box.top >= scroll.top - 1 : box.bottom <= scroll.bottom + 1);
    }, block)).toBe(true);
  }
}

for (const [width, scale] of [[320, 200], [390, 150], [430, 100]] as const) {
  test.describe('Model discovery at ' + String(width) + 'px with ' + String(scale) + '% text', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height: width === 320 ? 640 : 844 } });

    test('publisher filtering and trust review preserve the repository and return focus', async ({ page, watch }) => {
      await search(page, scale);
      const featured = page.locator('summary').filter({ hasText: 'Featured by Anima' });
      await fits(featured);
      await featured.tap();
      await fits(page.getByRole('button', { name: 'Find example/demo' }));
      await featured.tap();
      const group = page.getByRole('radiogroup', { name: 'Publisher approval' });
      const filter = group.getByRole('radio', { name: /^Unapproved/ });
      const row = page.getByRole('button', { name: new RegExp(owner, 'u') });
      for (const radio of await group.getByRole('radio').all()) await fits(radio);
      await filter.tap();
      await expect(filter).toBeChecked();
      await expect(page.getByRole('listitem').filter({ hasText: 'example/demo' })).toHaveCount(0);
      await fits(row);
      await page.screenshot({ path: test.info().outputPath('results.png'), scale: 'css', animations: 'disabled' });
      await row.tap();
      const detail = page.getByRole('region', { name: 'Selected repository' });
      await expect(detail).toBeFocused();
      const sheet = page.getByRole('dialog', { name: 'Model', exact: true });
      const identifier = sheet.getByRole('heading', { name, exact: true });
      await expect(sheet).toHaveCSS('opacity', '1');
      await expect(identifier).toBeInViewport({ ratio: 0.95 });
      await page.screenshot({ path: test.info().outputPath('opened.png'), scale: 'css', animations: 'disabled' });
      expect(await sheet.evaluate(node => node.scrollWidth - node.clientWidth)).toBe(0);
      await fits(sheet.getByRole('button', { name: 'Close', exact: true }));
      await fits(sheet.getByRole('button', { name: 'Full details', exact: true }));
      await expect(detail.getByText('Unapproved publisher', { exact: true })).toBeVisible();
      await expect(detail.getByText(task, { exact: true })).toBeVisible();
      await expect(detail.locator('em')).toHaveCount(0);
      await fits(detail.getByRole('button', { name: 'Review repository' }));
      await page.screenshot({ path: test.info().outputPath('trust.png'), scale: 'css', animations: 'disabled' });
      const back = detail.getByRole('button', { name: 'Back to results' });
      await fits(back);
      await back.tap();
      await expect(detail).toBeHidden();
      await expect(row).toBeFocused();
      await expect(filter).toBeChecked();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const [width, height, scale] of [
  [320, 640, 200], [390, 844, 150], [430, 844, 100],
  [640, 320, 200], [844, 390, 150], [844, 430, 100],
] as const) {
  test.describe('Import at ' + String(width) + 'x' + String(height) + ' with ' + String(scale) + '% text', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height } });

    test('nested import keeps trust information reachable and cancels without adding', async ({ page, hub, watch }) => {
      await search(page, scale);
      let policyReads = 0;
      await onOperations(page, ['HostingModelSourcePolicy'], route => {
        policyReads += 1;
        const json = policyReads === 1
          ? { data: null, errors: [{ message: 'Source policy unavailable.', extensions: { code: 'UNAVAILABLE' } }] }
          : { data: { approvedModelSources: ['example'], modelPublisherApproval: 'BASE_MODEL' } };
        return route.fulfill({ json });
      });
      await page.getByRole('button', { name: new RegExp(owner, 'u') }).tap();
      const trigger = page.getByRole('button', { name: 'Review repository' });
      await trigger.tap();
      const dialog = page.getByRole('dialog', { name: 'Add a repository' });
      await expect(dialog).toHaveCSS('opacity', '1');
      const field = dialog.getByRole('textbox', { name: 'Hugging Face repository' });
      await expect(field).toHaveValue(name);
      const submit = dialog.getByRole('button', { name: 'Review repository' });
      await page.screenshot({ path: test.info().outputPath('form.png'), scale: 'css', animations: 'disabled' });
      if (height <= 430) await expect(dialog.locator('.body')).toHaveCSS('mask-image', 'none');
      await fits(dialog.getByRole('button', { name: 'Cancel' }));
      await fits(submit);
      await submit.tap();
      const heading = dialog.getByRole('heading', { name, exact: true });
      await expect(heading).toBeFocused();
      await expect(dialog.getByRole('alert')).toHaveText('Source policy unavailable.');
      await expect(dialog.getByRole('button', { name: 'Add to library' })).toBeDisabled();
      const retry = dialog.getByRole('button', { name: 'Read source policy again' });
      await fits(retry);
      await retry.tap();
      await checkWarning(dialog, page);
      expect(policyReads).toBe(2);
      await fits(dialog.getByRole('button', { name: 'Add unapproved repository' }));
      const sources = dialog.getByRole('button', { name: 'Approved organisations' });
      await fits(sources);
      await sources.tap();
      await expect(sources).toHaveAttribute('aria-expanded', 'true');
      await expect(dialog.getByText('example', { exact: true })).toBeVisible();
      expect(await dialog.locator('.body').evaluate(el => ({
        offset: el.scrollLeft, overflow: el.scrollWidth - el.clientWidth,
      }))).toEqual({ offset: 0, overflow: 0 });
      const edit = dialog.getByRole('button', { name: 'Back' });
      await fits(edit);
      await edit.tap();
      await expect(field).toHaveValue(name);
      await dialog.getByRole('button', { name: 'Cancel' }).tap();
      await expect(dialog).toBeHidden();
      await expect(trigger).toBeFocused();
      expect(hub.recording.where({ operation: 'HostingAddLibraryModel' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

async function refuseOnce(page: Page) {
  const attempts: unknown[] = [];
  await onOperations(page, ['HostingModelSourcePolicy'], route => route.fulfill({
    json: { data: { approvedModelSources: ['example'], modelPublisherApproval: 'BASE_MODEL' } },
  }));
  await onOperations(page, ['HostingAddLibraryModel'], route => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    attempts.push(variables);
    const json = attempts.length === 1
      ? { data: null, errors: [{ message: 'Library name already taken. Choose another name.', extensions: { code: 'CONFLICT' } }] }
      : { data: { addLibraryModel: { name: 'fern-2' } } };
    return route.fulfill({ json });
  });
  return attempts;
}

for (const [width, height, scale] of [[320, 640, 200], [390, 844, 150], [640, 320, 200]] as const) {
  test.describe('Recovery at ' + String(width) + 'x' + String(height) + ' with ' + String(scale) + '% text', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height } });

    test('refused import shows the error and keeps the repository for correction', async ({ page, hub, watch }) => {
      await search(page, scale);
      const attempts = await refuseOnce(page);
      const opener = page.getByRole('button', { name: 'Add repository', exact: true });
      await opener.tap();
      const dialog = page.getByRole('dialog', { name: 'Add a repository' });
      const repository = dialog.getByRole('textbox', { name: 'Hugging Face repository' });
      const library = dialog.getByRole('textbox', { name: 'Library name (optional)' });
      const review = dialog.getByRole('button', { name: 'Review repository' });
      const save = dialog.getByRole('button', { name: 'Add unapproved repository' });
      const alert = dialog.getByRole('alert');
      await repository.fill('invalid');
      await review.tap();
      await expect(repository).toHaveAttribute('aria-invalid', 'true');
      await expect(repository).toHaveAccessibleDescription(/organisation\/name/);
      await expect(alert).toBeFocused();
      expect(attempts).toHaveLength(0);
      await repository.fill(name);
      await expect(alert).toHaveCount(0);
      await library.fill('fern');
      await review.tap();
      await save.tap();
      await expect(alert).toHaveText('Library name already taken. Choose another name.');
      await page.screenshot({ path: test.info().outputPath('refusal.png'), scale: 'css', animations: 'disabled' });
      await expect(alert).toBeInViewport({ ratio: 0.95, timeout: 2000 });
      await expect(alert).toBeFocused();
      await dialog.getByRole('button', { name: 'Back' }).tap();
      await expect(repository).toHaveValue(name);
      await expect(library).toHaveValue('fern');
      await library.fill('Fern!');
      await review.tap();
      await expect(library).toHaveAttribute('aria-invalid', 'true');
      await expect(library).toHaveAccessibleDescription(/lower-case letters/);
      await expect(alert).toBeInViewport();
      expect(attempts).toEqual([{ repository: name, confirmUntrusted: true, name: 'fern' }]);
      await library.fill('fern-2');
      await expect(library).not.toHaveAttribute('aria-invalid', 'true');
      await expect(alert).toHaveCount(0);
      await review.tap();
      await expect(alert).toHaveCount(0);
      await save.tap();
      await expect(dialog.getByRole('status')).toHaveText('Saved library model fern-2. No machine download was queued.');
      await dialog.getByRole('button', { name: 'Done' }).tap();
      await expect(opener).toBeFocused();
      expect(attempts).toEqual(['fern', 'fern-2'].map(value => ({ repository: name, confirmUntrusted: true, name: value })));
      expect(hub.recording.where({ operation: 'HostingPullModel' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const [width, height, scale] of [[320, 640, 200], [390, 844, 150], [430, 844, 100]] as const) {
  test.describe('Resize at ' + String(width) + 'x' + String(height) + ' with ' + String(scale) + '% text', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height } });

    test('a focused import field stays visible when typing space shrinks', async ({ page, watch }) => {
      await search(page, scale);
      const attempts = await refuseOnce(page);
      await page.getByRole('button', { name: 'Add repository', exact: true }).tap();
      const dialog = page.getByRole('dialog', { name: 'Add a repository' });
      const library = dialog.getByRole('textbox', { name: 'Library name (optional)' });
      await dialog.getByRole('textbox', { name: 'Hugging Face repository' }).fill(name);
      await library.tap();
      await page.setViewportSize({ width, height: height - 290 });
      await expect(library).toBeInViewport({ ratio: 0.95, timeout: 2000 });
      await library.fill('Fern!');
      await expect(library).toBeFocused();
      await expect(library).toBeInViewport({ ratio: 0.95 });
      await page.screenshot({ path: test.info().outputPath('typing.png'), scale: 'css', animations: 'disabled' });
      const review = dialog.getByRole('button', { name: 'Review repository' });
      await fits(review);
      await review.tap();
      await expect(dialog.getByRole('alert')).toBeInViewport();
      await expect(library).toHaveAccessibleDescription(/lower-case letters/);
      await page.setViewportSize({ width, height });
      await expect(library).toHaveValue('Fern!');
      await dialog.getByRole('button', { name: 'Cancel' }).tap();
      await expect(dialog).toBeHidden();
      expect(attempts).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const [width, height, scale] of [[320, 640, 200], [390, 844, 150], [430, 844, 100]] as const) {
  test.describe('Details at ' + String(width) + 'x' + String(height) + ' with ' + String(scale) + '% text', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height } });

    test('full inspector switches models and returns to the original result', async ({ page, watch }) => {
      await search(page, scale);
      const row = page.getByRole('button', { name: new RegExp(owner, 'u') });
      await row.tap();
      await page.getByRole('button', { name: 'Full details' }).tap();
      const back = page.getByRole('button', { name: 'Back to list' });
      await expect(back).toBeFocused();
      await expect(page.getByRole('dialog')).toHaveCount(0);
      const next = page.getByRole('button', { name: 'Next', exact: true });
      const previous = page.getByRole('button', { name: 'Previous', exact: true });
      const title = page.getByRole('heading', { name, exact: true });
      await expect(title).toBeVisible();
      await page.screenshot({ path: test.info().outputPath('model-full.png'), scale: 'css', animations: 'disabled' });
      await fits(back);
      await fits(next);
      const top = (button: Locator) => button.evaluate(el => el.getBoundingClientRect().top + window.scrollY);
      expect(Math.abs(await top(next) - await top(back))).toBeLessThan(1);
      await next.tap();
      await expect(page.getByRole('heading', { name: 'example/demo', exact: true })).toBeVisible();
      await fits(previous);
      await previous.tap();
      await expect(title).toBeVisible();
      const results = page.getByRole('button', { name: 'Back to results' });
      await fits(results);
      await results.tap();
      await expect(row).toBeFocused();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { ADMISSION_TIME, ENTRY, MACHINE, PATH, overrideFixture } from '../../gallery/hosting/catalogue-install/overrides.fixture';
import { onOperations } from '../../gallery/steps';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function interruptedPreparation(page: Page) {
  const operations = await overrideFixture(page);
  const attempts: unknown[] = [];
  await onOperations(page, ['PrepareCatalogueOverride'], route => {
    const body = route.request().postDataJSON() as { variables: unknown };
    attempts.push(body.variables);
    if (attempts.length > 1) return route.fallback();
    return route.fulfill({ json: { errors: [{ message: 'Receipt unavailable', extensions: { code: 'UNAVAILABLE' } }] } });
  });
  return { operations, attempts };
}

async function expectClear(target: Locator) {
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(el => {
    const box = el.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return [box.top + 1, box.bottom - 1].every(y => el.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
}

for (const width of [320, 1280]) {
  test('H75: recover a lost preparation with the same proposal and key at ' + String(width) + 'px', async ({ page, watch }) => {
    const phone = width === 320;
    await page.setViewportSize({ width, height: 740 });
    await page.clock.setFixedTime(ADMISSION_TIME);
    await page.addInitScript(narrow => {
      localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
      if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, phone);
    const { operations, attempts } = await interruptedPreparation(page);
    await page.goto('/hosting/catalogue/settings/' + ENTRY + '?machine=' + MACHINE);
    const panel = page.getByRole('region', { name: 'Configure Relay' });
    const machine = panel.getByRole('combobox', { name: 'Machine', exact: true });
    await expect(machine).toHaveValue(MACHINE);
    const port = panel.getByLabel(/^Loopback host port/);
    await port.fill('41001');
    await panel.getByLabel('Display details').selectOption('true');
    const preview = panel.getByRole('button', { name: 'Preview exact settings' });
    if (phone) await preview.tap();
    else await preview.press('Enter');
    const prepare = panel.getByRole('button', { name: 'Prepare review request' });
    await expect(prepare).toBeVisible();
    const portValue = panel.getByText('127.0.0.1:41001 → relay:8080', { exact: true });
    await expect(portValue).toBeVisible();
    expect(await portValue.evaluate(el => {
      const range = document.createRange();
      range.selectNodeContents(el);
      return range.getClientRects().length;
    })).toBe(1);
    const summary = panel.getByText('Image digests', { exact: true });
    if (phone) await summary.tap();
    else await summary.press('Enter');
    await expect(panel.getByText('sha256:' + 'c'.repeat(64), { exact: true })).toBeVisible();
    if (phone) expect((await summary.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    if (phone) await prepare.tap();
    else await prepare.press('Enter');
    const warning = panel.getByRole('alert');
    await expect(warning).toContainText('Retry preparation to recover the same request.');
    await expect(panel.getByRole('link', { name: 'Review request' })).toHaveCount(0);
    await expectClear(warning);
    await expect(port).toHaveValue('41001');
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: test.info().outputPath('retry.png'), animations: 'disabled', scale: 'css' });
    if (phone) await prepare.tap();
    else await prepare.press('Enter');
    const review = panel.getByRole('link', { name: 'Review request' });
    await expect(review).toBeFocused();
    await expectClear(review);
    await expect(review).toHaveAttribute('href', PATH);
    await expect(warning).toHaveCount(0);
    await expect(machine).toBeDisabled();
    await expect(port).toBeDisabled();
    await page.screenshot({ path: test.info().outputPath('prepared.png'), animations: 'disabled', scale: 'css' });
    expect(attempts).toHaveLength(2);
    expect(attempts[1]).toEqual(attempts[0]);
    expect(operations).toEqual(['preview', 'prepare']);
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const move of [false, true]) {
  test('H177: changed receipt requires a fresh preview and ' + (move ? 'respects moved focus' : 'restores keyboard focus'), async ({ page, watch }) => {
    await page.setViewportSize({ width: 1280, height: 740 });
    await page.clock.setFixedTime(ADMISSION_TIME);
    const back = page.getByRole('link', { name: 'Back to Catalogue' });
    const keys: string[] = [];
    const operations = await overrideFixture(page, async key => {
      keys.push(key);
      if (keys.length > 1) return PATH;
      if (move) await back.focus();
      return PATH + '-other';
    });
    await page.goto('/hosting/catalogue/settings/' + ENTRY + '?machine=' + MACHINE);
    const panel = page.getByRole('region', { name: 'Configure Relay' });
    const port = panel.getByLabel(/^Loopback host port/);
    const details = panel.getByLabel('Display details');
    await port.fill('41001');
    await details.selectOption('true');
    const preview = panel.getByRole('button', { name: 'Preview exact settings' });
    const heading = panel.getByRole('heading', { name: 'Review the configuration' });
    const prepare = panel.getByRole('button', { name: 'Prepare review request' });
    const review = panel.getByRole('link', { name: 'Review request' });
    await preview.press('Enter');
    await expect(heading).toBeFocused();
    await prepare.press('Enter');
    await expect(panel.getByRole('alert')).toContainText('The Hub returned a different request.');
    await expect(move ? back : preview).toBeFocused();
    if (!move) await expectClear(preview);
    await expect(prepare).toHaveCount(0);
    await expect(review).toHaveCount(0);
    await expect(port).toHaveValue('41001');
    await expect(details).toHaveValue('true');
    await page.screenshot({ path: test.info().outputPath('changed.png'), animations: 'disabled', scale: 'css' });
    await preview.press('Enter');
    await expect(heading).toBeFocused();
    await expect(panel.getByRole('alert')).toHaveCount(0);
    await prepare.press('Enter');
    await expect(review).toBeFocused();
    await expect(review).toHaveAttribute('href', PATH);
    expect(operations).toEqual(['preview', 'prepare', 'preview', 'prepare']);
    expect(new Set(keys).size).toBe(2);
    expect(watch.pageErrors).toEqual([]);
  });
}

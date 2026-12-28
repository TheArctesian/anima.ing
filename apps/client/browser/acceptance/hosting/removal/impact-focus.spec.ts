import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { machine, removal } from './recovery.fixture';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function checkWarning(dialog: Locator, stage: string) {
  const alert = dialog.getByRole('alert');
  await expect(alert).toContainText('could not read the removal impact');
  const retry = dialog.getByRole('button', { name: 'Read impact again' });
  await expect(dialog).toHaveCSS('opacity', '1');
  await dialog.page().screenshot({ path: test.info().outputPath(stage + '.png'), scale: 'css' });
  for (const control of [alert, retry]) {
    await expect(control).toBeInViewport({ ratio: 1, timeout: 2000 });
    expect(await control.evaluate(node => {
      const box = node.getBoundingClientRect();
      return [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
    })).toBe(true);
  }
  expect((await retry.boundingBox())?.height).toBeGreaterThanOrEqual(44);
}

for (const width of [320, 390, 1280]) {
  const phone = width < 768;
  const moved = width === 390;
  test.describe('H59 removal impact at ' + String(width) + 'px with 200% text', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('repeated failures and a delayed retry keep focus in the review', async ({ page, watch }, info) => {
      const fixture = await removal(page, 'retry');
      await page.addInitScript(dark => {
        localStorage.setItem('anima.theme', dark ? 'dark' : 'light');
        localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, width === 320);
      await page.goto(machine);
      const open = page.getByRole('button', { name: 'Remove mosaic' });
      await expect(open).toBeVisible();
      await page.evaluate(async () => {
        document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      });
      if (phone) await open.tap();
      else await open.press('Enter');
      const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
      const cancel = dialog.getByRole('button', { name: 'Cancel' });
      const retry = dialog.getByRole('button', { name: 'Read impact again' });
      await checkWarning(dialog, 'initial');
      await expect(cancel).toBeFocused();
      await retry.press('Enter');
      await expect.poll(fixture.impactReads).toBe(2);
      await checkWarning(dialog, 'repeated');
      await expect(retry).toBeFocused();
      try {
        await page.keyboard.press('Space');
        await expect(dialog.getByText('Reading observed containers.')).toBeVisible();
        await expect(retry).toBeFocused();
        await expect(retry).toBeDisabled();
        await expect(retry).toHaveAttribute('aria-busy', 'true');
        await page.keyboard.press('Enter');
        if (moved) await cancel.focus();
        await page.screenshot({ path: info.outputPath('reading.png'), scale: 'css' });
      } finally {
        fixture.release();
      }
      await expect(retry).toHaveCount(0);
      await expect(dialog.getByText('example.invalid/mosaic:1')).toBeVisible();
      if (moved) {
        await expect(cancel).toBeFocused();
        await page.screenshot({ path: info.outputPath('moved.png'), scale: 'css' });
        await cancel.tap();
      } else {
        const observed = dialog.getByText(/^Observed on/);
        await expect(observed).toBeFocused();
        await expect(observed).toBeInViewport({ ratio: 1 });
        await page.screenshot({ path: info.outputPath('recovered.png'), scale: 'css' });
        await page.keyboard.press('Escape');
      }
      await expect(dialog).toHaveCount(0);
      expect(fixture.impactReads()).toBe(3);
      expect(fixture.requests).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('H59: keyboard retry retains focus through another unavailable response', async ({ page }) => {
  const fixture = await removal(page, 'empty');
  await page.goto(machine);
  await page.getByRole('button', { name: 'Remove mosaic' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
  const retry = dialog.getByRole('button', { name: 'Read impact again' });
  await retry.press('Enter');
  await expect.poll(fixture.impactReads).toBe(2);
  await expect(dialog.getByRole('alert')).toContainText('could not read the removal impact');
  await expect(retry).toBeFocused({ timeout: 2000 });
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  expect(fixture.requests).toEqual([]);
});

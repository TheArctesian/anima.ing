import { expect, test } from '../../../test-hub';
import { input, machine, removal } from './recovery.fixture';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const [width, theme, mode] of [[320, 'dark', 'refused'], [800, 'light', 'images']] as const) {
  const phone = width === 320;
  const volumes = mode === 'refused';
  test.describe('H59 receipt recovery at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('a failed receipt read reconciles the original deletion choices: ' + mode, async ({ page, watch }, info) => {
      const fixture = await removal(page, mode);
      await page.addInitScript(setting => localStorage.setItem('anima.theme', setting), theme);
      await page.goto(machine);
      const opener = page.getByRole('button', { name: 'Remove mosaic' });
      await expect(opener).toBeVisible();
      if (phone) {
        await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        await opener.tap();
      } else await opener.press('Enter');
      const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
      await expect(dialog).toContainText('None returned for this application and machine.');
      if (volumes) await dialog.getByRole('checkbox', { name: /Also delete/ }).tap();
      const images = dialog.getByRole('checkbox', { name: /Also remove/ });
      if (phone) await images.tap();
      else await images.press('Space');
      const submit = dialog.getByRole('button', { name: 'Remove mosaic' });
      await expect(submit).toBeDisabled();
      await dialog.getByRole('textbox').fill('mosaic');
      if (phone) await submit.tap();
      else await submit.press('Enter');
      const status = dialog.getByRole('status');
      const alert = dialog.getByRole('alert');
      await expect(alert).toContainText('latest state of this receipt is unavailable');
      await expect(status).toHaveText('Queued for the machine.');
      await page.screenshot({ path: info.outputPath('unread.png'), scale: 'css' });
      await expect.soft(alert).toBeInViewport({ ratio: 1, timeout: 1000 });
      const retry = dialog.getByRole('button', { name: 'Check again' });
      await retry.press('Enter');
      await expect(alert).toHaveCount(0);
      await expect(retry).toHaveCount(0);
      if (volumes) {
        await expect(status).toContainText('The machine does not let the hub delete volumes.');
        await expect(dialog).not.toContainText('Retention requested');
      } else {
        await expect(status).toHaveText('Removed 1 container, 1 network, 2 images.');
        await expect(dialog).toContainText('Retention requested');
      }
      await page.screenshot({ path: info.outputPath('result.png'), scale: 'css' });
      await expect(status).toBeInViewport({ ratio: 1 });
      await expect(status).toBeFocused();
      await page.keyboard.press('Tab');
      await expect(dialog.getByRole('button', { name: 'Close' })).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(dialog).toHaveCount(0);
      expect(fixture.requests).toEqual([{ input: { ...input, volumes, images: true } }]);
      expect(fixture.reads).toEqual([{ id: fixture.receiptId }, { id: fixture.receiptId }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

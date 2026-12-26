import type { Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function openDialog(page: Page, scale: number) {
  await page.goto('/devices/' + DEVICE_IDS.macMini + '?tab=settings');
  const vnc = page.locator('[data-connection="vnc"]');
  await vnc.locator('button[aria-expanded]').press('Enter');
  await page.evaluate(async size => {
    document.documentElement.style.fontSize = String(size) + '%';
    await document.fonts.ready;
  }, scale);
  const opener = vnc.getByRole('button', { name: 'Screen Sharing setup' });
  await opener.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Set up macOS Screen Sharing' });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('listitem')).toHaveCount(4);
  return { dialog, opener };
}

for (const [width, height, scale] of [[320, 680, 100], [320, 680, 200], [640, 320, 125], [1280, 800, 100]] as const) {
  test.describe('DS-05: sharing at ' + String(width) + 'px and ' + String(scale) + '%', () => {
    test.use({ viewport: { width, height }, hasTouch: width < 768 });
    test('the instructions scroll and keyboard dismissal returns to Screen Sharing setup', async ({ page, watch }) => {
      const { dialog, opener } = await openDialog(page, scale);
      await page.screenshot({ path: test.info().outputPath('sharing.png'), scale: 'css', animations: 'disabled' });
      await expect(dialog.getByRole('button', { name: 'Open Sharing on this Mac' })).toHaveCount(0);
      const body = dialog.getByRole('region', { name: 'Instructions' });
      const heading = dialog.getByRole('heading');
      expect(await heading.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(await body.evaluate(node => node.getBoundingClientRect().top));
      expect(await body.evaluate(node => node.clientHeight)).toBeGreaterThan(70);
      expect(await body.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
      expect(await dialog.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
      if (await body.evaluate(node => node.scrollHeight > node.clientHeight + 1)) {
        await expect(body).toHaveAttribute('tabindex', '0');
        await dialog.locator('[data-dismiss]').focus();
        await page.keyboard.press('Tab');
        await expect(body).toBeFocused();
      }
      const port = dialog.getByText('5900', { exact: true });
      await port.scrollIntoViewIfNeeded();
      await expect(dialog.getByText('5900', { exact: true })).toBeInViewport();
      if (await body.evaluate(node => node.scrollHeight > node.clientHeight + 1)) await page.keyboard.press('End');
      await expect.poll(() => body.evaluate(node => node.scrollHeight - node.clientHeight - node.scrollTop)).toBeLessThanOrEqual(1);
      await expect(dialog.getByText(/leave the username blank/)).toBeInViewport();
      const close = dialog.locator('.footer').getByRole('button', { name: 'Close' });
      await expect(close).toBeInViewport({ ratio: 1 });
      if (width < 768) expect(await close.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      await page.keyboard.press('Escape');
      await expect(dialog).toBeHidden();
      await expect(opener).toBeFocused();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('synthetic Mac', () => {
  test.use({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15' });
  test('DS-05: a refused Sharing shortcut leaves the manual steps available', async ({ page, watch }) => {
    await installDesktopShell(page.context(), { rows: [], threads: {}, running: [], listings: [], updates: [] });
    const { dialog, opener } = await openDialog(page, 100);
    const open = dialog.getByRole('button', { name: 'Open Sharing on this Mac' });
    await open.press('Enter');
    await expect(dialog.getByRole('alert')).toContainText('System Settings did not open');
    await expect(dialog.getByRole('listitem')).toHaveCount(4);
    await expect(open).toBeEnabled();
    await page.keyboard.press('Escape');
    await expect(opener).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
});

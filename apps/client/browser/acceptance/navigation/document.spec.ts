import { expect, test } from '../../test-hub';

test.use({ signedIn: true });

for (const width of [320, 1280]) {
  const phone = width === 320;
  test.describe('NAV-010 document at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: phone ? 640 : 800 }, hasTouch: phone });

    for (const theme of ['light', 'dark']) {
      test('keep the active title, viewport and launch icons on return in ' + theme, async ({ page, watch }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/devices');
        await expect(page.getByRole('main')).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('lang', 'en');
        await expect(page.locator('meta[name="viewport"]')).toHaveCount(1);
        const settings = await page.locator('meta[name="viewport"]').getAttribute('content');
        expect(settings?.split(/\s*,\s*/u)).toEqual(expect.arrayContaining(['width=device-width', 'initial-scale=1', 'viewport-fit=cover']));
        expect(settings).not.toMatch(/user-scalable\s*=\s*(?:no|0)|maximum-scale\s*=\s*1\b/iu);
        for (const [rel, size] of [['icon', 64], ['apple-touch-icon', 180]] as const) {
          const icon = page.locator('link[rel="' + rel + '"]');
          await expect(icon).toHaveCount(1);
          expect(await icon.evaluate(async link => {
            if (!(link instanceof HTMLLinkElement)) return [];
            const image = new Image();
            image.src = link.href;
            await image.decode();
            return [image.naturalWidth, image.naturalHeight];
          })).toEqual([size, size]);
        }
        await expect(page).toHaveTitle('Devices – Anima.ing');
        if (phone) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        const nav = page.getByRole('navigation', { name: 'Main' });
        const link = nav.getByRole('link', { name: 'Settings', exact: true });
        if (phone) await link.tap();
        else {
          await link.focus();
          await expect(link).toBeFocused();
          await page.keyboard.press('Enter');
        }
        await expect(page).toHaveURL(/\/settings/u);
        await expect(page).toHaveTitle('Settings – Anima.ing');
        await page.goBack();
        await expect(page.getByRole('searchbox', { name: 'Search by name' })).toBeVisible();
        await expect(page).toHaveTitle('Devices – Anima.ing');
        await expect(page.locator('head title')).toHaveCount(1);
        await expect(nav.getByRole('link', { name: 'Devices', exact: true })).toHaveAttribute('aria-current', 'page');
        const device = page.getByRole('link', { name: phone ? /^macOS mac-mini\b/u : 'mac-mini' });
        await expect(device).toBeVisible();
        if (phone) await device.tap();
        else await device.press('Enter');
        await expect(page).toHaveTitle('mac-mini – Anima.ing');
        await page.goBack();
        await expect(page).toHaveTitle('Devices – Anima.ing');
        await expect(page.locator('head title')).toHaveCount(1);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}

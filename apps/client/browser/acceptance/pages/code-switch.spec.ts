import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

for (const window of [{ name: 'desktop', width: 1280, height: 800 }, { name: 'phone', width: 390, height: 844 }]) {
  test.describe(window.name, () => {
    test.use({ viewport: { width: window.width, height: window.height } });

    test('EXT-023: while Code is off the bar has no Code, and its address opens Extensions', async ({ context, page }) => {
      await installDesktopShell(context, EVERY_STATE);
      const hub = await installSyntheticHub(context, { fixtures: (loaded) => ({ ...loaded, extensionsOff: ['code'] }) });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/code`);
      await expect(page).toHaveURL(/\/extensions$/u);
      await expect(page.locator('#main-nav a[href="/extensions"]')).toBeVisible();
      await expect(page.locator('#main-nav a[href="/code"]')).toHaveCount(0);
      await expect(page.locator('#extension-code')).toHaveAttribute('aria-checked', 'false');
    });

    test('EXT-021: while Code is on the bar has Code and its page opens', async ({ context, page }) => {
      await installDesktopShell(context, EVERY_STATE);
      const hub = await installSyntheticHub(context);
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/extensions`);
      await expect(page.locator('#extension-code')).toHaveAttribute('aria-checked', 'true');
      await page.locator('#main-nav a[href="/code"]').click();
      await expect(page).toHaveURL(/\/code/u);
    });
  });
}

import { expect, test } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { storedSettings } from '../shots';
import { expectPhoneFrame, IPHONE } from './phone-frame';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';
import { openGpuBox } from '../steps';

test.use({ userAgent: IPHONE, hasTouch: true });

for (const width of [320, 390]) {
  test('phone-enrollment-' + width, async ({ page, context }) => {
    test.skip(process.env['GALLERY_CODE_PHONE'] !== '1', 'Phone Code gallery only.');
    await page.setViewportSize({ width, height: 700 });
    const theme = width === 320 ? 'dark' : 'light';
    await context.addInitScript((stored) => {
      for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
    }, storedSettings({ width, theme, dyslexic: false, folder: '' }));
    await installDesktopShell(context, EVERY_STATE);
    const hub = await installSyntheticHub(context, {});
    await hub.signIn();
    await openGpuBox(page);
    await page.addStyleTag({ content: 'html { font-size: 150% !important; }' });
    const card = page.getByRole('region', { name: 'Remote Code' });
    if (!await card.isVisible()) await page.getByText('Device details', { exact: true }).first().click();
    const manage = card.getByRole('button', { name: /enrollment/i });
    await expect(manage).toBeVisible();
    await manage.scrollIntoViewIfNeeded();
    const path = fileURLToPath(new URL('../../../gallery-shots/code-phone/enrollment-' + width + '.png', import.meta.url));
    await card.screenshot({ path });
    for (const button of await card.getByRole('button').all()) {
      expect(await button.evaluate((item) => {
        const box = item.getBoundingClientRect();
        return box.left >= 0 && box.right <= innerWidth && box.height >= 44
          && item.scrollWidth <= item.clientWidth + 1 && item.scrollHeight <= item.clientHeight + 1;
      })).toBe(true);
    }
    await expectPhoneFrame(page);
    await manage.tap();
    await expect(page).toHaveURL(/#daemon$/);
    await expect(page.locator('#daemon')).toBeVisible();
  });
}

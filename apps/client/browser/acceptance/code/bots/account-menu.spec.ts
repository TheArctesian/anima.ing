import type { Locator, Page } from '@playwright/test';
import { answerCode, newBot, newSession } from '../../../gallery/account-menu/screens';
import { EVERY } from '../../../gallery/account-menu/scenes';
import { IPHONE } from '../../../gallery/code-phone/phone-frame';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function open(page: Page): Promise<Locator> {
  await page.getByRole('button', { name: 'Account: Work' }).click();
  const menu = page.getByRole('dialog', { name: 'Account', exact: true });
  await expect(menu.getByRole('option', { name: /Personal/ })).toBeVisible();
  return menu;
}

async function box(part: Locator) {
  const at = await part.boundingBox();
  if (at === null) throw new Error('The part is not on the screen.');
  return at;
}

for (const width of [320, 390]) test.describe(`phone ${String(width)}`, () => {
  test.use({ viewport: { width, height: 844 }, userAgent: IPHONE, hasTouch: true });

  test('THR-345: each repair of the account menu is in reach inside the sheet New bot', async ({ page, watch }) => {
    await answerCode(page, { theme: 'dark', accounts: EVERY });
    await page.goto('/code');
    await newBot(page, true);
    const menu = await open(page);
    const row = await box(page.getByRole('button', { name: 'Account: Work' }));
    const foot = await box(page.getByRole('button', { name: 'Create' }));
    const at = await box(menu);
    expect(at.x).toBeGreaterThanOrEqual(row.x - 1);
    expect(at.x + at.width).toBeLessThanOrEqual(row.x + row.width + 1);
    expect(at.y + at.height).toBeLessThanOrEqual(foot.y);
    const last = menu.getByRole('button', { name: 'Sign in again: studio-mac' });
    await last.scrollIntoViewIfNeeded();
    expect((await box(last)).height).toBeGreaterThanOrEqual(44);
    await menu.getByRole('button', { name: 'Change the key: Lab key' }).click();
    await expect(page.getByLabel('API key')).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
});

test.describe('desktop', () => {
  test.use({ viewport: { width: 1440, height: 900 } });

  test('THR-342: a long account menu of New session opens upwards when the window ends under it', async ({ page, watch }) => {
    await answerCode(page, { theme: 'dark', accounts: EVERY });
    await page.goto('/code');
    await newSession(page);
    const menu = await open(page);
    const at = await box(menu);
    expect(at.y + at.height).toBeLessThanOrEqual((await box(page.getByRole('button', { name: 'Account: Work' }))).y);
    await page.keyboard.press('ArrowDown');
    await expect(menu.getByRole('option', { name: /Personal/ })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('button', { name: 'Account: Personal' })).toBeFocused();
    await expect(page.getByText('With Personal it runs on the hub, because the hub holds that account.')).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
});

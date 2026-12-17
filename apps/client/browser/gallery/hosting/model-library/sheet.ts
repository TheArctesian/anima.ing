import { expect, type Page } from '@playwright/test';

/** The sheet may finish its exit animation after the next view has mounted. */
export async function closeSheet(page: Page) {
  const sheet = page.locator('[data-hosting-sheet]');
  if (await sheet.isVisible()) await page.keyboard.press('Escape');
  await expect(sheet).toHaveCount(0);
}

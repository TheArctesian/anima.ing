import type { Page } from '@playwright/test';
import { DEVICE_IDS } from '../../screens';

export async function prepare(page: Page, width: number): Promise<void> {
  await page.setViewportSize({ width, height: width === 320 ? 640 : 844 });
  if (width === 320) {
    await page.addInitScript(() => {
      localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      localStorage.setItem('anima.theme', 'dark');
    });
  }
}

export async function openOverview(page: Page, width: number): Promise<void> {
  await page.goto('/devices/' + DEVICE_IDS.gpuBox);
  await page.locator('.health summary').waitFor();
  await page.evaluate(async enlarged => {
    if (enlarged) document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  }, width === 320);
}

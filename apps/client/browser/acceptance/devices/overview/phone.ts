import type { Page } from '@playwright/test';
import { test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

export const phones = [320, 390] as const;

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

export async function capture(page: Page, name: string): Promise<void> {
  const line = page.locator(name === 'recovered' ? '.health summary .status' : '.since');
  await line.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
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

/** Compare the actual protocol drawing across the desktop and phone headers. */
export async function checkPhoneIcon(page: Page, device: string, name: string): Promise<void> {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/devices/' + device);
  const primary = page.getByRole('button', { name, exact: true });
  await expect(primary).toBeVisible();
  const drawing = () => primary.locator('svg').evaluate(svg => [
    svg.getAttribute('viewBox'),
    ...Array.from(svg.children, child => child.outerHTML),
  ]);
  const desktop = await drawing();
  expect(desktop.length).toBeGreaterThan(1);
  await page.setViewportSize({ width: 320, height: 640 });
  const head = page.locator('.phone-device-head');
  await expect(head.getByRole('button', { name, exact: true })).toHaveText('');
  await expect(primary).toBeInViewport({ ratio: 1 });
  expect(await drawing()).toEqual(desktop);
  await primary.tap({ trial: true });
}

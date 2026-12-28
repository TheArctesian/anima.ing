import type { Locator, Page } from '@playwright/test';
import { expect } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

export const networkModes = [
  { width: 1280, height: 844, touch: false, theme: 'dark', label: '' },
  { width: 320, height: 844, touch: true, theme: 'dark', label: '' },
  { width: 390, height: 844, touch: true, theme: 'light', label: '' },
  { width: 844, height: 390, touch: true, theme: 'dark', label: ' landscape' },
  { width: 960, height: 720, touch: false, theme: 'dark', label: ' compact' },
  { width: 1280, height: 844, touch: false, theme: 'light', label: ' light' },
] as const;

export type NetworkMode = (typeof networkModes)[number];

export async function checkLayout(dialog: Locator, close: Locator, retry: Locator, touch: boolean) {
  await expect(close).toBeInViewport({ ratio: 1 });
  if (touch) {
    expect(await dialog.evaluate(() => matchMedia('(pointer: coarse)').matches)).toBe(true);
    for (const button of [retry, close]) {
      const size = await button.evaluate(node => {
        const { width, height } = node.getBoundingClientRect();
        return { width, height };
      });
      expect(size.height).toBeGreaterThanOrEqual(44);
      expect(size.width).toBeGreaterThanOrEqual(44);
    }
  }
  const heading = dialog.getByRole('heading', { name: 'Ports and networks' });
  expect(await heading.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  expect(await dialog.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
}

export async function inventory(page: Page, { width, touch, theme }: NetworkMode) {
  const activate = (button: Locator) => touch ? button.tap() : button.press('Enter');
  await page.addInitScript(({ size, appearance }) => {
    localStorage.setItem('anima.theme', appearance);
    if (size === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  }, { size: width, appearance: theme });
  await page.goto('/hosting/machines/' + DEVICE_IDS.nas);
  await activate(page.getByRole('radio', { name: 'Containers', exact: true }));
  const table = page.getByRole('table', { name: 'The applications and the containers of each machine' });
  await expect(table.getByRole('row', { name: /tracks-app-1/ })).toBeVisible();
  await page.evaluate(async enlarged => {
    if (enlarged) document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  }, width === 320);
  return activate;
}

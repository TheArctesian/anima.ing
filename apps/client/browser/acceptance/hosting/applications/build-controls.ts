import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

export async function capture(target: Locator, name: string) {
  const page = target.page();
  await expect(target).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return document.documentElement.scrollWidth <= innerWidth && node.scrollWidth <= node.clientWidth + 1 &&
      [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
  })).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

export async function ring(control: Locator) {
  await expect(control).toBeFocused();
  await expect(control).toHaveCSS('outline-style', 'solid');
  expect(await control.evaluate(node => parseFloat(getComputedStyle(node).outlineWidth))).toBeGreaterThanOrEqual(2);
}

export async function activate(control: Locator, phone: boolean, reverse = false) {
  if (phone) return control.tap();
  const page = control.page();
  const tab = process.platform === 'darwin' && test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab';
  await expect(control).toBeVisible();
  for (let step = 0; step < 60; step++) {
    if (await control.evaluate(node => node === document.activeElement)) break;
    await page.keyboard.press(reverse ? 'Shift+' + tab : tab);
  }
  await ring(control);
  await page.keyboard.press('Enter');
}

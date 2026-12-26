import type { Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

for (const [width, height, theme] of [[320, 568, 'dark'], [390, 844, 'light']] as const) {
  test('HSE-021: retain the selected route filter through resizing at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await onOperations(page, ['ApplicationRoutes'], route => route.fulfill({ json: { data: {
      applicationRoutes: inventory.routes, devices: { edges: [{ node: inventory.device }] },
    } } }));
    await page.goto('/hosting/routes');
    await exerciseRoutes(page);
    expect(watch.pageErrors).toEqual([]);
  });
}

async function checkFieldLabels(page: Page) {
  const search = page.getByRole('searchbox', { name: 'Find a route', exact: true });
  const machine = page.getByRole('combobox', { name: 'Machine', exact: true });
  await expect(search).toHaveAttribute('placeholder', 'Find a route');
  await expect(machine.locator('option:checked')).toHaveText('All machines');
  for (const field of [search, machine]) {
    const box = await field.evaluate(node => {
      const style = getComputedStyle(node);
      const input = node instanceof HTMLInputElement;
      const text = input ? node.placeholder : (node as HTMLSelectElement).selectedOptions[0]?.text;
      const context = document.createElement('canvas').getContext('2d');
      if (!text || !context) throw new Error('Missing route field or text metrics');
      context.font = [input ? 'italic' : style.fontStyle, style.fontWeight, style.fontSize, style.fontFamily].join(' ');
      const rect = node.getBoundingClientRect();
      const room = rect.width - Number.parseFloat(style.paddingLeft) - Number.parseFloat(style.paddingRight)
        - Number.parseFloat(style.borderLeftWidth) - Number.parseFloat(style.borderRightWidth);
      // WebKit reserves the cancel affordance even while displaying the search placeholder.
      const reserve = input ? Number.parseFloat(style.fontSize) : 0;
      return { text, room, reserve, width: context.measureText(text).width, height: rect.height };
    });
    expect(box.height).toBeGreaterThanOrEqual(44);
    expect.soft(box.width + box.reserve, JSON.stringify(box)).toBeLessThanOrEqual(box.room);
  }
}

async function exerciseRoutes(page: Page) {
  const first = page.getByText('go.example.test', { exact: true });
  await expect(first).toBeInViewport({ ratio: 1 });
  const nav = page.locator('#main-nav');
  const bounds = await first.boundingBox();
  const bar = await nav.boundingBox();
  if (!bounds || !bar) throw new Error('Missing route name or navigation');
  expect(bounds.y + bounds.height).toBeLessThanOrEqual(bar.y);
  const toggle = page.getByRole('button', { name: /^Filters and view/ });
  const search = page.getByRole('searchbox', { name: 'Find a route' });
  for (const control of [toggle, search, page.getByRole('button', { name: 'Add a route' })]) {
    await expect(control).toBeVisible();
    expect(await control.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  }
  await checkFieldLabels(page);
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await expect(toggle).toContainText('1 needs DNS');
  await page.keyboard.press('/');
  await expect(search).toBeFocused();
  await toggle.tap();
  const choice = page.getByRole('radio', { name: /^Private/ });
  await expect(page.getByRole('toolbar').locator('.disclosure .region')).toHaveCSS('opacity', '1');
  await page.screenshot({ path: test.info().outputPath('open.png'), animations: 'disabled', scale: 'css' });
  await choice.tap();
  await expect(choice).toBeChecked();
  await expect(page.getByText('Check all includes hidden routes')).toBeVisible();
  await toggle.tap();
  await expect(toggle).toContainText('Private');
  await expect(choice).toBeHidden();
  await toggle.press('Enter');
  await expect(choice).toBeChecked();
  await choice.focus();
  const initial = page.viewportSize();
  if (!initial) throw new Error('No phone viewport');
  await page.setViewportSize({ width: 1200, height: 800 });
  await expect(toggle).toHaveCount(0);
  await expect(choice).toBeFocused();
  await page.screenshot({ path: test.info().outputPath('wide.png'), animations: 'disabled', scale: 'css' });
  await page.setViewportSize(initial);
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  await expect(choice).toBeFocused();
  await expect(choice).toBeChecked();
  await page.evaluate(() => { document.documentElement.style.fontSize = '150%'; });
  await checkFieldLabels(page);
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.evaluate(async () => { await document.fonts.ready; });
  await choice.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(choice).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('large.png'), animations: 'disabled', scale: 'css' });
  await checkFieldLabels(page);
  for (const radio of await page.getByRole('toolbar').getByRole('radio').all()) {
    const box = await radio.boundingBox();
    if (!box) throw new Error('Missing enlarged route choice');
    expect(box.height).toBeGreaterThanOrEqual(44);
    expect(box.x + box.width).toBeLessThanOrEqual(initial.width);
  }
}

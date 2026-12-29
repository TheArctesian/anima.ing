import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

function keyboard(open: boolean) {
  const area = window.visualViewport;
  if (!area) throw new Error('Missing visual viewport');
  Object.defineProperties(area, {
    offsetTop: { configurable: true, value: open ? 24 : 0 },
    height: { configurable: true, value: open ? 300 : innerHeight },
  });
  area.dispatchEvent(new Event('resize'));
}

async function target(control: Locator) {
  const box = await control.evaluate(el => {
    const { top, bottom, left, right, width, height } = el.getBoundingClientRect();
    const hit = [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
      el.contains(document.elementFromPoint(left + width * x, top + height * y))));
    return { top, bottom, left, right, width, height, hit };
  });
  expect(box.top).toBeGreaterThanOrEqual(24);
  expect(box.bottom).toBeLessThanOrEqual(324);
  expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
  expect(box.hit).toBe(true);
  return box;
}

for (const [width, height, theme] of [[320, 568, 'dark'], [390, 844, 'light']] as const) {
  test.describe('Phone search recovery at ' + width + 'px', () => {
    test.use({ userAgent: width === 320
      ? 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148'
      : 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Chrome/145.0.0.0 Mobile Safari/537.36' });

    test('Clear an unmatched search above the phone keyboard without opening a session', async ({ page, hub, watch }, info) => {
      await page.setViewportSize({ width, height });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      const search = page.getByRole('searchbox', { name: 'Search by name' });
      const add = page.getByRole('button', { name: 'Add device', exact: true });
      const terminal = page.getByRole('button', { name: 'SSH to gpu-box' });
      const display = page.getByRole('button', { name: 'VNC to mac-mini' });
      const remote = page.getByRole('button', { name: 'RDP to win-desktop' });
      await expect(terminal).toBeVisible();
      await page.evaluate(async doubled => {
        if (doubled) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      await search.tap();
      await page.evaluate(keyboard, true);
      await page.keyboard.insertText('gpu-box-typo');
      const empty = page.getByRole('heading', { name: 'No devices match' });
      const clear = page.getByRole('button', { name: 'Clear filters' });
      await expect(empty).toBeVisible();
      await expect(search).toBeFocused();
      await expect(terminal).toHaveCount(0);
      const clip = { x: 0, y: 24, width, height: 300 };
      await page.screenshot({ path: info.outputPath('unmatched.png'), scale: 'css', animations: 'disabled', clip });
      await expectQueryEnd(search);
      await correctQuery(search, empty);
      await page.screenshot({ path: info.outputPath('edited.png'), scale: 'css', animations: 'disabled', clip });
      await expectQueryEnd(search);
      const plus = await target(add);
      const row = await target(page.locator('.phone-search'));
      expect(row.right).toBeLessThan(plus.left);
      expect(row.top).toBe(plus.top);
      const instruction = page.getByText('Clear the filters to see all your devices.');
      await page.evaluate(keyboard, false);
      await expect(instruction).toBeVisible();
      await page.evaluate(keyboard, true);
      await expect(instruction).toBeHidden();
      const tap = await target(clear);
      await page.touchscreen.tap(tap.left + tap.width / 2, tap.top + tap.height / 2);
      await page.evaluate(keyboard, false);
      await expect(empty).toHaveCount(0);
      await expect(search).toHaveValue('');
      await expect(search).not.toBeFocused();
      for (const action of [terminal, display, remote]) {
        await expect(action).toHaveText('');
        await expect(action.locator('svg')).toBeVisible();
      }
      await page.screenshot({ path: info.outputPath('restored.png'), scale: 'css', animations: 'disabled' });
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

async function correctQuery(search: Locator, empty: Locator) {
  const page = search.page();
  await page.keyboard.press('Backspace');
  await expect(search).toHaveValue('gpu-box-typ');
  await page.keyboard.press('o');
  await expect(search).toHaveValue('gpu-box-typo');
  await expect(empty).toBeVisible();
  await expect(search).toBeFocused();
}

async function expectQueryEnd(search: Locator) {
  await expect.poll(() => search.evaluate((input: HTMLInputElement) => {
    if (input.selectionStart !== input.value.length || input.selectionEnd !== input.value.length) return 'selection';
    const font = getComputedStyle(input);
    const context = document.createElement('canvas').getContext('2d');
    if (!context) throw new Error('Missing text metrics');
    context.font = font.fontSize + ' ' + font.fontFamily;
    const content = input.clientWidth - parseFloat(font.paddingLeft) - parseFloat(font.paddingRight);
    const tail = context.measureText(input.value).width - input.scrollLeft - content;
    return Math.max(tail, input.scrollWidth - input.clientWidth - input.scrollLeft);
  })).toBeLessThanOrEqual(1);
}

import type { Locator } from '@playwright/test';
import { BEARER_TOKEN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';
import { standInShell } from '../../design/shell';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

async function checkShortcuts(bar: Locator, keys: Locator) {
  await keys.tap();
  const menu = bar.getByRole('menu', { name: 'Keys' });
  await expect(menu).toBeInViewport({ ratio: 0.99 });
  await expect(menu.getByRole('menuitem').first()).toBeFocused();
  await bar.page().keyboard.press('Escape');
  await expect(keys).toBeFocused();
}

async function checkPhone(keys: Locator, field: Locator, path: string) {
  const page = field.page();
  await page.setViewportSize({ width: 390, height: 844 });
  await field.tap();
  await expect(page.locator('[data-trackpad] .hint:visible')).toHaveCount(0);
  const wheel = page.locator('[data-wheel]');
  const track = await wheel.boundingBox();
  const arrows = await wheel.locator('svg').boundingBox();
  if (!track || !arrows) throw new Error('Missing wheel cue');
  expect(arrows.x + arrows.width / 2).toBeCloseTo(track.x + track.width / 2);
  expect(arrows.y + arrows.height / 2).toBeCloseTo(track.y + track.height / 2);
  const shortcut = await keys.boundingBox();
  const input = await field.boundingBox();
  if (!shortcut || !input) throw new Error('Missing typing controls');
  expect(Math.abs(input.x - shortcut.x - shortcut.width)).toBeLessThan(1);
  expect(input.y).toBeCloseTo(shortcut.y);
  expect(input.height).toBeCloseTo(shortcut.height);
  await page.screenshot({ path, scale: 'css', animations: 'disabled' });
}

test.use({
  hasTouch: true, reducedMotion: 'reduce', viewport: { width: 320, height: 568 },
  userAgent: 'Mozilla/5.0 (Linux; Android 15) AppleWebKit/537.36 Mobile',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, { monitors: ['10', '21'] });
    await hub.signIn();
    await use(hub);
  },
});

test('MOB-021: keep typing and both displays reachable at double text size', async ({ page, hub, watch }, info) => {
  await page.goto('/devices');
  const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
  await expect(connect).toBeVisible();
  // Supply mobile capabilities after web sign-in. Transport and monitor data stay synthetic.
  await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
  await connect.tap();
  const bar = page.locator('.toolbar.docked');
  const field = bar.getByRole('textbox', { name: 'Type on remote computer' });
  const picker = bar.getByRole('combobox', { name: 'Displays' });
  await expect(field).toBeVisible();
  await expect(picker.locator('option')).toHaveCount(3);
  const keys = bar.getByRole('button', { name: 'Keys', exact: true });
  await expect(keys).toBeVisible();
  await keys.focus();
  await page.keyboard.press('Tab');
  await expect(field).toBeFocused();
  await field.blur();
  await page.screenshot({ path: info.outputPath('dock-normal.png'), scale: 'css', animations: 'disabled' });
  await checkPhone(keys, field, info.outputPath('phone.png'));
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  for (const [width, height] of [[320, 568], [568, 320]] as const) {
    await page.setViewportSize({ width, height });
    await expect(bar).toBeInViewport({ ratio: 0.99 });
    expect((await bar.boundingBox())?.height).toBeLessThanOrEqual(48);
    await page.screenshot({ path: info.outputPath('dock-' + String(width) + '.png'), scale: 'css', animations: 'disabled' });
    expect(await bar.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    const controls = bar.locator('button, select, input');
    await expect(controls).toHaveCount(6);
    for (const control of await controls.all()) {
      await expect(control).toBeInViewport({ ratio: 0.99 });
      const box = await control.boundingBox();
      expect(box?.width).toBeGreaterThanOrEqual(44);
      expect(box?.height).toBeGreaterThanOrEqual(44);
    }
    const gestures = page.locator('[data-trackpad] .part');
    await expect(gestures).toHaveCount(2);
    for (const cell of await gestures.all()) {
      const icon = cell.locator('svg:visible');
      await expect(icon).toBeInViewport({ ratio: 0.99 });
      expect(await cell.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
    }
    const keyboard = bar.locator('.typing svg');
    await expect(keyboard).toBeInViewport({ ratio: 0.99 });
    await checkShortcuts(bar, keys);
    await field.tap();
    await expect(field).toBeFocused();
    await expect(keyboard).toBeInViewport({ ratio: 0.99 });
    await page.screenshot({ path: info.outputPath('typing-' + String(width) + '.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.insertText('a');
    await expect(field).toHaveValue('');
    await expect(keyboard).toBeVisible();
  }
  expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});

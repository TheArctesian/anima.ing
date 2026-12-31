import { IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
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
  await expect(field).toHaveAttribute('placeholder', 'Type');
  await page.screenshot({ path: path.replace('phone.png', 'idle.png'), scale: 'css', animations: 'disabled' });
  const key = page.locator('.typing i');
  const idle = await key.boundingBox();
  await field.tap();
  await expect(field).toHaveAttribute('placeholder', 'Typing');
  await expect(field).toBeFocused();
  const accent = await page.locator('.typing span').evaluate(el => getComputedStyle(el).color);
  await expect(field).toHaveCSS('caret-color', accent);
  await expect(key).toHaveCSS('background-color', accent);
  expect(await key.boundingBox()).toEqual(idle);
  const cue = page.locator('.typing strong');
  await expect(cue).toBeInViewport({ ratio: 1 });
  const icon = await page.locator('.typing svg').boundingBox();
  const label = await cue.boundingBox();
  if (!icon || !label) throw new Error('Missing keyboard cue');
  expect(label.x).toBeGreaterThan(icon.x + icon.width);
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
  await expect(field).toHaveCSS('border-top-left-radius', '0px');
  await expect(keys).toHaveCSS('border-top-right-radius', '0px');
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

for (const device of ['Android', 'iPhone']) {
  test.describe(device, () => {
    if (device === 'iPhone') test.use({ userAgent: IPHONE });
    displayControls();
    keyboardInsets();
  });
}

async function checkGestures(bar: Locator) {
  const gestures = bar.page().locator('[data-trackpad] .part');
  await expect(gestures).toHaveCount(2);
  for (const cell of await gestures.all()) {
    const icon = cell.locator('svg:visible');
    await expect(icon).toBeInViewport({ ratio: 0.99 });
    expect(await cell.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
  }
}

function displayControls() {
  test('MOB-021: keep typing and both displays reachable at double text size', async ({ page, hub, watch }, info) => {
    await page.goto('/devices');
    const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
    await expect(connect).toBeVisible();
    // Supply mobile capabilities after web sign-in. Transport and monitor data stay synthetic.
    await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
    await connect.tap();
    await expectPhoneFrame(page);
    const bar = page.locator('.toolbar.docked');
    const field = bar.getByRole('textbox', { name: 'Type on remote computer' });
    const picker = bar.getByRole('combobox', { name: 'Displays' });
    await expect(field).toBeVisible();
    await expectPhoneFrame(page);
    await expect(picker.locator('option')).toHaveCount(3);
    const keys = bar.getByRole('button', { name: 'Keys', exact: true });
    await expect(keys).toBeVisible();
    await keys.focus();
    await page.keyboard.press('Tab');
    await expect(field).toBeFocused();
    await field.blur();
    await page.screenshot({ path: info.outputPath('dock-normal.png'), scale: 'css', animations: 'disabled' });
    await checkPhone(keys, field, info.outputPath('phone.png'));
    await field.blur();
    await expect(field).toHaveAttribute('placeholder', 'Type');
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
      await checkGestures(bar);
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
}

function keyboardInsets() {
  test('MOB-021: inset display and keyboard keep the six VNC controls reachable', async ({ page, hub, watch }, info) => {
    await page.goto('/devices');
    const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
    await expect(connect).toBeVisible();
    await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
    await connect.tap();
    await expectPhoneFrame(page);
    const bar = page.locator('.toolbar.docked');
    const field = bar.getByRole('textbox', { name: 'Type on remote computer' });
    await expect(field).toBeVisible();
    await expectPhoneFrame(page);
    await page.addStyleTag({ content: `:root {
      --safe-block-start: 24px !important;
      --safe-block-end: 34px !important;
      --safe-inline-start: 24px !important;
      --safe-inline-end: 24px !important;
    }` });
    await field.tap();
    // Stand in for visualViewport changes while the software keyboard is present.
    for (const height of [568, 320, 568]) {
      await page.evaluate(h => document.documentElement.style.setProperty('--visual-block-size', String(h) + 'px', 'important'), height);
      const bottom = height === 568 ? 534 : height;
      await expect.poll(async () => (await bar.boundingBox())?.y).toBe(bottom - 48);
      await expect(field).toBeFocused();
      await page.screenshot({ path: info.outputPath('insets-' + String(height) + '.png'), scale: 'css', animations: 'disabled' });
      const controls = bar.locator('button, select, input');
      await expect(controls).toHaveCount(6);
      for (const control of await controls.all()) {
        const box = await control.boundingBox();
        if (!box) throw new Error('Hidden remote control');
        expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
        expect(box.x).toBeGreaterThanOrEqual(24);
        expect(box.x + box.width).toBeLessThanOrEqual(296);
        expect(box.y + box.height).toBeLessThanOrEqual(bottom);
      }
      expect(await bar.evaluate(node => node.scrollWidth)).toBeLessThanOrEqual(272);
    }
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
    expect(watch.pageErrors).toEqual([]);
  });
}

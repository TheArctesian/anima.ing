import type { Locator } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true });

async function checkField(field: Locator) {
  await expect(field).toBeInViewport({ ratio: 1 });
  await expect.poll(() => field.evaluate(node => {
    const { left, top, width, height } = node.getBoundingClientRect();
    return Math.min(width, height) >= 44 &&
      [0.1, 0.5, 0.9].every(part => node.contains(document.elementFromPoint(left + width * part, top + height / 2)));
  })).toBe(true);
}

async function checkPanel(dialog: Locator) {
  await expect(dialog).toBeInViewport({ ratio: 1 });
  const navigation = dialog.page().getByRole('navigation', { name: 'Main', exact: true });
  if (await navigation.isVisible()) {
    await expect.poll(async () => {
      const [panel, bar] = await Promise.all([dialog.boundingBox(), navigation.boundingBox()]);
      return panel && bar ? panel.y + panel.height <= bar.y : false;
    }, { message: 'Chat settings leaves the bottom navigation clear' }).toBe(true);
  }
  const modes = dialog.page().getByRole('button', { name: 'Chat mode', exact: true });
  const toggle = await modes.boundingBox();
  if (toggle) await expect.poll(async () => (await dialog.boundingBox())?.y).toBeGreaterThanOrEqual(toggle.y + toggle.height);
  const controls = dialog.page().getByRole('group', { name: 'Window', exact: true });
  if (!await controls.isVisible()) return;
  const strip = await controls.boundingBox();
  if (strip) await expect.poll(async () => (await dialog.boundingBox())?.y).toBeGreaterThanOrEqual(strip.y + strip.height);
}

const plainChat = { model: 'local-model', prompt: 'Review notes.', reply: 'Done.' };

for (const [width, height, scale, theme] of [[320, 680, 200, 'dark'], [390, 844, 200, 'light'], [320, 680, 100, 'light']] as const) {
  test(`DS-10: edit Chat settings by touch at ${width}px and ${scale}% text without losing the draft`, async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message', exact: true });
    const trigger = form.getByRole('button', { name: /^Chat settings/ });
    const dialog = form.getByRole('dialog', { name: 'Chat settings' });
    const system = dialog.getByRole('textbox', { name: 'System prompt' });
    const temperature = dialog.getByRole('combobox', { name: /^Temperature/ });
    await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
    await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
    await page.evaluate(() => document.fonts.ready);
    await message.fill(plainChat.prompt);
    await expect(form).toHaveCSS('translate', 'none');
    await trigger.tap();
    await expect(dialog).toBeVisible();
    await expect(dialog).toHaveCSS('opacity', '1');
    await checkPanel(dialog);
    await expect(system).not.toBeFocused();
    expect(await system.evaluate(field => field.scrollHeight <= field.clientHeight)).toBe(true);
    await checkField(system);
    await checkField(temperature);
    await page.screenshot({ path: info.outputPath('opened.png'), animations: 'disabled', scale: 'css' });
    await system.tap();
    await expect(system).toBeFocused();
    await page.setViewportSize({ width, height: 400 });
    await checkPanel(dialog);
    await expect(system).toBeFocused();
    await checkField(system);
    await page.keyboard.type('Keep it brief.');
    await page.screenshot({ path: info.outputPath('editing.png'), animations: 'disabled', scale: 'css' });
    await temperature.scrollIntoViewIfNeeded();
    await checkField(temperature);
    await page.screenshot({ path: info.outputPath('temperature.png'), animations: 'disabled', scale: 'css' });
    await page.setViewportSize({ width, height });
    await checkField(temperature);
    await temperature.selectOption({ label: '0.5' });
    const close = dialog.getByRole('button', { name: 'Close Chat settings' });
    await checkField(close);
    await close.tap();
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(trigger).toHaveAccessibleName('Chat settings, custom');
    await trigger.tap();
    await expect(system).toHaveValue('Keep it brief.');
    await expect(temperature.locator('option:checked')).toHaveText('0.5');
    await system.tap();
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(message).toHaveText(plainChat.prompt);
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [device, userAgent, width] of [['Android', ANDROID, 360], ['iPhone', IPHONE, 390]] as const) {
  test.describe(device + ' Chat', () => {
    test.use({ userAgent, viewport: { width, height: 844 }, reducedMotion: 'reduce' });
    test('edit settings with the keyboard open without desktop window controls', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, { ...EVERY_STATE, plainChat });
      await page.goto('/code');
      await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
      const form = page.getByRole('form', { name: 'Chat composer' });
      const trigger = form.getByRole('button', { name: /^Chat settings/ });
      const dialog = form.getByRole('dialog', { name: 'Chat settings' });
      await trigger.tap();
      await expect(dialog).toBeVisible();
      await expectPhoneFrame(page);
      await checkPanel(dialog);
      const system = dialog.getByRole('textbox', { name: 'System prompt' });
      await system.tap();
      await page.setViewportSize({ width, height: 400 });
      await expect(system).toBeFocused();
      await page.keyboard.type('Keep it brief.');
      await checkPanel(dialog);
      await checkField(system);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('phone-editing.png'), animations: 'disabled', scale: 'css' });
      const close = dialog.getByRole('button', { name: 'Close Chat settings' });
      await close.scrollIntoViewIfNeeded();
      await checkField(close);
      await close.tap();
      await expect(dialog).toBeHidden();
      await expect(trigger).toBeFocused();
      await expectPhoneFrame(page);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { installCodeAnswers } from '../../gallery/code-phone/answers';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true });
const plainChat = { model: 'local-model-with-a-long-display-name', cloud: ['@claude/opus'], prompt: 'Keep this draft', reply: 'Unused' };

async function checkSearch(input: Locator) {
  await expect(input).toBeInViewport({ ratio: 1 });
  await expect.poll(() => input.evaluate(node => {
    if (!(node instanceof HTMLInputElement)) return false;
    const context = document.createElement('canvas').getContext('2d');
    if (!context) return false;
    const style = getComputedStyle(node);
    context.font = style.fontWeight + ' ' + style.fontSize + ' ' + style.fontFamily;
    return node.clientWidth >= context.measureText(node.placeholder).width && node.clientHeight >= 44;
  })).toBe(true);
}

async function checkTarget(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return rect.height >= 44 && node.scrollWidth <= node.clientWidth &&
      [0.1, 0.5, 0.9].every(x => node.contains(document.elementFromPoint(rect.left + x * rect.width, rect.top + rect.height / 2)));
  })).toBe(true);
}

async function checkWindow(picker: Locator) {
  const controls = picker.page().getByRole('group', { name: 'Window', exact: true });
  if (!await controls.isVisible()) return;
  const strip = await controls.boundingBox();
  if (!strip) throw new Error('Missing window controls');
  expect((await picker.boundingBox())?.y).toBeGreaterThanOrEqual(strip.y + strip.height);
}

for (const [width, height, scale, theme] of [[320, 680, 200, 'dark'], [390, 844, 200, 'light'], [320, 680, 100, 'light'], [1280, 800, 100, 'dark']] as const) {
  test(`DS-10: search and select a Chat model at ${width}px and ${scale}% text`, async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    const trigger = form.getByRole('button', { name: /^Model,/ });
    const picker = form.getByRole('dialog', { name: 'Model', exact: true });
    const search = picker.getByRole('combobox', { name: 'Search models' });
    const local = picker.getByRole('option', { name: /local-model/ });
    await expect(trigger).toHaveAccessibleName('Model, ' + plainChat.model);
    await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
    await page.evaluate(() => document.fonts.ready);
    await message.fill(plainChat.prompt);
    await trigger.tap();
    await expect(picker).toHaveCSS('opacity', '1');
    await expect(local).toBeVisible();
    await page.screenshot({ path: info.outputPath('opened.png'), animations: 'disabled', scale: 'css' });
    if (width < 640) {
      await checkSearch(search);
      await checkTarget(local);
      await checkWindow(picker);
      const close = picker.getByRole('button', { name: 'Close model picker' });
      await checkTarget(close);
      expect(await local.locator('.name').evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
      const use = picker.getByRole('button', { name: 'Use in Chat' });
      const runtime = picker.getByRole('region', { name: 'Models on this computer' });
      await runtime.evaluate(node => node.scrollIntoView({ block: 'start' }));
      await checkTarget(runtime.getByRole('combobox', { name: 'Download with' }));
      await checkTarget(runtime.getByRole('textbox', { name: 'Ollama model' }));
      await use.scrollIntoViewIfNeeded();
      await checkTarget(use);
      await page.screenshot({ path: info.outputPath('local.png'), animations: 'disabled', scale: 'css' });
      await checkTarget(close);
      await close.tap();
      await expect(picker).toBeHidden();
      await expect(trigger).toBeFocused();
      await trigger.tap();
      await search.tap();
      await page.setViewportSize({ width, height: 400 });
      await checkSearch(search);
      await checkTarget(close);
    }
    await search.fill('opus');
    const cloud = picker.getByRole('option', { name: /Claude Opus/ });
    await expect(cloud).toBeVisible();
    if (width < 640) await checkTarget(cloud);
    await page.screenshot({ path: info.outputPath('search.png'), animations: 'disabled', scale: 'css' });
    await cloud.tap();
    await expect(picker).toBeHidden();
    await expect(trigger).toHaveAccessibleName(/Claude Opus/);
    await page.setViewportSize({ width, height });
    await expect(message).toHaveText(plainChat.prompt);
    expect(watch.pageErrors).toEqual([]);
  });
}

// The narrow touch cases above are desktop Chat. A phone opens Code instead,
// even with the same desktop bridge and Chat models available in the fixture.
for (const [device, userAgent] of [['iPhone', IPHONE], ['Android', ANDROID]] as const) {
  test.describe(device + ' with Chat models available', () => {
    test.use({ userAgent });
    for (const [width, height, theme] of [[320, 680, 'dark'], [390, 844, 'light']] as const) {
      test('keep the phone editor free of desktop controls at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
        await page.setViewportSize({ width, height });
        await installDesktopShell(context, { ...EVERY_STATE, plainChat });
        await installCodeAnswers(context);
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code?thread=attention');
        const input = page.getByRole('textbox', { name: 'Follow-up', exact: true });
        const send = page.getByRole('button', { name: 'Send follow-up', exact: true });
        await expect(input).toBeVisible();
        await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        await input.fill(plainChat.prompt);
        for (const size of [height, 400]) {
          await page.setViewportSize({ width, height: size });
          await expect(input).toHaveValue(plainChat.prompt);
          await expectPhoneFrame(page);
          await expect(page.getByRole('button', { name: 'Chat mode', exact: true })).toHaveCount(0);
          await expect(page.getByRole('form', { name: 'Chat composer' })).toHaveCount(0);
          await page.evaluate(() => document.fonts.ready);
          await expect(input).toBeVisible();
          await expect(input).toBeInViewport({ ratio: 1 });
          await checkTarget(send);
          await page.screenshot({ path: info.outputPath('phone-' + String(size) + '.png'), animations: 'disabled', scale: 'css' });
        }
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}

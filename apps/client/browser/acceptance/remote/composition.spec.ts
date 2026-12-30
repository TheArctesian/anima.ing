import type { Locator } from '@playwright/test';
import { IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { standInShell } from '../../design/shell';
import { BEARER_TOKEN } from '../../synthetic/access';
import { installSyntheticHub, type SyntheticHub } from '../../synthetic/synthetic-hub';
import { instruction } from '../../synthetic/tunnels';
import { expect, test as base } from '../../test-hub';

const test = base.extend<{ remote: { hub: SyntheticHub; keys: string[] } }>({
  remote: async ({ context }, use) => {
    const keys: string[] = [];
    const hub = await installSyntheticHub(context, { monitors: ['10', '21'], onRemoteKey: frame => keys.push(frame) });
    await hub.signIn();
    await use({ hub, keys });
  },
  hub: async ({ remote }, use) => { await use(remote.hub); },
});

const ANDROID = 'Mozilla/5.0 (Linux; Android 15) AppleWebKit/537.36 Mobile';

test.use({
  hasTouch: true, reducedMotion: 'reduce', viewport: { width: 320, height: 568 },
  userAgent: ANDROID,
});

test('MOB-021: phone composition keeps preedit local and sends committed keys exactly once', async ({ page, remote, watch }, info) => {
  const { keys } = remote;
  await page.goto('/devices');
  const open = page.getByRole('button', { name: 'VNC to mac-mini' });
  await expect(open).toBeVisible();
  await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
  await open.tap();
  const field = page.getByRole('textbox', { name: 'Type on remote computer' });
  await field.tap();
  await expect(field).toHaveAttribute('placeholder', 'Typing');
  await field.evaluate((input: HTMLInputElement) => {
    input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
    input.value = 'ni';
    input.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertCompositionText', isComposing: true }));
    for (const key of ['Backspace', 'Enter']) {
      input.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key, isComposing: true }));
    }
  });
  await expect(field).toHaveValue('ni');
  await expect(page.locator('.typing svg')).toBeHidden();
  await page.screenshot({ path: info.outputPath('preedit.png'), scale: 'css', animations: 'disabled' });
  expect(keys).toEqual([]);
  const blocked = await field.evaluate((input: HTMLInputElement) => {
    const refused = ['insertFromPaste', 'insertFromDrop'].map(inputType =>
      !input.dispatchEvent(new InputEvent('beforeinput', { bubbles: true, cancelable: true, inputType, isComposing: true })),
    );
    input.value = '你😀';
    input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true, data: input.value }));
    input.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertFromComposition', data: input.value }));
    return refused;
  });
  expect(blocked).toEqual([true, true]);
  await expect(field).toHaveValue('');
  await expect(page.locator('.typing svg')).toBeVisible();
  await field.press('Enter');
  await field.press('Backspace');
  const expected = [0x01004f60, 0x0101f600, 0xff0d, 0xff08].flatMap(code => [instruction('key', code, 1), instruction('key', code, 0)]);
  await expect.poll(() => keys).toEqual(expected);
  await field.blur();
  await expect(field).toHaveAttribute('placeholder', 'Type');
  expect(keys).toEqual(expected);
  expect(watch.pageErrors).toEqual([]);
});

async function expectDisplayLabel(bar: Locator): Promise<void> {
  const picker = bar.getByRole('combobox', { name: 'Displays' });
  await expect(picker).toHaveValue('all');
  await bar.page().evaluate(() => document.fonts.ready.then(() => undefined));
  const spare = await picker.evaluate((select: HTMLSelectElement) => {
    const style = getComputedStyle(select);
    const label = document.createElement('span');
    label.style.cssText = 'position:absolute;white-space:pre;visibility:hidden';
    label.style.font = style.font;
    label.style.letterSpacing = style.letterSpacing;
    label.textContent = select.selectedOptions[0]?.text ?? '';
    document.body.append(label);
    const width = label.getBoundingClientRect().width;
    label.remove();
    return select.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight) - width;
  });
  expect(spare, 'All displays must fit before the arrow').toBeGreaterThanOrEqual(0);
}

for (const [device, userAgent] of [['Android', ANDROID], ['iPhone', IPHONE]] as const) {
  test.describe(device + ' VNC input after rotation', () => {
    test.use({ userAgent });
    test('MOB-021: keep shortcut navigation local and resume typing after rotation', async ({ page, remote, watch }, info) => {
      await page.goto('/devices');
      const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
      await expect(connect).toBeVisible();
      await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
      await connect.tap();
      const bar = page.locator('.toolbar.docked');
      const field = bar.getByRole('textbox', { name: 'Type on remote computer' });
      const keys = bar.getByRole('button', { name: 'Keys', exact: true });
      await field.tap();
      await expect(field).toBeFocused();
      await keys.tap();
      const menu = bar.getByRole('menu', { name: 'Keys' });
      const items = menu.getByRole('menuitem');
      await expect(items.first()).toBeFocused();
      await page.keyboard.press('End');
      await expect(items.last()).toBeFocused();
      await page.setViewportSize({ width: 568, height: 320 });
      await expect(menu).toBeInViewport({ ratio: 0.99 });
      await expect(items.last()).toBeInViewport({ ratio: 0.99 });
      await expect(items.last()).toBeFocused();
      await expectPhoneFrame(page);
      await expectDisplayLabel(bar);
      await page.screenshot({ path: info.outputPath('rotated-menu.png'), animations: 'disabled', scale: 'css' });
      // Just above the icon breakpoint, keep all six controls usable alongside the full label.
      await page.setViewportSize({ width: 530, height: 320 });
      const controls = bar.locator('button:not([role="menuitem"]), select, input');
      await expect(controls).toHaveCount(6);
      for (const control of await controls.all()) {
        await expect(control).toBeInViewport({ ratio: 0.99 });
        expect((await control.boundingBox())?.width).toBeGreaterThanOrEqual(44);
      }
      await expect(items.last()).toBeFocused();
      await page.screenshot({ path: info.outputPath('narrow-landscape.png'), animations: 'disabled', scale: 'css' });
      await page.keyboard.press('Escape');
      await expect(menu).toHaveCount(0);
      await expect(keys).toBeFocused();
      await page.keyboard.press('Tab');
      await expect(field).toBeFocused();
      await page.setViewportSize({ width: 320, height: 568 });
      await expect(field).toBeInViewport({ ratio: 0.99 });
      await expect(field).toBeFocused();
      await expect(field).toHaveAttribute('placeholder', 'Typing');
      await page.screenshot({ path: info.outputPath('typing-again.png'), animations: 'disabled', scale: 'css' });
      expect(remote.keys).toEqual([]);
      await page.keyboard.insertText('a');
      await expect.poll(() => remote.keys).toEqual([instruction('key', 97, 1), instruction('key', 97, 0)]);
      await expect(field).toHaveValue('');
      expect(remote.hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

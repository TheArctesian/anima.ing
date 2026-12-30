import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

function refuseOnce(draft: string) {
  const remove = Storage.prototype.removeItem;
  Storage.prototype.removeItem = function (key) {
    if (this === localStorage && this.getItem(key)?.includes(draft)) {
      Storage.prototype.removeItem = remove;
      throw new DOMException('Synthetic denied removal', 'SecurityError');
    }
    remove.call(this, key);
  };
}

for (const [width, height, theme] of [[320, 680, 'dark'], [390, 844, 'light'], [1280, 800, 'dark']] as const) {
  const touch = width < 640;
  test.describe('Clear chat recovery at ' + width, () => {
    test.use({ viewport: { width, height }, signedIn: true, hasTouch: touch });
    test('keep the saved draft after failed removal and retry in ' + theme, async ({ page, context, watch }, info) => {
      const prompt = 'Review the backup schedule';
      const plainChat = { model: 'local-model', prompt, reply: 'Unused' };
      await installDesktopShell(context, { ...EVERY_STATE, plainChat });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
      await page.goto('/code');
      const activate = (item: Locator) => touch ? item.tap() : item.press('Enter');
      await activate(page.getByRole('button', { name: 'Chat mode' }));
      const message = page.getByRole('form', { name: 'Chat composer' }).getByRole('textbox');
      await message.fill(prompt);
      const saved = () => page.evaluate(text => Object.values(localStorage).some(value => value.includes(text)), prompt);
      await expect.poll(saved).toBe(true);
      await activate(page.getByRole('button', { name: 'Chat options' }));
      await activate(page.getByRole('menuitem', { name: 'Clear chat…' }));
      const modal = page.getByRole('dialog', { name: 'Clear this chat?' });
      const cancel = modal.getByRole('button', { name: 'Cancel' });
      const clear = modal.getByRole('button', { name: 'Clear chat' });
      await expect(cancel).toBeFocused();
      await page.evaluate(refuseOnce, prompt);
      await activate(clear);
      const alert = modal.getByRole('alert');
      await expect(alert).toContainText('Chat could not clear');
      await expect(message).toHaveText(prompt);
      expect(await saved()).toBe(true);
      for (const item of [alert, cancel, clear]) await expect(item).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('refused.png'), animations: 'disabled', scale: 'css' });
      if (touch) {
        for (const action of [cancel, clear]) {
          // Check the layout target and the rendered target once the pressed state settles.
          const size = await action.evaluate(node => node instanceof HTMLButtonElement ? Math.min(node.offsetWidth, node.offsetHeight) : 0);
          expect(size).toBeGreaterThanOrEqual(44);
          await expect.poll(async () => {
            const box = await action.boundingBox();
            return Math.min(box?.width ?? 0, box?.height ?? 0);
          }).toBeGreaterThanOrEqual(44);
        }
      }
      await expect(alert).not.toContainText('Reload');
      await activate(clear);
      await expect(modal).toBeHidden();
      await expect(message).toBeFocused();
      await expect(message).toBeEmpty();
      await expect.poll(saved).toBe(false);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const width of [320, 1024]) test.describe('Clear chat conflict at ' + width, () => {
  const phone = width === 320;
  test.use({ signedIn: true, hasTouch: phone, viewport: { width, height: 720 } });
  test('review a newer draft before clearing a conversation', async ({ page, context, watch }, info) => {
    const prompt = 'Review the backup schedule';
    const updated = 'Move the backup to Sunday';
    const plainChat = { model: 'local-model', prompt, reply: 'Unused' };
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode' }).press('Enter');
    const message = page.getByRole('form', { name: 'Chat composer' }).getByRole('textbox');
    await message.fill(prompt);
    const savedDraft = () => page.evaluate(() => {
      const key = Object.keys(localStorage).find(name => name.startsWith('anima.plain-chat.conversation.v1:'));
      return key ? localStorage.getItem(key) : null;
    });
    await expect.poll(savedDraft).toContain(JSON.stringify(prompt));
    const other = await context.newPage();
    await other.goto('/code');
    await other.getByRole('button', { name: 'Chat mode' }).press('Enter');
    const draft = other.getByRole('form', { name: 'Chat composer' }).getByRole('textbox');
    await expect(draft).toHaveText(prompt);
    await page.getByRole('button', { name: 'Chat options' }).press('Enter');
    await page.getByRole('menuitem', { name: 'Clear chat…' }).press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Clear this chat?' });
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await draft.fill(updated);
    // The other page's input can settle before WebKit propagates its write to the clearing page.
    await expect.poll(savedDraft).toContain(JSON.stringify(updated));
    await expect(message).toHaveText(prompt);
    const clear = dialog.getByRole('button', { name: 'Clear chat' });
    if (phone) {
      await page.evaluate(() => { document.documentElement.style.fontSize = '150%'; });
      await clear.tap();
      await expect(page.getByText('What can I help with?', { exact: true })).toBeHidden();
    } else await clear.press('Enter');
    await expect(dialog.getByRole('alert')).toContainText('changed in another window');
    await expect(clear).toHaveCount(0);
    const cancel = dialog.getByRole('button', { name: 'Cancel' });
    await expect(cancel).toBeFocused();
    await expect(cancel).toBeInViewport({ ratio: 1 });
    await expect(dialog.getByRole('alert')).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('conflict.png'), animations: 'disabled', scale: 'css' });
    if (phone) await cancel.tap();
    else await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await other.close();
    await page.reload();
    await expect(message).toHaveText(updated);
    expect(watch.pageErrors).toEqual([]);
  });
});

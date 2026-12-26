import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, viewport: { width: 1024, height: 720 } });

async function checkFolder(page: Page, chats: Locator, message: Locator) {
  await chats.getByRole('button', { name: 'New chat', exact: true }).press('Enter');
  await message.fill('Unfiled notes');
  const other = chats.getByRole('button', { name: 'Open chat Unfiled notes', exact: true });
  await expect(other).toBeVisible();
  await chats.getByRole('button', { name: 'Filter chats' }).press('Enter');
  const folder = page.getByRole('menuitem', { name: 'Operations', exact: true });
  await expect(folder).toBeVisible();
  await expect(page.getByRole('menuitem', { name: 'Discard me' })).toHaveCount(0);
  await folder.press('Enter');
  await expect(folder).toHaveCount(0);
  await expect(chats.getByRole('paragraph').filter({ hasText: /^Operations$/ })).toBeVisible();
  await expect(other).toBeHidden();
  await expect(chats.getByRole('button', { name: 'Open chat Weekly checks', exact: true })).toBeVisible();
}

for (const theme of ['dark', 'light']) {
  test('DS-10: reject a blank Chat title, cancel and move the original draft by keyboard in ' + theme, async ({ page, context, watch }, info) => {
    const prompt = 'Review uptime';
    const plainChat = { model: 'local-model', prompt, reply: 'Unused' };
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await context.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ reducedMotion: theme === 'dark' ? 'no-preference' : 'reduce' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode' }).press('Enter');
    const message = page.getByRole('form', { name: 'Chat composer' }).getByRole('textbox');
    await message.fill(prompt);
    const chats = page.getByRole('complementary', { name: 'Conversations' });
    const options = chats.getByRole('button', { name: 'Options for ' + prompt, exact: true });
    const dialog = page.getByRole('dialog', { name: 'Rename or move chat' });
    const title = dialog.getByLabel('Title');
    const folder = dialog.getByLabel('Folder');
    const save = dialog.getByRole('button', { name: 'Save' });
    async function rename() {
      await options.press('Enter');
      await page.getByRole('menuitem', { name: 'Rename or move…' }).press('Enter');
      await expect(title).toBeFocused();
      await expect(title).toHaveValue(prompt);
      await expect(folder).toHaveValue('');
      await expect(dialog).toHaveCSS('opacity', '1');
    }

    await rename();
    await folder.fill('Discard me');
    await title.fill('   ');
    await expect(save).toBeDisabled();
    await page.screenshot({ path: info.outputPath('blank.png'), scale: 'css', animations: 'disabled' });
    await expect(title).toHaveAttribute('aria-invalid', 'true');
    await expect(title).toHaveAccessibleDescription('Enter a chat title.');
    await page.keyboard.press('Enter');
    await expect(title).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(options).toBeFocused();
    await rename();
    await title.fill('  Weekly checks  ');
    await expect(save).toBeEnabled();
    await expect(title).not.toHaveAttribute('aria-invalid', 'true');
    await expect(title).toHaveAccessibleDescription('');
    await page.keyboard.press('Tab');
    await expect(folder).toBeFocused();
    await page.keyboard.type('  Operations  ');
    await page.keyboard.press('Enter');
    await expect(dialog).toBeHidden();
    await expect(page.getByRole('heading', { name: 'Weekly checks', exact: true })).toBeVisible();
    await page.reload();
    await expect(message).toHaveText(prompt);
    await checkFolder(page, chats, message);
    await page.screenshot({ path: info.outputPath('moved.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

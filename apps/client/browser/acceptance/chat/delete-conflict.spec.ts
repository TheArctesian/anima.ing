import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, viewport: { width: 1024, height: 720 } });

for (const theme of ['dark', 'light']) {
  test('DS-10: protect a saved Chat draft changed in another window during deletion in ' + theme, async ({ page, context, watch }, info) => {
    const original = 'Deploy to staging';
    const revised = 'Deploy to STAGING';
    const keep = 'Review the queue';
    const plainChat = { model: 'local-model', prompt: original, reply: 'Unused' };
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await context.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ reducedMotion: theme === 'dark' ? 'no-preference' : 'reduce' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode' }).press('Enter');
    const message = page.getByRole('form', { name: 'Chat composer' }).getByRole('textbox');
    const chats = page.getByRole('complementary', { name: 'Conversations' });
    await message.fill(original);
    await expect(chats.getByRole('button', { name: 'Open chat ' + original, exact: true })).toBeVisible();
    const other = await context.newPage();
    await other.goto('/code');
    await other.getByRole('button', { name: 'Chat mode' }).press('Enter');
    const draft = other.getByRole('form', { name: 'Chat composer' }).getByRole('textbox');
    await expect(draft).toHaveText(original);
    await chats.getByRole('button', { name: 'New chat', exact: true }).click();
    await message.fill(keep);

    const dialog = page.getByRole('dialog', { name: 'Delete this chat?' });
    const remove = dialog.getByRole('button', { name: 'Delete chat' });
    async function ask(title: string) {
      await chats.getByRole('button', { name: 'Options for ' + title, exact: true }).press('Enter');
      await page.getByRole('menuitem', { name: 'Delete…' }).press('Enter');
      await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
      await expect(dialog).toContainText(title);
      await expect(dialog).toHaveCSS('opacity', '1');
    }

    await ask(original);
    await page.screenshot({ path: info.outputPath('confirm.png'), scale: 'css', animations: 'disabled' });
    await draft.fill(revised);
    await expect(other.getByRole('heading', { name: revised, exact: true })).toBeVisible();
    await remove.press('Enter');
    await expect(dialog.getByRole('alert')).toContainText('check for changes in another window');
    await page.screenshot({ path: info.outputPath('changed.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(message).toHaveText(keep);
    await other.close();
    await page.reload();
    await expect(message).toHaveText(keep);
    await ask(revised);
    await remove.press('Enter');
    await expect(dialog).toBeHidden();
    await expect(chats.getByRole('button', { name: /^Open chat / })).toHaveCount(1);
    await page.reload();
    await expect(message).toHaveText(keep);
    await expect(chats.getByRole('button', { name: 'Open chat ' + revised, exact: true })).toHaveCount(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

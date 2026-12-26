import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({
  signedIn: true, hasTouch: true,
  userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36',
});

for (const theme of ['dark', 'light'] as const) {
  test(`DS-10: recover a long draft after a failed attachment and send from a narrow Linux touch window in ${theme}`, async ({ context, page, watch }, info) => {
    const prompt = 'Review the attached notes. ' + 'Compare uptime and memory across machines. '.repeat(20) + 'Include a summary.';
    const plainChat = { model: 'local-model', prompt, reply: 'Here is the summary.' };
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
    await message.fill(prompt);
    const picker = page.waitForEvent('filechooser');
    await form.getByRole('button', { name: 'Attach files' }).tap();
    await (await picker).setFiles([
      { name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('All sites up') },
      { name: 'blank.txt', mimeType: 'text/plain', buffer: Buffer.alloc(0) },
    ]);
    const error = form.getByRole('alert');
    await expect(error).toContainText('The file is empty');
    await expect(send).toBeDisabled();
    await page.setViewportSize({ width: 360, height: 740 });
    const remove = form.getByRole('button', { name: 'Remove notes.txt' });
    await expect(remove).toBeInViewport({ ratio: 1 });
    await expect(error).toBeInViewport({ ratio: 1 });
    await expect(send).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('rejected.png'), animations: 'disabled' });
    await form.getByRole('button', { name: 'Dismiss file error' }).tap();
    await expect(error).toBeHidden();
    await expect(remove).toBeVisible();
    await expect.poll(() => message.innerText()).toBe(prompt);
    await expect(send).toBeEnabled();
    await remove.tap();
    await expect(remove).toBeHidden();
    await send.tap();
    const reply = page.getByRole('article', { name: 'Reply from local-model' });
    await expect(reply).toContainText(plainChat.reply);
    await expect(form).toHaveCSS('translate', 'none');
    await expect(page.locator('.chat .exchange')).toHaveCSS('translate', 'none');
    await expect(reply.getByRole('button', { name: 'Copy reply' })).toBeInViewport({ ratio: 1 });
    await expect.poll(async () => {
      const [bottom, top] = await Promise.all([
        reply.evaluate(node => node.getBoundingClientRect().bottom),
        form.evaluate(node => node.getBoundingClientRect().top),
      ]);
      return bottom - top;
    }).toBeLessThanOrEqual(1);
    await expect(message).toHaveText('');
    await page.screenshot({ path: info.outputPath('sent.png'), animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [width, theme] of [[360, 'dark'], [660, 'light']] as const) {
  test(`DS-10: keep two drafts separate after a blocked switch at ${width}px`, async ({ context, page, watch }, info) => {
    const first = 'Check the disks';
    const second = 'Review uptime';
    const plainChat = { model: 'local-model', prompt: first, reply: 'Unused' };
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.setViewportSize({ width: 1200, height: 800 });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const chats = page.getByRole('complementary', { name: 'Conversations' });
    const row = (title: string) => chats.getByRole('button', { name: 'Open chat ' + title, exact: true });
    const list = page.getByRole('button', { name: 'Toggle the chat list' });
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    await message.fill(first);
    await expect(row(first)).toHaveAttribute('aria-current', 'true');
    await chats.getByRole('button', { name: 'New chat', exact: true }).tap();
    await expect(message).toBeEmpty();
    await message.fill(second);
    await expect(row(second)).toHaveAttribute('aria-current', 'true');
    const picker = page.waitForEvent('filechooser');
    await form.getByRole('button', { name: 'Attach files' }).tap();
    await (await picker).setFiles({ name: 'uptime.txt', mimeType: 'text/plain', buffer: Buffer.from('All sites up') });
    const remove = form.getByRole('button', { name: 'Remove uptime.txt' });
    await expect(remove).toBeEnabled();
    await page.setViewportSize({ width, height: 740 });
    await expect(chats).toBeHidden();
    await list.tap();
    await row(first).tap();
    const blocked = page.getByRole('alert').filter({ hasText: 'remove attachments' });
    await expect(blocked).toBeInViewport({ ratio: 1 });
    await expect(row(second)).toHaveAttribute('aria-current', 'true');
    await page.screenshot({ path: info.outputPath('blocked.png'), animations: 'disabled', scale: 'css' });
    await row(second).tap();
    await expect(message).toHaveText(second);
    await expect(blocked).toBeVisible();
    await remove.tap();
    await expect(remove).toBeHidden();
    await expect(blocked).toBeHidden();
    await page.screenshot({ path: info.outputPath('removed.png'), animations: 'disabled', scale: 'css' });
    await list.tap();
    await row(first).tap();
    await expect(message).toHaveText(first);
    await expect(remove).toBeHidden();
    await page.reload();
    await expect(message).toHaveText(first);
    await page.setViewportSize({ width: 1200, height: 800 });
    await expect(row(first)).toHaveAttribute('aria-current', 'true');
    await row(second).press('Enter');
    await expect(message).toHaveText(second);
    await expect(remove).toBeHidden();
    expect(watch.pageErrors).toEqual([]);
  });
}

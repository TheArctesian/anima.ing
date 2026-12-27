import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

for (const theme of ['dark', 'light']) {
  test('DS-10: follow the Chat toolbar forward and back by keyboard in ' + theme, async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    const plainChat = { model: 'local-model', prompt: 'Leave this draft intact.', reply: 'Not sent.' };
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    const attach = form.getByRole('button', { name: 'Attach files', exact: true });
    const settings = form.getByRole('button', { name: /^Chat settings/ });
    const model = form.getByRole('button', { name: 'Model, local-model' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    await expect(model).toBeVisible();
    await message.focus();
    const prefix = info.project.name === 'webkit' ? 'Alt+' : '';
    for (const control of [attach, settings, model, send]) {
      await page.keyboard.press(prefix + 'Tab');
      await expect(control).toBeFocused();
      await expect(control).toBeInViewport({ ratio: 1 });
    }
    await expect(send).toBeDisabled();
    await page.keyboard.press('Enter');
    await expect(send).toBeFocused();
    await expect(form.getByRole('heading')).toBeVisible();
    await page.screenshot({ path: info.outputPath('disabled.png'), animations: 'disabled' });
    for (const control of [model, settings, attach, message]) {
      await page.keyboard.press(prefix + 'Shift+Tab');
      await expect(control).toBeFocused();
    }
    await page.keyboard.type(plainChat.prompt);
    await expect(send).toBeEnabled();
    await expect(message).toHaveText(plainChat.prompt);
    await expect(page.getByRole('article')).toHaveCount(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

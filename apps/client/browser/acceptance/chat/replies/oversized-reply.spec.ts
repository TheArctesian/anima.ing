import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const draft = 'Review disk usage';
const plainChat = { model: 'local-model', prompt: draft + ' briefly', reply: 'Disk usage is stable.' };

interface Calls { sent: string[]; stopped: string[]; lengths: number[] }

// Cross the cumulative display limit by one character. Neither chunk exceeds it alone.
function overflowFirstReply() {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
  const invoke = shell.invoke;
  const calls: Calls = { sent: [], stopped: [], lengths: [] };
  Reflect.set(window, 'replyCalls', calls);
  shell.invoke = (name, args) => {
    if (name === 'model_chat_cancel') {
      calls.stopped.push(String(args?.['requestId']));
      return Promise.resolve();
    }
    if (name !== 'model_chat_send') return invoke(name, args);
    const input = args?.['input'] as { requestId: string; messages: unknown[] };
    calls.sent.push(input.requestId);
    calls.lengths.push(input.messages.length);
    if (calls.sent.length > 1) return invoke(name, args);
    const channel = args?.['onEvent'] as { onmessage: (event: { text: string }) => void };
    channel.onmessage({ text: 'Partial' });
    channel.onmessage({ text: 'x'.repeat(512_001 - 'Partial'.length) });
    channel.onmessage({ text: 'Late fragment' });
    return Promise.resolve();
  };
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Chat reply limit at ' + width, () => {
    test.use({ signedIn: true, viewport: { width, height: 844 }, reducedMotion: 'reduce' });
    test('edit the restored draft by keyboard after an oversized reply', async ({ page, context, watch, browserName }, info) => {
      await installDesktopShell(context, { ...EVERY_STATE, plainChat });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code');
      await page.getByRole('button', { name: 'Chat mode', exact: true }).press('Enter');
      const form = page.getByRole('form', { name: 'Chat composer' });
      const message = form.getByRole('textbox', { name: 'Message' });
      const send = form.getByRole('button', { name: 'Send', exact: true });
      const replies = page.getByRole('article', { name: 'Reply from local-model' });
      const alert = form.getByRole('alert');
      await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
      await page.evaluate(overflowFirstReply);
      const calls = () => page.evaluate(() => Reflect.get(window, 'replyCalls') as Calls);
      await message.fill(draft);
      await message.press('Enter');
      await expect(alert).toHaveText('The reply was too large to display. Your message is still in the draft.');
      await expect(replies).toHaveCount(0);
      await expect(message).toHaveText(draft);
      await expect(send).toBeEnabled();
      const refused = await calls();
      expect(refused.sent).toHaveLength(1);
      expect(refused.stopped).toEqual(refused.sent);

      await form.getByRole('button', { name: 'Attach files' }).focus();
      const mac = process.platform === 'darwin';
      await page.keyboard.press(mac && browserName === 'webkit' ? 'Alt+Shift+Tab' : 'Shift+Tab');
      await expect(message).toBeFocused();
      for (const item of [alert, message, send]) await expect(item).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('restored.png'), animations: 'disabled', scale: 'css' });
      await page.keyboard.press(mac ? 'Meta+ArrowRight' : 'End');
      await page.keyboard.insertText(' briefly');
      await expect(message).toHaveText(plainChat.prompt);
      await page.keyboard.press('Enter');
      await expect(replies).toHaveCount(1);
      await expect(replies).toContainText(plainChat.reply);
      // The final text can arrive before the stream ends and the welcome heading leaves.
      await expect(send).toBeVisible();
      await expect(send).toBeDisabled();
      await expect(form.locator('h2')).toHaveCount(0);
      await expect(replies.getByText(plainChat.model, { exact: true })).toBeVisible();
      await expect(replies.getByText(/First text in/)).toBeVisible();
      await expect(replies).not.toContainText(/Partial|Late fragment/);
      await expect(alert).toBeHidden();
      await expect(message).toBeEmpty();
      const retried = await calls();
      expect(retried.sent).toHaveLength(2);
      expect(retried.lengths).toEqual([1, 1]);
      expect(retried.sent[1]).not.toEqual(refused.sent[0]);
      expect(retried.stopped).toEqual(refused.stopped);
      await page.screenshot({ path: info.outputPath('retried.png'), animations: 'disabled', scale: 'css' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const followup = { prompt: 'What should I check first?', reply: 'Check the latest disk reading.' };
const plainChat = { model: 'local-model', prompt: 'What changed?', reply: 'The disk is nearly full.', followup };

/** Interrupt only the next request, after the reader has seen partial output. */
function interruptNextReply(): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
  const invoke = shell.invoke;
  shell.invoke = (name, args) => {
    if (name !== 'model_chat_send') return invoke(name, args);
    shell.invoke = invoke;
    const channel = args?.['onEvent'] as { onmessage: (event: { text: string }) => void };
    channel.onmessage({ text: 'Partial suggestion' });
    return new Promise((_, reject) => {
      window.addEventListener('drop-reply', () => { reject(new Error('Synthetic transport detail')); }, { once: true });
      window.addEventListener('late-reply', () => { channel.onmessage({ text: 'Late suggestion' }); }, { once: true });
    });
  };
}

for (const theme of ['dark', 'light']) {
  for (const touch of [false, true]) {
    const viewport = touch ? { width: 390, height: 844 } : { width: 1280, height: 800 };
    test.describe(`DS-10: Chat recovery in ${theme} at ${String(viewport.width)}px`, () => {
      test.use({ viewport, hasTouch: touch, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });

      test('an interrupted reply restores the draft and retries with the completed history', async ({ context, page }, info) => {
        await installDesktopShell(context, { ...EVERY_STATE, plainChat });
        await (await installSyntheticHub(context)).signIn();
        await page.addInitScript((choice) => localStorage.setItem('anima.theme', choice), theme);
        await page.goto(`${HUB_ORIGIN}/code`);
        await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
        const composer = page.getByRole('form', { name: 'Chat composer' });
        const message = composer.getByRole('textbox', { name: 'Message' });
        const replies = page.getByRole('article', { name: 'Reply from local-model' });
        const send = composer.getByRole('button', { name: 'Send', exact: true });
        await expect(composer.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
        await message.fill(plainChat.prompt);
        await message.press('Enter');
        await expect(replies).toContainText(plainChat.reply);
        await expect(send).toBeVisible();
        const prompts = page.locator('.chat .bubble');
        await expect(prompts).toHaveCSS('translate', 'none');
        await expect(composer).toHaveCSS('translate', 'none');

        await page.evaluate(interruptNextReply);
        await message.fill(followup.prompt);
        await message.press('Enter');
        await expect(replies.nth(1)).toContainText('Partial suggestion');
        await expect(composer.getByRole('button', { name: 'Stop generation' })).toBeVisible();
        await expect(prompts.last()).toHaveCSS('translate', 'none');
        await page.evaluate(() => window.dispatchEvent(new Event('drop-reply')));
        const alert = composer.getByRole('alert');
        await expect(alert).toHaveText('The model could not finish the reply. Your message is still in the draft.');
        await expect(alert).toBeInViewport({ ratio: 1 });
        await expect(message).toHaveText(followup.prompt);
        await expect(prompts).toHaveCount(1);
        await expect(replies).toHaveCount(1);
        await expect(replies).toContainText(plainChat.reply);
        await expect(send).toBeEnabled();
        await expect(send).toBeInViewport({ ratio: 1 });
        await page.screenshot({ path: info.outputPath('interrupted.png'), animations: 'disabled' });

        if (touch) await send.tap();
        else await message.press('Enter');
        await expect(replies.nth(1)).toContainText(followup.reply);
        await page.evaluate(() => window.dispatchEvent(new Event('late-reply')));
        await expect(prompts).toHaveCount(2);
        await expect(prompts.last()).toHaveCSS('translate', 'none');
        await expect(replies.last().locator('.facts')).toHaveCSS('opacity', '1');
        await expect(alert).toBeHidden();
        await expect(replies).toHaveCount(2);
        await expect(replies.nth(1)).not.toContainText('suggestion');
        await expect(message).toHaveText('');
        await page.screenshot({ path: info.outputPath('recovered.png'), animations: 'disabled' });
      });
    });
  }
}

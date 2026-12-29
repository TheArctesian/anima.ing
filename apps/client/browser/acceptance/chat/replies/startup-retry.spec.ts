import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const plainChat = { model: 'local-model', prompt: 'Check the backup.', reply: 'Backup complete.' };
interface Request {
  requestId: string;
  messages: { role: string; content: string }[];
}

/** Refuse startup before any token. Hold the retry so a second Enter and a late first token are deterministic. */
function refuseStartup(): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
  const invoke = shell.invoke;
  const requests: Request[] = [];
  Reflect.set(window, 'chatSends', requests);
  shell.invoke = (name, args) => {
    if (name !== 'model_chat_send') return invoke(name, args);
    requests.push(args?.['input'] as Request);
    const channel = args?.['onEvent'] as { onmessage: (event: { progress: string } | { text: string }) => void };
    channel.onmessage({ progress: 'load' });
    if (requests.length === 1) return new Promise((_, reject) => {
      window.addEventListener('refuse', () => {
        channel.onmessage({ progress: 'queue_full' });
        reject(new Error('Private runtime detail'));
      }, { once: true });
      window.addEventListener('late', () => channel.onmessage({ text: 'Discarded first reply' }), { once: true });
    });
    return new Promise(resolve => {
      window.addEventListener('release', () => resolve(invoke(name, args)), { once: true });
    });
  };
}

test.use({ signedIn: true, viewport: { width: 960, height: 768 } });

async function startChat(page: Page, theme: 'dark' | 'light', browserName: string) {
  await installDesktopShell(page.context(), { ...EVERY_STATE, plainChat });
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await page.goto('/code');
  await page.getByRole('button', { name: 'Chat mode', exact: true }).press('Enter');
  const form = page.getByRole('form', { name: 'Chat composer' });
  await expect(form.getByRole('button', { name: 'Model, ' + plainChat.model })).toBeVisible();
  const message = form.getByRole('textbox', { name: 'Message' });
  const reply = page.getByRole('article', { name: 'Reply from ' + plainChat.model });
  const stop = form.getByRole('button', { name: 'Stop generation' });
  const send = form.getByRole('button', { name: 'Send', exact: true });
  const alert = form.getByRole('alert');
  const advance = (event: string) => page.evaluate(name => window.dispatchEvent(new Event(name)), event);
  const sends = () => page.evaluate(() => Reflect.get(window, 'chatSends') as Request[]);
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.evaluate(() => document.fonts.ready);
  await page.evaluate(refuseStartup);
  await message.fill(plainChat.prompt);
  await message.press('Enter');
  await expect(reply.getByRole('status')).toContainText('Preparing the model');
  const options = page.getByRole('button', { name: 'Chat options', exact: true });
  async function focusStop() {
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    for (let i = 0; i < 5 && !await stop.evaluate(el => el === document.activeElement); i++) await page.keyboard.press(tab);
    await expect(stop).toBeFocused();
    await expect(stop).toBeInViewport({ ratio: 1 });
  }
  return { form, message, reply, stop, send, alert, advance, sends, options, focusStop };
}

for (const [theme, target] of [['dark', 'Stop'], ['light', 'Stop'], ['light', 'Chat options']] as const) {
  test('DS-10: retry a full local queue from ' + target + ' before the first token in ' + theme, async ({ page, watch, browserName }, info) => {
    const { form, message, reply, send, alert, advance, sends, options, focusStop } = await startChat(page, theme, browserName);
    await focusStop();
    if (target === 'Chat options') await options.focus();
    await advance('refuse');
    await expect(alert).toHaveText('The local queue is full. Try again in a few seconds. Your message is still in the draft.');
    await expect(form).toHaveCSS('translate', 'none');
    await expect(reply).toHaveCount(0);
    await expect(message).toHaveText(plainChat.prompt);
    await expect(send).toBeEnabled();
    for (const item of [alert, message, send]) await expect(item).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('refusal.png'), scale: 'css', animations: 'disabled' });
    if (target === 'Chat options') {
      await expect(options).toBeFocused();
      await message.focus();
    }
    await expect(message).toBeFocused();
    expect(await sends()).toHaveLength(1);
    await page.keyboard.press('Enter');
    await page.keyboard.press('Enter');
    await expect(reply.getByRole('status')).toContainText('Preparing the model');
    await expect(alert).toHaveCount(0);
    await advance('late');
    await advance('release');
    await expect(reply).toHaveCount(1);
    await expect(reply).toContainText(plainChat.reply);
    await expect(reply).not.toContainText('Discarded first reply');
    await expect(send).toBeDisabled();
    await expect(message).toBeEmpty();
    const calls = await sends();
    expect(calls).toHaveLength(2);
    expect(calls[1]?.requestId).not.toEqual(calls[0]?.requestId);
    expect(calls[1]?.messages).toEqual(calls[0]?.messages);
    expect(calls[0]?.messages).toEqual([{ role: 'user', content: expect.stringMatching(/User request:\nCheck the backup\.$/) }]);
    await page.screenshot({ path: info.outputPath('recovered.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const target of ['Stop', 'Chat options'] as const) {
  test('DS-10: a successful Chat reply finishes while focus is on ' + target, async ({ page, watch, browserName }, info) => {
    const { message, reply, stop, send, alert, advance, sends, options, focusStop } = await startChat(page, 'dark', browserName);
    await advance('refuse');
    await expect(alert).toContainText('The local queue is full.');
    await expect(message).toHaveText(plainChat.prompt);
    await expect(send).toBeEnabled();
    await message.press('Enter');
    await expect(reply.getByRole('status')).toContainText('Preparing the model');
    await expect(alert).toHaveCount(0);
    await focusStop();
    if (target === 'Chat options') {
      await options.focus();
      await expect(options).toBeFocused();
    }

    await advance('release');
    await expect(reply).toHaveCount(1);
    await expect(reply).toContainText(plainChat.reply);
    await expect(stop).toBeHidden();
    await expect(send).toBeDisabled();
    await expect(message).toBeEmpty();
    const destination = target === 'Stop' ? message : options;
    await expect(destination).toBeFocused();
    await expect(destination).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('completed.png'), scale: 'css', animations: 'disabled' });

    if (target === 'Stop') {
      // Type through the keyboard so the test cannot restore lost focus itself.
      await page.keyboard.type('Next question');
      await expect(message).toHaveText('Next question');
      await expect(send).toBeEnabled();
    }
    expect(await sends()).toHaveLength(2);
    expect(watch.pageErrors).toEqual([]);
  });
}

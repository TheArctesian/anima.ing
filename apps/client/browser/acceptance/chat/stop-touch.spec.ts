import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true });

const plainChat = {
  model: 'local-model-with-a-long-display-name',
  prompt: 'Review the latest changes and summarise the risks.',
  reply: 'Reviewing the last few changes before preparing a summary of the risks.',
  pace: 500,
};

for (const [width, height, size] of [[320, 680, 200], [390, 844, 200], [320, 680, 100]] as const) {
  test(`DS-10: stop a streaming reply by touch at ${width}px and ${size}% text and recover the draft`, async ({ page, context }, info) => {
    const theme = width === 320 ? 'dark' : 'light';
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: width === 320 ? 'no-preference' : 'reduce' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const model = form.getByRole('button', { name: 'Model, ' + plainChat.model });
    const message = form.getByRole('textbox', { name: 'Message' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    await expect(model).toBeVisible();
    await page.evaluate(scale => { document.documentElement.style.fontSize = scale + '%'; }, size);
    await page.evaluate(() => document.fonts.ready);
    await expect(send).toBeDisabled();
    await message.focus();
    for (const button of [form.getByRole('button', { name: 'Attach files' }), form.getByRole('button', { name: 'Chat settings' }), model, send]) {
      await page.keyboard.press('Tab');
      await expect(button).toBeFocused();
    }
    await message.fill(plainChat.prompt);
    await send.tap();
    const reply = page.getByRole('article', { name: 'Reply from ' + plainChat.model });
    await expect(reply).toContainText('Reviewing');
    const stop = form.getByRole('button', { name: 'Stop generation' });
    await expect(stop).toBeInViewport({ ratio: 1 });
    await expect(stop).toBeEnabled();
    expect(await stop.evaluate(el => el instanceof HTMLButtonElement ? Math.min(el.offsetWidth, el.offsetHeight) : 0)).toBeGreaterThanOrEqual(44);
    await page.screenshot({ path: info.outputPath('streaming.png'), scale: 'css' });
    await stop.tap();
    await expect(stop).toBeHidden();
    await expect(message).toHaveText(plainChat.prompt);
    await expect(send).toBeEnabled();
    await expect(send).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('restored.png'), scale: 'css' });
  });
}

// Keep the first stream alive beyond Stop and its retry, independently of wall-clock timing.
function holdFirstStream() {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
  const invoke = shell.invoke;
  const calls = { sent: [] as string[], stopped: [] as string[] };
  Reflect.set(window, 'streamCalls', calls);
  shell.invoke = (name, args) => {
    if (name === 'model_chat_cancel') {
      calls.stopped.push(String(args?.['requestId']));
      return new Promise((_, reject) => {
        Reflect.set(window, 'refuseStop', () => reject(new Error('Synthetic stop refusal')));
      });
    }
    if (name !== 'model_chat_send') return invoke(name, args);
    const input = args?.['input'] as { requestId: string };
    calls.sent.push(input.requestId);
    if (calls.sent.length > 1) return invoke(name, args);
    const channel = args?.['onEvent'] as { onmessage: (event: { text: string }) => void };
    channel.onmessage({ text: 'Partial answer' });
    return new Promise(resolve => {
      Reflect.set(window, 'finishOldStream', () => {
        channel.onmessage({ text: 'Late answer' });
        resolve(null);
      });
    });
  };
}

async function expectUnobscured(warning: Locator) {
  await expect(warning).toBeInViewport({ ratio: 1 });
  expect(await warning.evaluate(el => {
    const { left, top, width, height } = el.getBoundingClientRect();
    return [0.1, 0.5, 0.9].every(part => el.contains(document.elementFromPoint(left + width / 2, top + height * part)));
  })).toBe(true);
}

for (const [width, height, theme] of [[320, 680, 'dark'], [390, 844, 'light'], [320, 640, 'dark']] as const) {
  test(`DS-10: retry an unconfirmed stop without reviving the discarded reply at ${width}px${height === 640 ? ' in a short window' : ''}`, async ({ page, context, watch }, info) => {
    const retry = { model: 'local-model', prompt: 'Review the disk.', reply: 'The disk is healthy.' };
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat: retry });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'dark' ? 'no-preference' : 'reduce' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    const reply = page.getByRole('article', { name: 'Reply from ' + retry.model });
    await expect(form.getByRole('button', { name: 'Model, ' + retry.model })).toBeVisible();
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready);
    await page.evaluate(holdFirstStream);
    await message.fill(retry.prompt);
    await send.tap();
    await expect(reply).toContainText('Partial answer');
    await form.getByRole('button', { name: 'Stop generation' }).tap();
    const pending = form.getByRole('button', { name: 'Stopping', exact: true });
    await expect(pending).toBeDisabled();
    await expect(form).toHaveCSS('translate', 'none');
    await expect(page.getByRole('status').filter({ hasText: 'Stopping reply' })).toBeInViewport({ ratio: 1 });
    await expect(reply).toBeHidden();
    await expect(message).toHaveText(retry.prompt);
    await page.screenshot({ path: info.outputPath('stopping.png'), animations: 'disabled', scale: 'css' });
    const point = await pending.evaluate(el => {
      const { left, top, width, height } = el.getBoundingClientRect();
      return { x: left + width / 2, y: top + height / 2 };
    });
    await page.touchscreen.tap(point.x, point.y);
    await page.evaluate(() => (Reflect.get(window, 'refuseStop') as () => void)());
    const warning = page.getByRole('alert').filter({ hasText: 'the model did not confirm that it stopped' });
    await expect(warning).toBeVisible();
    await page.screenshot({ path: info.outputPath('refused.png'), animations: 'disabled', scale: 'css' });
    await expectUnobscured(warning);
    await expect(send).toBeInViewport({ ratio: 1 });
    await expect(message).toHaveText(retry.prompt);
    await send.tap();
    await expect(reply).toContainText(retry.reply);
    await page.evaluate(() => (Reflect.get(window, 'finishOldStream') as () => void)());
    await expect(warning).toBeHidden();
    await expect(send).toBeDisabled();
    await expect(message).toBeEmpty();
    await expect(reply).toHaveCount(1);
    await expect(reply).toContainText(retry.reply);
    await expect(reply).not.toContainText(/Partial answer|Late answer/);
    const calls = await page.evaluate(() => Reflect.get(window, 'streamCalls') as { sent: string[]; stopped: string[] });
    expect(calls.sent).toHaveLength(2);
    expect(calls.sent[1]).not.toEqual(calls.sent[0]);
    expect(calls.stopped).toEqual([calls.sent[0]]);
    await page.reload();
    await expect(reply).toHaveCount(1);
    await expect(reply).toContainText(retry.reply);
    await expect(reply).not.toContainText(/Partial answer|Late answer/);
    expect(watch.pageErrors).toEqual([]);
  });
}

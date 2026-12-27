import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const draft = 'Review files.';
const note = 'All sites are up.';
const plainChat = { model: 'local-model', prompt: draft + '\n\nAttached file report.txt\n' + note, reply: 'No incidents.' };

function emptyFirstReply(): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
  const invoke = shell.invoke;
  const requests: unknown[] = [];
  Reflect.set(window, 'chatRequests', requests);
  shell.invoke = (name, args) => {
    if (name !== 'model_chat_send') return invoke(name, args);
    requests.push((args?.['input'] as { messages: unknown[] }).messages);
    if (requests.length > 1) return invoke(name, args);
    const channel = args?.['onEvent'] as { onmessage: (event: { text: string }) => void };
    channel.onmessage({ text: '   ' });
    return Promise.resolve();
  };
}

for (const [width, height, scale, theme] of [[390, 844, 200, 'light'], [960, 820, 150, 'dark']] as const) {
  test(`Chat retries an empty reply with the same attachment at ${String(scale)}% in ${theme}`, async ({ context, page }, info) => {
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await (await installSyntheticHub(context)).signIn();
    await page.route(url => url.protocol === 'blob:' && url.origin === HUB_ORIGIN, route => route.continue());
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto(`${HUB_ORIGIN}/code`);
    await page.getByRole('button', { name: 'Chat mode', exact: true }).press('Enter');
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    const remove = form.getByRole('button', { name: 'Remove report.txt' });
    const replies = page.getByRole('article', { name: 'Reply from local-model' });
    await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
    await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
    await page.evaluate(() => document.fonts.ready);
    await message.fill(draft);
    const next = page.waitForEvent('filechooser');
    await form.getByRole('button', { name: 'Attach files', exact: true }).press('Enter');
    await (await next).setFiles({ name: 'report.txt', mimeType: 'text/plain', buffer: Buffer.from(note) });
    await expect(remove).toBeVisible();
    await page.evaluate(emptyFirstReply);
    await message.press('Enter');
    const alert = form.getByRole('alert');
    await expect(alert).toHaveText('The model returned no reply. Your message is still in the draft.');
    await expect(form).toHaveCSS('translate', 'none');
    await page.screenshot({ path: info.outputPath('empty.png'), animations: 'disabled', scale: 'css' });
    await expect(replies).toHaveCount(0);
    await expect(message).toHaveText(draft);
    await expect(send).toBeEnabled();
    for (const item of [alert, remove, send, message]) await expect(item).toBeInViewport({ ratio: 1 });
    const clear = await alert.evaluate(node => {
      const { left, top, width, height } = node.getBoundingClientRect();
      return [0.1, 0.5, 0.9].every(part => node.contains(document.elementFromPoint(left + width / 2, top + height * part)));
    });
    expect(clear).toBe(true);
    await expect(message).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(replies).toContainText(plainChat.reply);
    await expect(replies.getByRole('button', { name: 'Copy reply' })).toBeVisible();
    await expect(alert).toBeHidden();
    await expect(remove).toBeHidden();
    await expect(message).toHaveText('');
    const requests = await page.evaluate(() => Reflect.get(window, 'chatRequests') as unknown[]);
    expect(requests).toHaveLength(2);
    expect(requests[0]).toEqual(requests[1]);
    await page.reload();
    await expect(replies).toHaveCount(1);
    await expect(replies).toContainText(plainChat.reply);
    await expect(page.locator('.chat .bubble')).toContainText(draft);
    await expect(page.getByRole('region', { name: 'Conversation', exact: true })).not.toContainText(note);
  });
}

test('reach an attached follow-up and its error with a short Chat viewport', async ({ context, page }, info) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await installDesktopShell(context, { ...EVERY_STATE, plainChat });
  await (await installSyntheticHub(context)).signIn();
  await page.route(url => url.protocol === 'blob:' && url.origin === HUB_ORIGIN, route => route.continue());
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(HUB_ORIGIN + '/code');
  await page.getByRole('button', { name: 'Chat mode', exact: true }).press('Enter');
  const form = page.getByRole('form', { name: 'Chat composer' });
  const message = form.getByRole('textbox', { name: 'Message' });
  const send = form.getByRole('button', { name: 'Send', exact: true });
  const remove = form.getByRole('button', { name: 'Remove report.txt' });
  await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
  async function attach() {
    await message.fill(draft);
    const next = page.waitForEvent('filechooser');
    await form.getByRole('button', { name: 'Attach files', exact: true }).press('Enter');
    await (await next).setFiles({ name: 'report.txt', mimeType: 'text/plain', buffer: Buffer.from(note) });
    await expect(remove).toBeVisible();
  }
  await attach();
  await message.press('Enter');
  await expect(page.getByRole('article', { name: 'Reply from local-model' })).toContainText(plainChat.reply);
  await expect(remove).toBeHidden();
  await attach();
  await page.evaluate(emptyFirstReply);
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.setViewportSize({ width: 390, height: 480 });
  await message.press('Enter');
  const alert = form.getByRole('alert');
  await expect(alert).toContainText('Your message is still in the draft');
  await expect(alert).toBeInViewport({ ratio: 0.99 });
  await page.screenshot({ path: info.outputPath('short.png'), animations: 'disabled', scale: 'css' });
  const conversation = page.getByRole('region', { name: 'Conversation', exact: true });
  const history = conversation.getByRole('region', { name: 'Messages' });
  await expect(form).toBeInViewport({ ratio: 0.99 });
  expect(await history.evaluate(node => node.clientHeight)).toBeGreaterThanOrEqual(44);
  for (const item of [alert, remove, send, message]) {
    await item.scrollIntoViewIfNeeded();
    await expect(conversation.locator('h1')).toBeInViewport({ ratio: 0.99 });
    await expect(item).toBeInViewport({ ratio: 0.99 });
    expect(await item.evaluate(node => {
      const box = node.getBoundingClientRect();
      return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
    })).toBe(true);
  }
  await expect(message).toHaveText(draft);
  await expect(send).toBeEnabled();
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(remove).toBeInViewport({ ratio: 1 });
  await expect(send).toBeInViewport({ ratio: 1 });
});

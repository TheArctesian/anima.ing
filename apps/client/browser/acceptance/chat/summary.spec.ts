import { expect, test, type Locator, type Page } from '@playwright/test';
import { expectClearNotice, expectCancelRing, returnToMessage } from './history/summary-keyboard';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const first = {
  model: 'local-model', metadata: { context: 2048 }, prompt: 'List the readings.',
  reply: 'Disk readings. ' + 'Readings remained stable. '.repeat(150) + 'No outages.',
};
const summary = 'Disk usage remained stable. No outages were recorded.';
const draft = 'Which reading should I check next?';
const reply = 'Check the free space first.';

interface Message { role: string; content: string }
interface Calls { cancelled: number; fragments: string[]; sent: Message[][] }

/** Capture the actual summary and follow-up payloads without sending anything outside the page. */
function capture({ summary, reply, invalid }: { summary: string; reply: string; invalid: string | null }): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
  const invoke = shell.invoke;
  const calls: Calls = { cancelled: 0, fragments: [], sent: [] };
  let failedId: string | undefined;
  Reflect.set(window, 'summaryCalls', calls);
  shell.invoke = (name, args) => {
    if (name === 'model_chat_cancel') {
      calls.cancelled++;
      if (failedId && args?.['requestId'] === failedId && calls.cancelled === 1) return Promise.resolve(null);
      return Promise.reject(new Error('No active request to cancel'));
    }
    if (name !== 'model_chat_send') return invoke(name, args);
    const { messages, requestId } = args?.['input'] as { messages: Message[]; requestId: string };
    const channel = args?.['onEvent'] as { onmessage: (event: { text: string }) => void };
    const part = messages[0]?.content.split('Next transcript fragment: ')[1];
    if (messages.length === 1 && part !== undefined) {
      calls.fragments.push(part);
      const fail = invalid !== null && calls.fragments.length === 1;
      if (fail) failedId = requestId;
      channel.onmessage({ text: fail ? invalid : summary });
    } else {
      calls.sent.push(messages);
      channel.onmessage({ text: reply });
    }
    return Promise.resolve(null);
  };
}

async function recorded(page: Page): Promise<Calls> {
  return page.evaluate(() => Reflect.get(window, 'summaryCalls') as Calls);
}

async function expectInitialRing(cancel: Locator) {
  await expect(cancel).toBeFocused();
  // Enter in an editor need not set :focus-visible. Check the painted focus token directly.
  await expect.poll(() => cancel.evaluate(node => {
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.color = 'var(--focus-ring)';
    node.append(probe);
    const expected = getComputedStyle(probe).color;
    probe.remove();
    const style = getComputedStyle(node);
    return {
      focused: document.activeElement === node,
      style: style.outlineStyle,
      width: parseFloat(style.outlineWidth) > 0 || style.outlineWidth,
      color: style.outlineColor === expected || { expected, actual: style.outlineColor },
    };
  })).toEqual({ focused: true, style: 'solid', width: true, color: true });
}

async function review(page: Page, touch: boolean, composer: Locator): Promise<Locator> {
  const send = composer.getByRole('button', { name: 'Send', exact: true });
  if (touch) await send.tap();
  else {
    await expect(composer.getByRole('textbox', { name: 'Message' })).toBeFocused();
    await page.keyboard.press('Enter');
  }
  const dialog = page.getByRole('dialog', { name: 'Review conversation summary' });
  await expect(dialog).toContainText(summary);
  await expect(dialog).toContainText('replace the first exchange in');
  const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
  await expect(cancel).toBeInViewport({ ratio: 1 });
  const confirm = dialog.getByRole('button', { name: 'Use summary and send' });
  await expect(confirm).toBeInViewport({ ratio: 1 });
  if (touch) {
    for (const action of [cancel, confirm]) {
      const height = await action.evaluate(button => button instanceof HTMLElement ? button.offsetHeight : 0);
      expect(height).toBeGreaterThanOrEqual(44);
    }
  }
  if (!touch) await expectInitialRing(cancel);
  return dialog;
}

async function openDraft(page: Page, theme: string, recap: string, invalid: string | null = null) {
  const context = page.context();
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: first });
  await (await installSyntheticHub(context)).signIn();
  await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
  await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
  await page.mouse.move(1, 1);
  const composer = page.getByRole('form', { name: 'Chat composer' });
  const message = composer.getByRole('textbox', { name: 'Message' });
  const send = composer.getByRole('button', { name: 'Send', exact: true });
  const replies = page.getByRole('article', { name: 'Reply from local-model' });
  await expect(composer.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
  await message.fill(first.prompt);
  await message.press('Enter');
  await expect(replies).toContainText('No outages.');
  await expect(send).toBeVisible();
  await page.evaluate(capture, { summary: recap, reply, invalid });
  return { composer, message, send, replies };
}

for (const touch of [false, true]) {
  const viewport = touch ? { width: 390, height: 844 } : { width: 1280, height: 800 };
  test.describe(`DS-10: Chat summary at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`restore the draft on cancel and send only with consent in ${theme}`, async ({ page }, info) => {
        const { composer, message, send, replies } = await openDraft(page, theme, summary);
        await message.fill('Reading. '.repeat(380));
        await expect(composer.getByRole('alert')).toContainText('This message exceeds the estimated context budget.');
        await expect(send).toBeDisabled();
        await message.fill(draft);
        await expect(composer).toContainText('Review it before sending.');
        const dialog = await review(page, touch, composer);
        if (!touch) expect(await dialog.locator('pre').evaluate(node => node.tabIndex)).toBe(-1);
        await page.screenshot({ path: info.outputPath('review.png'), animations: 'disabled' });
        const pending = await recorded(page);
        expect(pending.fragments.join('')).toBe('\nUser: ' + first.prompt + '\nAssistant: ' + first.reply);
        expect(pending.sent).toEqual([]);
        if (touch) await dialog.getByRole('button', { name: 'Cancel', exact: true }).tap();
        else await page.keyboard.press('Escape');
        await expect(dialog).toBeHidden();
        await expect(message).toHaveText(draft);
        if (!touch) await expect(message).toBeFocused();
        await expect(send).toBeEnabled();
        await expect(replies).toHaveCount(1);
        await page.screenshot({ path: info.outputPath('restored.png'), animations: 'disabled' });
        expect(await recorded(page)).toEqual(pending);
        await expect(composer.getByRole('alert')).toHaveCount(0);
        await review(page, touch, composer);
        const confirm = dialog.getByRole('button', { name: 'Use summary and send' });
        if (touch) await confirm.tap();
        else await confirm.press('Enter');
        await expect(dialog).toBeHidden();
        await expect(replies.nth(1)).toContainText(reply);
        await expect(replies.first()).toContainText('No outages.');
        await expect(composer).toContainText('You already approved this summary.');
        expect((await recorded(page)).sent).toEqual([[
          { role: 'user', content: expect.stringContaining('Recap our earlier conversation for reference.') },
          { role: 'assistant', content: summary }, { role: 'user', content: draft },
        ]]);
      });
    }
  });
}

for (const [failure, invalid, theme] of [['blank', '   ', 'dark'], ['oversized', 'x'.repeat(900), 'light']] as const) {
  test('Require fresh consent after Chat returns ' + failure + ' summary text', async ({ page }, info) => {
    await page.setViewportSize({ width: 960, height: 640 });
    const { composer, message, send, replies } = await openDraft(page, theme, summary, invalid);
    await message.fill(draft);
    await message.press('Enter');
    const alert = composer.getByRole('alert');
    await expect(alert).toContainText('Could not summarize the earlier messages.');
    await expect(alert).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole('dialog', { name: 'Review conversation summary' })).toBeHidden();
    await expect(message).toHaveText(draft);
    await expect(send).toBeEnabled();
    await expect(replies).toContainText('No outages.');
    await expectClearNotice(composer, replies);
    const failed = await recorded(page);
    expect(failed).toEqual({ cancelled: 1, fragments: [expect.stringContaining(first.prompt)], sent: [] });
    await page.screenshot({ path: info.outputPath('summary-error.png'), scale: 'css', animations: 'disabled' });
    await returnToMessage(page, composer, message);
    const dialog = await review(page, false, composer);
    await expectCancelRing(dialog);
    const retry = await recorded(page);
    expect(retry.fragments.slice(1).join('')).toBe('\nUser: ' + first.prompt + '\nAssistant: ' + first.reply);
    expect(retry.sent).toEqual([]);
    await page.screenshot({ path: info.outputPath('summary-retry.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(message).toBeFocused();
    await expect(message).toHaveText(draft);
    await expect(alert).toHaveCount(0);
    expect(await recorded(page)).toEqual(retry);
  });
}

function warningVisible(region: Locator, warning: string) {
  return region.evaluate((node, text) => {
    const content = node.firstChild;
    if (!(content instanceof Text) || !content.data.endsWith(text)) return false;
    const range = document.createRange();
    range.setStart(content, content.length - text.length);
    range.setEnd(content, content.length);
    const bounds = node.getBoundingClientRect();
    const rects = [...range.getClientRects()];
    return rects.length > 0 && rects.every(rect =>
      rect.top >= bounds.top && rect.bottom <= bounds.bottom &&
      node.contains(document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2)));
  }, warning);
}

for (const theme of ['light', 'dark']) {
  test('Keyboard review reaches the final summary warning before cancelling in ' + theme, async ({ page }, info) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    const warning = 'Warning: backup missing.';
    const lines = Array.from({ length: 28 }, (_, i) => 'Disk ' + String(i + 1) + ': OK');
    const recap = [summary, ...lines, warning].join('\n');
    const { composer, message, send, replies } = await openDraft(page, theme, recap);
    await message.fill(draft);
    const dialog = await review(page, false, composer);
    const region = dialog.locator('pre');
    await expect(region).toHaveText(recap);
    expect(await region.evaluate(node => node.scrollHeight > node.clientHeight)).toBe(true);
    expect(await warningVisible(region, warning)).toBe(false);
    await page.keyboard.press('Shift+Tab');
    await page.screenshot({ path: info.outputPath('focus.png'), animations: 'disabled', scale: 'css' });
    await expect(region).toBeFocused();
    await expect(region).toHaveAccessibleName('Proposed summary');
    await expect(region).toHaveRole('region');
    await expect(region).toHaveCSS('outline-style', 'solid');
    await page.keyboard.press('End');
    await expect.poll(() => warningVisible(region, warning)).toBe(true);
    await expect(region).toBeFocused();
    await page.screenshot({ path: info.outputPath('warning.png'), animations: 'disabled', scale: 'css' });
    const pending = await recorded(page);
    expect(pending.sent).toEqual([]);
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(message).toBeFocused();
    await expect(message).toHaveText(draft);
    await expect(send).toBeEnabled();
    await expect(replies).toHaveCount(1);
    expect(await recorded(page)).toEqual(pending);
    await page.screenshot({ path: info.outputPath('restored.png'), animations: 'disabled', scale: 'css' });
  });
}

test.describe('Chat summary with a keyboard and touch on the same device', () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

  test('Retry an editor failure by touch, then re-enter review from keyboard Send', async ({ page }, info) => {
    const { composer, message, send } = await openDraft(page, 'dark', summary, '   ');
    await message.fill(draft);
    await page.keyboard.press('Enter');
    await expect(composer.getByRole('alert')).toContainText('Could not summarize the earlier messages.');
    await expect(message).toHaveText(draft);
    const failed = await recorded(page);
    expect(failed.sent).toEqual([]);
    const transcript = '\nUser: ' + first.prompt + '\nAssistant: ' + first.reply;
    const dialog = await review(page, true, composer);
    const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
    await expect(cancel).toBeFocused();
    // A browser may paint its own focus-visible ring on tap. The editor fallback must be gone.
    expect(await cancel.evaluate(node => node.hasAttribute('data-summary-enter'))).toBe(false);
    expect(await cancel.evaluate(node => node.matches(':focus-visible') || getComputedStyle(node).outlineStyle === 'none')).toBe(true);
    await expect(dialog).toHaveCSS('opacity', '1');
    await page.screenshot({ path: info.outputPath('touch-retry.png'), scale: 'css' });
    const tapped = await recorded(page);
    expect(tapped.fragments.slice(failed.fragments.length).join('')).toBe(transcript);
    expect(tapped.sent).toEqual([]);
    await cancel.tap();
    await expect(dialog).toBeHidden();
    await expect(message).toHaveText(draft);
    expect(await recorded(page)).toEqual(tapped);

    const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await composer.getByRole('button', { name: 'Model, local-model' }).press(tab);
    await expect(send).toBeFocused();
    await page.keyboard.press('Space');
    await expect(dialog).toContainText(summary);
    await expectInitialRing(cancel);
    await expect(cancel).toBeInViewport({ ratio: 1 });
    await expect(dialog.getByRole('button', { name: 'Use summary and send' })).toBeInViewport({ ratio: 1 });
    await expect(dialog).toHaveCSS('opacity', '1');
    await page.screenshot({ path: info.outputPath('keyboard-send.png'), scale: 'css' });
    const reopened = await recorded(page);
    expect(reopened.fragments.slice(tapped.fragments.length).join('')).toBe(transcript);
    expect(reopened.sent).toEqual([]);
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(message).toHaveText(draft);
    expect(await recorded(page)).toEqual(reopened);
  });
});

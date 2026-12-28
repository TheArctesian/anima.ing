import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const lines = ['Check the build.', 'List the warnings.', 'Summarise the result.'];
const plainChat = { model: 'local-model', prompt: lines.join('\n'), reply: 'Build checked.' };

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test('DS-10: edit three Chat lines and submit once at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: width === 390 ? 440 : 800 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const editor = form.getByRole('textbox', { name: 'Message' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
    await page.evaluate(() => {
      const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
      const invoke = shell.invoke.bind(shell);
      const sent: string[][] = [];
      Reflect.set(window, 'chatPrompts', sent);
      shell.invoke = (name, args) => {
        if (name === 'model_chat_send') {
          const { messages } = args?.['input'] as { messages: { role: string; content: string }[] };
          sent.push(messages.filter(message => message.role === 'user').map(message => message.content));
        }
        return invoke(name, args);
      };
    });
    const submissions = () => page.evaluate(() => Reflect.get(window, 'chatPrompts') as string[][]);
    await editor.click();
    for (const [index, line] of lines.entries()) {
      if (index) await page.keyboard.press(index === 1 ? 'Shift+Enter' : 'Alt+Enter');
      await page.keyboard.type(line);
      await expect(editor).toBeFocused();
      await expect(send).toBeEnabled();
      expect(await submissions()).toEqual([]);
    }
    await expect.poll(() => editor.evaluate(el => {
      const selection = window.getSelection();
      if (!selection?.rangeCount || !selection.isCollapsed || !el.contains(selection.focusNode)) return false;
      const caret = selection.getRangeAt(0).getBoundingClientRect();
      const bounds = el.getBoundingClientRect();
      return caret.height > 0 && caret.top >= bounds.top - 1 && caret.bottom <= bounds.bottom + 1
        && caret.left >= bounds.left - 1 && caret.right <= bounds.right + 1;
    })).toBe(true);
    await expect(editor).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('multiline.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Enter');
    const replies = page.getByRole('article', { name: 'Reply from local-model' });
    await expect(replies).toHaveCount(1);
    await expect(replies).toContainText(plainChat.reply);
    const sent = await submissions();
    expect(sent).toHaveLength(1);
    expect(sent[0]).toHaveLength(1);
    expect(sent[0]?.[0]?.split('User request:\n').at(-1)).toEqual(plainChat.prompt);

    await checkUndoBoundary(editor, send);
    expect(await submissions()).toEqual(sent);
    await page.screenshot({ path: info.outputPath('redo-follow-up.png'), animations: 'disabled', scale: 'css' });
    expect(watch.pageErrors).toEqual([]);
  });
}

async function checkUndoBoundary(editor: Locator, send: Locator): Promise<void> {
  const page = editor.page();
  // Undo belongs to the next draft. It must never reach back into a submitted message.
  await expect(send).toBeDisabled();
  await expect(editor).toHaveText('');
  await editor.click();
  const followUp = 'Which warning should I fix first?';
  await page.keyboard.insertText(followUp);
  await expect(editor).toHaveText(followUp);
  await expect(send).toBeEnabled();
  const mod = await page.evaluate(() => /Macintosh|Mac OS X/.test(navigator.userAgent) ? 'Meta' : 'Control');
  for (let step = 0; step < 2; step++) {
    await page.keyboard.press(mod + '+z');
    await expect(editor).toBeFocused();
    await expect(editor).toHaveText('');
    await expect(send).toBeDisabled();
  }
  await page.keyboard.press('Shift+' + mod + '+z');
  await expect(editor).toHaveText(followUp);
  await expect(editor).toBeFocused();
  await expect(send).toBeEnabled();
}

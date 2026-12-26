import type { Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';

const thread = '0190f000-0000-7000-8000-000000000078';
const title = 'Check the release notes';
const draft = 'Summarize the latest changes.';
const run = { id: thread, title, program: 'codex', folder: '/work/release', state: 'idle', mode: 'ask',
  started: '2026-10-01T12:00:00.000Z', open: [] };

async function openThread(page: Page, touch: boolean) {
  await installDesktopShell(page.context(), {
    rows: [], threads: {}, running: [run], listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [{ thread, seq: 1, change: 'prompt', text: 'Review the build.', source: 'person' }],
  });
  await page.goto(HUB_ORIGIN + '/code');
  if (touch) await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
  const row = page.getByRole('button', { name: /^Codex Pinned\. Check the release notes/ });
  if (touch) await row.tap();
  else await row.press('Enter');
  const form = page.getByRole('form', { name: 'Composer' });
  const editor = form.getByRole('textbox', { name: /^Message/ });
  await editor.fill(draft);
  return { form, editor, retry: form.getByRole('button', { name: 'Retry' }), send: form.getByRole('button', { name: 'Submit message' }) };
}

async function watchSend(page: Page, unknown: boolean) {
  await page.evaluate(uncertain => {
    interface Action { call: string; thread: string; text: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const sent: string[][] = [];
    Reflect.set(window, '__attempts', sent);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || !action || !['send', 'queue'].includes(action.call)) return invoke(command, args);
      sent.push([action.call, action.thread, action.text]);
      if (uncertain) return Promise.reject(Object.assign(new Error('private detail'), { code: 'outcome_unknown' }));
      if (sent.length === 1) return Promise.resolve({ outcome: 'refused', why: { refusal: 'program_does_not_answer' } });
      return new Promise(resolve => window.addEventListener('accept-send', () => resolve({ outcome: 'ok' }), { once: true }));
    };
  }, unknown);
  return () => page.evaluate(() => Reflect.get(window, '__attempts') as string[][]);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'light']] as const) {
  test.describe(`Direct messages at ${width}px in ${theme}`, () => {
    const touch = width < 1280;
    test.use({ signedIn: true, viewport: { width, height: 800 }, hasTouch: touch, reducedMotion: 'reduce' });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('keep a refused draft and retry it once without losing keyboard focus', async ({ page }) => {
      const { editor, form, retry, send } = await openThread(page, touch);
      const calls = await watchSend(page, false);
      if (touch) await send.tap();
      else await editor.press('Enter');
      await expect(form.getByRole('alert')).toHaveText('The program did not answer.');
      await expect(editor).toHaveText(draft);
      await expect(retry).toBeInViewport({ ratio: 0.99 });
      await page.screenshot({ path: test.info().outputPath('refused.png'), scale: 'css' });
      if (touch) {
        expect((await retry.boundingBox())?.height).toBeGreaterThanOrEqual(44);
        await retry.tap();
      } else await retry.press('Enter');
      await expect.poll(calls).toEqual([['send', thread, draft], ['send', thread, draft]]);
      await expect(retry).toHaveCount(0);
      await expect(form.getByRole('button', { name: 'Submitting message' })).toBeDisabled();
      await page.evaluate(() => window.dispatchEvent(new Event('accept-send')));
      await expect(editor).toHaveText('');
      await expect(form.getByRole('alert')).toHaveCount(0);
      if (!touch) await expect(editor).toBeFocused();
      expect(await calls()).toHaveLength(2);
    });

    test('warn about uncertain delivery without offering an automatic retry', async ({ page }) => {
      const { editor, form, retry, send } = await openThread(page, touch);
      const calls = await watchSend(page, true);
      if (touch) await send.tap();
      else await editor.press('Enter');
      const alert = form.getByRole('alert');
      await expect(alert).toHaveText('The prompt may already have reached the runner. Check the thread before sending it again.');
      await expect(alert).toBeInViewport({ ratio: 0.99 });
      await expect(editor).toHaveText(draft);
      await expect(retry).toHaveCount(0);
      await page.screenshot({ path: test.info().outputPath('uncertain.png'), scale: 'css' });
      expect(await calls()).toEqual([['send', thread, draft]]);
    });
  });
}

test.describe('Held Enter after uncertain delivery', () => {
  test.use({ signedIn: true, viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });

  test('send again only after a fresh keypress', async ({ page }) => {
    const { editor, form } = await openThread(page, false);
    const calls = await watchSend(page, true);
    await editor.focus();
    await page.keyboard.down('Enter');
    try {
      await expect(form.getByRole('alert')).toContainText('may already have reached the runner');
      await expect(editor).toBeFocused();
      await expect(editor).toHaveText(draft);
      await page.keyboard.down('Enter');
      await page.keyboard.down('Enter');
      await expect(editor).toHaveText(draft);
      expect(await calls()).toEqual([['send', thread, draft]]);
    } finally {
      await page.keyboard.up('Enter');
    }
    await page.keyboard.press('Enter');
    await expect.poll(calls).toEqual([['send', thread, draft], ['send', thread, draft]]);
  });
});

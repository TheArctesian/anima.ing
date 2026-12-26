import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

async function checkChatLayout(page: Page, width: number, scale: number): Promise<void> {
  const panel = page.getByRole('region', { name: 'Conversation', exact: true });
  const heading = panel.locator('h1');
  const form = panel.getByRole('form', { name: 'Chat composer' });
  await expect(heading).toBeVisible();
  await expect(form.getByRole('textbox')).toBeVisible();
  const picker = form.getByRole('button', { name: /^Model, / });
  await expect(picker).toBeVisible();
  if (width === 320 && scale === 200) {
    await expect(picker.locator('.compact')).toBeVisible();
    await expect(picker.locator('.name')).toBeHidden();
  } else if (width === 1280) {
    await expect(picker.locator('.name')).toBeVisible();
  }
  if (width === 320) {
    const field = form.getByRole('textbox');
    const height = () => field.evaluate(node => node.getBoundingClientRect().height);
    const initial = await height();
    expect(initial).toBeGreaterThanOrEqual(44);
    await field.click();
    await page.keyboard.insertText('This message has enough words to wrap onto several lines in a small window.');
    await expect.poll(height).toBeGreaterThan(initial);
    await page.keyboard.press('ControlOrMeta+a');
    await page.keyboard.press('Backspace');
    await expect.poll(height).toBe(initial);
  }
  const headingBottom = await heading.evaluate(node => node.getBoundingClientRect().bottom);
  const firstLine = form.locator('h2:visible, [role="textbox"]').first();
  expect(await firstLine.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThanOrEqual(headingBottom);
  const actions = form.getByRole('button');
  await expect(actions).toHaveCount(4);
  for (const action of await actions.all()) {
    const box = await action.boundingBox();
    if (!box) throw new Error('Chat action is missing');
    expect(box.x + box.width).toBeLessThanOrEqual(width);
  }
}

for (const width of [320, 390, 1280]) {
  for (const scale of [100, 200]) {
    test(`DS-10: frameless Code and Chat controls at ${width}px with ${scale}% text`, async ({ context, page, watch }, info) => {
      await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt: 'Hi', reply: 'Hello' } });
      await page.setViewportSize({ width, height: 800 });
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 390 ? 'light' : 'dark');
      await page.goto('/code');
      const modes = page.getByRole('group', { name: 'Code and Chat modes' });
      const frame = page.getByRole('group', { name: 'Window', exact: true });
      await expect(frame.getByRole('button')).toHaveCount(3);
      await page.evaluate(value => { document.documentElement.style.fontSize = value + '%'; }, scale);
      await page.evaluate(() => document.fonts.ready);
      // Keep all three window actions in the synthetic desktop and verify their exact destinations.
      await page.evaluate(() => {
        const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, ...args: unknown[]) => Promise<unknown> };
        const invoke = shell.invoke.bind(shell);
        const calls: string[] = [];
        Reflect.set(window, '__frameActions', calls);
        shell.invoke = (command, ...args) => {
          if (!['plugin:window|minimize', 'plugin:window|toggle_maximize', 'plugin:window|close'].includes(command)) return invoke(command, ...args);
          calls.push(command);
          return Promise.resolve();
        };
      });
      for (const mode of ['Code', 'Chat']) {
        const current = modes.getByRole('button', { name: mode + ' mode' });
        await expect(current).toHaveAttribute('aria-pressed', 'true');
        const toggle = page.getByRole('button', { name: mode === 'Code' ? /^Toggle the thread list/ : 'Toggle the chat list' });
        await expect(toggle).toBeVisible();
        await page.screenshot({ path: info.outputPath(mode + '.png'), animations: 'disabled', scale: 'css' });
        if (mode === 'Chat') await checkChatLayout(page, width, scale);
        const buttons = toggle.or(modes.getByRole('button')).or(frame.getByRole('button'));
        await expect(buttons).toHaveCount(6);
        const boxes = await buttons.evaluateAll(nodes => nodes.map(node => {
          const { left, right, top, width, height } = node.getBoundingClientRect();
          const clear = [0.1, 0.5, 0.9].every(part => node.contains(document.elementFromPoint(left + width * part, top + height / 2)));
          return { label: node.getAttribute('aria-label'), left, right, width, height, clear };
        }).sort((a, b) => a.left - b.left));
        for (const [index, box] of boxes.entries()) {
          expect(box.left, JSON.stringify(boxes)).toBeGreaterThanOrEqual(boxes[index - 1]?.right ?? 0);
          expect(box.right).toBeLessThanOrEqual(width);
          if (width < 480) expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
          expect(box.clear, JSON.stringify(boxes)).toBe(true);
        }
        const prior = await toggle.getAttribute('aria-pressed');
        await toggle.click();
        await expect(toggle).toHaveAttribute('aria-pressed', prior === 'true' ? 'false' : 'true');
        await toggle.click();
        await expect(toggle).toHaveAttribute('aria-pressed', prior ?? '');
        const next = modes.getByRole('button', { name: mode === 'Code' ? 'Chat mode' : 'Code mode' });
        await next.click();
        await expect(next).toHaveAttribute('aria-pressed', 'true');
        await page.keyboard.press('Escape');
      }
      for (const name of ['Minimise window', 'Maximise window', 'Close window']) {
        await frame.getByRole('button', { name }).click();
      }
      expect(await page.evaluate(() => Reflect.get(window, '__frameActions'))).toEqual([
        'plugin:window|minimize', 'plugin:window|toggle_maximize', 'plugin:window|close',
      ]);
      expect(watch.pageErrors).toEqual([]);
    });
  }
}

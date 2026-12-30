import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { PARENT } from '../../../gallery/code-shell/reply-workspace';
import { scenario, select, connectFixture } from '../../../gallery/code-shell/replies/reply-fixture';

const refusal = 'The source was not available.';
const request = { call: 'side_chat', parent: PARENT, source_turn: 'parent-turn' };

async function prepare(page: Page, theme: string) {
  const context = page.context();
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await installDesktopShell(context, scenario(true));
  await context.addInitScript(() => Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }));
  await (await installSyntheticHub(context)).signIn();
  await page.route(new RegExp('^blob:' + HUB_ORIGIN + '/'), route => route.continue());
  await page.goto(HUB_ORIGIN + '/code');
  await select(page, /Source comparison/);
  await connectFixture(page, PARENT, true);
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  await page.evaluate(said => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call: string } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const attempts: unknown[] = [];
    Reflect.set(window, '__sideChatAttempts', attempts);
    shell.invoke = (command, args) => {
      if (command === 'agent_runner_call' && args?.action?.call === 'side_chat') {
        attempts.push(args.action);
        // Only the first call is held. Retry uses the reply fixture's real parent/turn validation and child list.
        if (attempts.length === 1) return new Promise(resolve => {
          window.addEventListener('refuse-side-chat', () => {
            resolve({ outcome: 'refused', why: { refusal: 'cannot_change', said } });
          }, { once: true });
        });
      }
      return invoke(command, args);
    };
  }, refusal);
}

test.use({ reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });

for (const theme of ['dark', 'light']) {
  test('DS-10: Side Chat ignores duplicate launches and retries the refused turn in ' + theme, async ({ page }, info) => {
    await prepare(page, theme);
    const main = page.locator('.canvas').first();
    const draft = main.getByRole('textbox', { name: /^Message/ });
    const start = main.getByRole('button', { name: 'Side Chat from this turn', exact: true });
    const pending = main.getByRole('button', { name: 'Starting Side Chat', exact: true });
    const alert = main.getByRole('alert').filter({ hasText: refusal });
    const child = page.getByRole('region', { name: 'Side Chat pane' });
    const attempts = () => page.evaluate(() => Reflect.get(window, '__sideChatAttempts') as unknown[]);
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled' });
    const note = 'Keep my unsent parent draft';
    await draft.fill(note);
    await expect(main.getByText('Parent is still streaming.')).toBeVisible();
    await start.scrollIntoViewIfNeeded();
    const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await start.focus();
    await page.keyboard.press('Shift+' + tab);
    await expect(start).not.toBeFocused();
    await page.keyboard.press(tab);
    await expect(start).toBeFocused();
    expect(await start.evaluate(el => el.matches(':focus-visible'))).toBe(true);
    expect(await start.evaluate(el => parseFloat(getComputedStyle(el).outlineWidth))).toBeGreaterThan(0);
    await page.keyboard.press('Enter');
    await expect(pending).toBeDisabled();
    await expect(pending).toBeFocused();
    await expect(pending).toBeInViewport({ ratio: 1 });
    await page.keyboard.press('Enter');
    await page.keyboard.press('Space');
    await expect.poll(attempts).toEqual([request]);
    await expect(child).toHaveCount(0);
    await capture('pending');

    await page.evaluate(() => { window.dispatchEvent(new Event('refuse-side-chat')); });
    await expect(alert).toHaveText(refusal);
    await expect(start).toBeEnabled();
    await expect(start).toBeFocused();
    await expect(draft).toHaveText(note);
    await expect(child).toHaveCount(0);
    expect(await attempts()).toEqual([request]);
    await alert.scrollIntoViewIfNeeded();
    await expect(alert).toBeInViewport({ ratio: 1 });
    await capture('refused');

    await page.keyboard.press('Enter');
    await expect(child.getByRole('textbox', { name: /^Message/ })).toBeVisible();
    await expect(child).toHaveCount(1);
    await expect(alert).toHaveCount(0);
    await expect(pending).toHaveCount(0);
    await expect(draft).toHaveText(note);
    await expect(main.getByText('Parent is still streaming.')).toBeVisible();
    expect(await attempts()).toEqual([request, request]);
    await capture('retried');
  });
}

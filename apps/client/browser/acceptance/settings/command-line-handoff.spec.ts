import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce' });

// This runs over the gallery shell. Only method names are recorded, never the session argument.
function simulate(theme: string) {
  localStorage.setItem('anima.theme', theme);
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (name: string, args?: unknown) => Promise<unknown>;
  };
  const invoke = shell.invoke;
  const calls: string[] = [];
  Reflect.set(window, 'toolCalls', calls);
  let attempts = 0;
  shell.invoke = (name, args) => {
    if (!name.startsWith('command_line_')) return invoke(name, args);
    calls.push(name);
    if (name === 'command_line_read') return Promise.resolve({ state: 'installed', path: '/fixture/bin/anima' });
    if (name !== 'command_line_adopt') return Promise.reject(new Error('Unexpected tool change'));
    if (++attempts <= 4) return Promise.reject(new Error('Synthetic handoff detail'));
    return new Promise<void>(resolve => window.addEventListener('finish-handoff', () => resolve(), { once: true }));
  };
}

async function calls(page: Page) {
  return page.evaluate(() => Reflect.get(window, 'toolCalls') as string[]);
}

async function capture(target: Locator, name: string) {
  const page = target.page();
  await page.evaluate(() => document.fonts.ready);
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 0.99 });
  expect(await target.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function exhaustRetries(page: Page) {
  const tools = page.getByRole('region', { name: 'App and tools', exact: true });
  const row = tools.locator('.row').filter({ has: page.getByText('Command line tool', { exact: true }) });
  const status = row.locator('p[aria-live="polite"]');
  await expect(status).toContainText('Installed at /fixture/bin/anima.');
  await expect(status).toContainText('Retrying command-line sign-in');
  for (const delay of [1_000, 5_000, 15_000]) await page.clock.fastForward(delay);
  await expect(status).toContainText('Could not sign in the command line.');
  await expect(status).not.toContainText('Synthetic handoff detail');
  expect((await calls(page)).filter(name => name === 'command_line_adopt')).toHaveLength(4);
  const remove = row.getByRole('button', { name: 'Remove' });
  const retry = row.getByRole('button', { name: 'Retry sign-in' });
  await expect(row.getByRole('button', { name: 'Install' })).toBeDisabled();
  await expect(remove).toBeEnabled();
  await remove.press(test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Shift+Alt+Tab' : 'Shift+Tab');
  await expect(retry).toBeFocused();
  await expect(retry).toHaveCSS('outline-style', 'solid');
  await capture(row, 'refused');
  return { row, retry, status };
}

for (const theme of ['dark', 'light']) {
  test.describe('Command line sign-in in ' + theme, () => {
    test.beforeEach(async ({ page, context }) => {
      await installDesktopShell(context, EVERY_STATE);
      await context.addInitScript(simulate, theme);
      await page.clock.install();
      await page.goto('/settings#settings-updates');
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    });
    test.afterEach(async ({ hub, watch }) => {
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test.describe('desktop', () => {
      test.use({ viewport: { width: 1280, height: 900 } });
      test('R-383: retry the failed desktop handoff once from the keyboard and stop after success', async ({ page }) => {
        const { row, status, retry } = await exhaustRetries(page);
        await page.keyboard.press('Enter');
        await expect(status).toContainText('Signing in the command line…');
        await expect(retry).toHaveCount(0);
        await expect.poll(async () => (await calls(page)).filter(name => name === 'command_line_adopt').length).toBe(5);
        await capture(row, 'signing-in');
        await page.evaluate(() => window.dispatchEvent(new Event('finish-handoff')));
        await expect(status).toContainText('Command line signed in with this app.');
        await page.clock.fastForward(30_000);
        await expect(status).toContainText('Command line signed in with this app.');
        await expect(retry).toHaveCount(0);
        expect((await calls(page)).filter(name => name !== 'command_line_read')).toEqual(Array(5).fill('command_line_adopt'));
        await capture(row, 'signed-in');
      });
    });

    for (const [agent, userAgent] of [['iPhone', IPHONE], ['Android', ANDROID]] as const) {
      test.describe(agent, () => {
        test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, userAgent });
        test('R-383: offer terminal approval on a phone without desktop tool sign-in', async ({ page }) => {
          const account = page.getByRole('region', { name: 'Account', exact: true });
          const link = account.getByRole('link', { name: 'Command-line sign-in' });
          await expect(link).toHaveAttribute('href', '/device');
          await expect(page.locator('#settings-updates')).toHaveCount(0);
          await expect(page.getByText('Command line tool', { exact: true })).toHaveCount(0);
          await expectPhoneFrame(page);
          await capture(link, 'account');
          await link.tap();
          await expect(page).toHaveURL(/\/device$/);
          const prompt = page.getByRole('region', { name: 'Approve a sign-in' });
          await expect(prompt.getByLabel('Code shown in the terminal')).toHaveValue('');
          await expect(prompt.getByRole('button', { name: 'Continue' })).toBeDisabled();
          await page.clock.fastForward(30_000);
          await expectPhoneFrame(page);
          await capture(prompt, 'manual-only');
          expect(await calls(page)).toEqual([]);
        });
      });
    }
  });
}

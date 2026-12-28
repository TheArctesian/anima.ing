import { expect, test, type Page } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

async function openSavedInbox(page: Page) {
  const local = { thread: IDS.mayWait, started_by_anima: true, pinned: true, archived: false, title: null, removed: false };
  await installDesktopShell(page.context(), { ...EVERY_STATE, listings: [...EVERY_STATE.listings, local] });
  const hub = await installSyntheticHub(page.context());
  await hub.signIn();
  await page.addInitScript((id) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    let reads = 0;
    shell.invoke = (command, args) => {
      if (command === 'agent_thread_read' && args?.id === id && !args.retained) {
        reads++;
        if (reads === 1) return Promise.reject(new Error('Session file unavailable'));
        if (reads === 2) return new Promise((resolve, reject) => {
          window.addEventListener('restore-file', () => resolve(invoke(command, args)), { once: true });
          window.addEventListener('finish-retry', () => reject(new Error('Expired read')), { once: true });
        });
      }
      return invoke(command, args);
    };
  }, IDS.mayWait);
  await page.goto(HUB_ORIGIN + '/code');
  const toggle = page.getByRole('button', { name: /Toggle the thread list/ });
  await expect(toggle).toBeVisible();
  if (await toggle.getAttribute('aria-pressed') === 'false') await toggle.press('Enter');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  const saved = inbox.getByRole('button', { name: 'Bump the Rust toolchain to 1.92' });
  const live = inbox.getByRole('button', { name: 'Group the accounts on Agent usage' });
  const alert = page.getByRole('alert').filter({ hasText: 'The threads could not be read.' });
  const retry = alert.getByRole('button', { name: 'Try again' });
  const pending = page.getByRole('status', { name: 'Loading the thread' });
  const history = page.getByText('Done. The change is on the branch; the tests of the page pass.');
  return { saved, live, alert, retry, pending, history };
}

test('DS-10: returning to saved history survives an older retry failing after a live thread visit', async ({ page }, info) => {
  const { saved, live, alert, retry, pending, history } = await openSavedInbox(page);
  const capture = (name: string) => page.screenshot({ path: info.outputPath(name), animations: 'disabled', scale: 'css' });

  await saved.press('Enter');
  await expect(saved).toHaveAttribute('aria-current', 'true');
  await expect(alert).toBeVisible();
  await expect(retry).toBeInViewport({ ratio: 1 });
  await retry.focus();
  await page.evaluate(() => document.fonts.ready);
  await capture('failed.png');
  await page.keyboard.press('Enter');
  await expect(pending).toBeVisible();
  await expect(retry).toBeHidden();
  await capture('pending.png');

  await live.press('Enter');
  await expect(live).toHaveAttribute('aria-current', 'true');
  const prompt = page.getByText('Group the machines that share one account on the page Agent usage, with one limit bar for each account.');
  await expect(prompt).toBeVisible();
  await expect(pending).toBeHidden();
  await capture('live.png');
  await expect(page.locator('[aria-busy="true"]').filter({ has: prompt })).toHaveCount(0);
  await saved.press('Enter');
  await expect(history).toBeInViewport();
  // Let the rejected read propagate through the desktop bridge and render before checking the reopened file.
  await page.evaluate(() => new Promise<void>((resolve) => {
    window.dispatchEvent(new Event('finish-retry'));
    requestAnimationFrame(() => resolve());
  }));
  await expect(saved).toHaveAttribute('aria-current', 'true');
  await expect(retry).toBeHidden();
  await expect(history).toBeInViewport();
  await capture('recovered.png');
});

for (const [width, height, theme] of [[1440, 900, 'light'], [960, 640, 'dark']] as const) {
  test(`DS-10: recover a saved session by Tab and Space at ${width} ${theme}`, async ({ page }, info) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ reducedMotion: 'reduce' });
    const { saved, alert, retry, pending, history } = await openSavedInbox(page);
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name), animations: 'disabled', scale: 'css' });
    const composer = page.getByRole('textbox', { name: /^Message/ });
    await saved.press('Enter');
    await expect(alert).toBeVisible();
    await expect(history).toBeHidden();
    for (let step = 0; step < 40 && !await retry.evaluate(el => el === document.activeElement); step++) {
      await page.keyboard.press('Tab');
    }
    await expect(retry).toBeFocused();
    await expect(retry).toBeInViewport({ ratio: 1 });
    await page.evaluate(() => document.fonts.ready);
    await capture('retry.png');

    await page.keyboard.press('Space');
    await expect(pending).toBeInViewport();
    await expect(alert).toBeHidden();
    await expect(composer).toHaveCount(0);
    await capture('reading.png');
    await page.evaluate(() => { window.dispatchEvent(new Event('restore-file')); });
    await expect(history).toBeInViewport({ ratio: 1 });
    await expect(saved).toHaveAttribute('aria-current', 'true');
    await expect(page.getByRole('status').filter({ hasText: 'This chat is read from its file' })).toBeInViewport({ ratio: 1 });
    await expect(composer).toHaveCount(0);
    await expect(pending).toBeHidden();
    await expect(page.locator('[aria-busy="true"]').filter({ has: history })).toHaveCount(0);
    await capture('history.png');
  });
}

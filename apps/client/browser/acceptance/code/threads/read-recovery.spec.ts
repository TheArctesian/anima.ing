import { expect, test, type Page } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

async function failAndHoldRetry(page: Page): Promise<void> {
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
        if (reads === 2) return new Promise((_, reject) => {
          window.addEventListener('finish-retry', () => reject(new Error('Expired read')), { once: true });
        });
      }
      return invoke(command, args);
    };
  }, IDS.mayWait);
}

test('DS-10: returning to saved history survives an older retry failing after a live thread visit', async ({ context, page }, info) => {
  const local = { thread: IDS.mayWait, started_by_anima: true, pinned: true, archived: false, title: null, removed: false };
  await installDesktopShell(context, { ...EVERY_STATE, listings: [...EVERY_STATE.listings, local] });
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  await failAndHoldRetry(page);
  await page.goto(HUB_ORIGIN + '/code');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  const saved = inbox.getByRole('button', { name: 'Bump the Rust toolchain to 1.92' });
  const live = inbox.getByRole('button', { name: 'Group the accounts on Agent usage' });
  const alert = page.getByRole('alert').filter({ hasText: 'The threads could not be read.' });
  const retry = alert.getByRole('button', { name: 'Try again' });
  const pending = page.getByRole('status', { name: 'Loading the thread' });
  const history = page.getByText('Done. The change is on the branch; the tests of the page pass.');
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

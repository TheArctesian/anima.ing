import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

test('DS-10: recover a failed local thread index from the command palette by keyboard', async ({ context, page }, info) => {
  // Keep one Anima-started thread exclusively in the file index so live updates cannot mask a failed read.
  const local = { thread: IDS.mayWait, started_by_anima: true, pinned: true, archived: false, title: null, removed: false };
  await installDesktopShell(context, { ...EVERY_STATE, listings: [...EVERY_STATE.listings, local] });
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  // Let live threads connect normally. Only the session files are unavailable until Retry.
  await page.addInitScript(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    shell.invoke = (command, args) => command === 'agent_threads_list'
      ? Promise.reject(new Error('Thread index unavailable'))
      : invoke(command, args);
    Reflect.set(window, 'restoreThreadIndex', () => { shell.invoke = invoke; });
  });
  await page.goto(HUB_ORIGIN + '/code');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  const retry = inbox.getByRole('button', { name: 'Try again' });
  const dialog = page.getByRole('dialog', { name: 'Command palette' });
  const search = dialog.getByRole('combobox');
  const warning = "Couldn't load chats.";
  const note = dialog.getByText(warning, { exact: true });
  const title = 'Bump the Rust toolchain to 1.92';
  const thread = inbox.getByRole('button', { name: title });
  const result = dialog.getByRole('option', { name: title });

  await retry.focus();
  await page.keyboard.press('Control+k');
  await expect(search).toBeFocused();
  await search.fill('Bump the Rust toolchain');
  await expect(note).toBeInViewport({ ratio: 1 });
  await expect(dialog.getByRole('status')).toContainText(warning);
  await expect(dialog.getByText('No matching commands.', { exact: true })).toBeVisible();
  await expect(result).toHaveCount(0);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: info.outputPath('index-failure.png'), animations: 'disabled', scale: 'css' });
  await search.fill('>settings');
  await expect(note).toHaveCount(0);
  await expect(dialog.getByRole('status')).not.toContainText(warning);
  await search.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(retry).toBeFocused();

  await page.evaluate(() => { (Reflect.get(window, 'restoreThreadIndex') as () => void)(); });
  await page.keyboard.press('Enter');
  await expect(thread).toBeVisible();
  await page.keyboard.press('Control+k');
  await expect(search).toBeFocused();
  await search.fill('Bump the Rust toolchain');
  await expect(result).toHaveAttribute('aria-selected', 'true');
  await expect(search).toHaveAttribute('aria-activedescendant', String(await result.getAttribute('id')));
  await expect(note).toHaveCount(0);
  await expect(dialog.getByRole('status')).not.toContainText(warning);
  await page.screenshot({ path: info.outputPath('index-recovered.png'), animations: 'disabled', scale: 'css' });
  await search.press('Enter');
  await expect(dialog).toBeHidden();
  await expect(thread).toHaveAttribute('aria-current', 'true');
  await expect(page.getByText('Done. The change is on the branch; the tests of the page pass.')).toBeVisible();
});

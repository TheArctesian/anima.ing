import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

// Local model IPC is available on the Linux and macOS desktop shells.
test.use({ userAgent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36" });

test('Code keeps its draft while Settings is open and ignores hidden shortcuts', async ({ context, page }) => {
  await installDesktopShell(context, EVERY_STATE);
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  const nav = page.locator('#main-nav');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  await inbox.getByRole('button', { name: 'New thread' }).click();
  const draft = page.getByRole('textbox', { name: /message|prompt/i });
  await draft.fill('Retain this draft');
  await nav.getByRole('link', { name: 'Settings' }).click();
  await expect(page.locator('#settings-search')).toBeVisible();
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('dialog', { name: 'Command palette' })).toHaveCount(0);
  await page.goBack();
  await expect(draft).toHaveText('Retain this draft');
});

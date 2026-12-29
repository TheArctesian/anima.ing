import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

// The synthetic Linux shell uses Ctrl+K on every engine.
test.use({ userAgent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36" });

test.beforeEach(async ({ context, page }) => {
  await installDesktopShell(context, EVERY_STATE);
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  await inbox.getByRole('button', { name: 'New thread' }).click();
});

test('DS-10: project search keeps unmatched and composing text in the field', async ({ page }) => {
  const trigger = page.getByRole('group', { name: 'Project and computer' }).locator('button[aria-haspopup="listbox"]').first();
  await trigger.click();
  const search = page.getByRole('combobox', { name: 'Search projects' });
  await expect(search).toBeFocused();
  await search.fill('missing-project-不存在');
  await expect(page.getByRole('status').filter({ hasText: 'No matching projects.' })).toBeVisible();
  await search.press('ArrowUp');
  await search.press('Enter');
  await expect(search).toBeFocused();
  await expect(search).not.toHaveAttribute('aria-activedescendant');
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath('empty-projects.png'), animations: 'disabled', scale: 'css' });
  await search.fill('');
  await expect(page.getByRole('option', { name: 'Add project' })).toBeVisible();
  const active = await search.getAttribute('aria-activedescendant');
  expect(active).toBeTruthy();
  for (const key of ['ArrowDown', 'Enter', 'Escape']) {
    await search.dispatchEvent('keydown', { key, isComposing: true });
    await expect(search).toBeFocused();
    await expect(search).toHaveAttribute('aria-activedescendant', String(active));
  }
  await search.press('Escape');
  await expect(trigger).toBeFocused();
});

test('DS-10: cancelling composition in the command palette preserves search and restores focus on real Escape', async ({ page }) => {
  const draft = page.getByRole('textbox', { name: /message|prompt/i });
  await draft.focus();
  await page.keyboard.press('Control+k');
  const dialog = page.getByRole('dialog', { name: 'Command palette' });
  const search = dialog.getByRole('combobox');
  await expect(search).toBeFocused();
  await search.fill('入力');
  await search.dispatchEvent('keydown', { key: 'Escape', isComposing: true });
  await expect(search).toBeFocused();
  await expect(search).toHaveValue('入力');
  await search.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(draft).toBeFocused();
});

import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

test('the desktop Code switch is opt-in and keeps each window in its own mode', async ({ context, page }) => {
  await installDesktopShell(context, EVERY_STATE);
  const hub = await installSyntheticHub(context, {});
  await hub.signIn();
  const code = page.getByRole('button', { name: 'Code mode', exact: true });
  const chat = page.getByRole('button', { name: 'Chat mode', exact: true });
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  const shortcut = await page.evaluate(() => /Macintosh|Mac OS X/.test(navigator.userAgent) ? 'Meta+Shift+Period' : 'Control+Shift+Period');

  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(inbox).toBeVisible();
  await page.keyboard.press(shortcut);
  await expect(chat).toHaveCount(0);
  await expect(inbox).toBeVisible();

  await page.goto(`${HUB_ORIGIN}/settings#settings-code-appearance`);
  const setting = page.getByRole('radiogroup', { name: 'Chat mode' });
  await expect(setting.getByRole('radio', { name: 'Off' })).toBeChecked();
  await setting.getByRole('radio', { name: 'On' }).click();
  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(code).toHaveAttribute('aria-pressed', 'true');
  const group = page.getByRole('group', { name: 'Code and Chat modes' });
  await expect(group.getByRole('button').first()).toHaveAccessibleName('Chat mode');
  await inbox.getByRole('button', { name: 'New thread' }).click();
  const draft = page.getByRole('textbox', { name: /message|prompt/i });
  await draft.fill('Keep this Code draft');

  await page.keyboard.press(shortcut);
  await expect(chat).toHaveAttribute('aria-pressed', 'true');
  await expect(chat).toBeFocused();
  await expect(page.getByRole('heading', { name: 'Assistant chat is coming later' })).toBeVisible();
  await expect(inbox).toHaveCount(0);
  await page.keyboard.press(shortcut.startsWith('Meta') ? 'Meta+k' : 'Control+k');
  const palette = page.getByRole('dialog', { name: 'Command palette' });
  await palette.getByRole('option', { name: /Switch between Code and Chat/ }).click();
  await expect(draft).toHaveText('Keep this Code draft');
  await chat.click();

  const other = await context.newPage();
  await other.goto(`${HUB_ORIGIN}/code`);
  await expect(other.getByRole('button', { name: 'Code mode', exact: true })).toHaveAttribute('aria-pressed', 'true');
  await page.goto(`${HUB_ORIGIN}/settings#settings-code-appearance`);
  await expect(setting.getByRole('radio', { name: 'On' })).toBeChecked();
  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(chat).toHaveAttribute('aria-pressed', 'true');
  await page.setViewportSize({ width: 660, height: 700 });
  await code.click();
  await expect(code).toHaveAttribute('aria-pressed', 'true');
  await chat.focus();
  await page.keyboard.press('Enter');
  await expect(chat).toHaveAttribute('aria-pressed', 'true');
  await other.close();
});

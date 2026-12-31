import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

test.beforeEach(async ({ context }) => {
  await installDesktopShell(context, EVERY_STATE);
  await (await installSyntheticHub(context)).signIn();
});

for (const [width, height, scale, theme] of [[1280, 800, 100, 'dark'], [960, 820, 150, 'light']] as const) {
  test(`DS-10: Preview a permission in the model picker and return to the draft in ${theme}`, async ({ page }, info) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript((choice) => localStorage.setItem('anima.theme', choice), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto(`${HUB_ORIGIN}/code`);
    await page.getByRole('complementary', { name: 'Threads of this computer' }).getByRole('button', { name: 'New thread' }).click();
    const message = page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox');
    await page.evaluate((size) => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
    await page.evaluate(() => document.fonts.ready);
    await message.focus();
    await page.keyboard.type('Review.');
    await page.keyboard.press('ArrowLeft');
    await page.keyboard.press('Control+Shift+M');
    const dialog = page.getByRole('dialog', { name: 'Model', exact: true });
    await expect(dialog.getByRole('combobox', { name: 'Search models' })).toBeFocused();
    const trigger = dialog.getByRole('button', { name: /^Permissions:/ });
    await trigger.press('Enter');
    const group = dialog.getByRole('radiogroup', { name: 'Permissions' });
    const selected = group.getByRole('radio', { name: 'Full access', checked: true });
    const unavailable = group.getByRole('radio', { name: 'Auto', exact: true });
    await expect(selected).toBeFocused();
    await page.keyboard.press('ArrowLeft');
    await expect(unavailable).toBeFocused();
    await expect(unavailable).toBeDisabled();
    await expect(unavailable).toHaveAccessibleDescription('The runner has no such mode.');
    await page.keyboard.press('Enter');
    await expect(unavailable).toBeFocused();
    await expect(selected).toBeChecked();
    await expect(group).toBeInViewport({ ratio: 1 });
    // Keep permissions in one compact row, including at larger text sizes.
    const row = await group.evaluate((el) => el.getBoundingClientRect().height);
    const control = await selected.evaluate((el) => el.getBoundingClientRect().height);
    expect(row).toBeLessThan(2 * control);
    await page.screenshot({ path: info.outputPath('preview.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(group).toBeHidden();
    await expect(trigger).toHaveAccessibleName('Permissions: Full access');
    await expect(trigger).toBeFocused();
    const minimise = page.getByRole('button', { name: 'Minimise window' });
    await expect(minimise).toBeVisible();
    const bottom = await minimise.evaluate((button) => button.getBoundingClientRect().bottom);
    await expect.poll(() => dialog.evaluate((panel) => panel.getBoundingClientRect().top)).toBeGreaterThanOrEqual(bottom);
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(message).toBeFocused();
    await page.keyboard.type(' notes');
    await expect(message).toHaveText('Review notes.');
  });
}

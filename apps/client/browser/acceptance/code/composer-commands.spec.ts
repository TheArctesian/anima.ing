import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

test.beforeEach(async ({ context }) => {
  await installDesktopShell(context, EVERY_STATE);
  await (await installSyntheticHub(context)).signIn();
});

for (const theme of ['dark', 'light']) {
  test(`DS-10: Code command menu recovers from an empty result without losing the draft in ${theme}`, async ({ page }, info) => {
    await page.addInitScript((choice) => localStorage.setItem('anima.theme', choice), theme);
    await page.goto(`${HUB_ORIGIN}/code`);
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await inbox.getByRole('button', { name: 'New thread' }).click();
    const composer = page.getByRole('form', { name: 'Composer', exact: true });
    const message = composer.getByRole('textbox');
    await message.focus();
    await page.keyboard.type('Review /model');
    const commands = page.getByRole('listbox', { name: 'Commands' });
    const model = commands.getByRole('option', { name: /^\/model /, selected: true });
    await expect(model).toBeVisible();
    await page.screenshot({ path: info.outputPath('commands.png') });
    await page.keyboard.press('Escape');
    await expect(commands).toBeHidden();
    await expect(message).toBeFocused();
    await expect(message).toHaveText('Review /model');
    await expect(message).not.toHaveAttribute('aria-controls');

    await page.keyboard.type(' /modelz');
    const empty = page.getByRole('status').filter({ hasText: 'No matching command.' });
    await expect(empty).toBeAttached();
    await expect(commands).toBeHidden();
    await expect(message).not.toHaveAttribute('aria-activedescendant');
    await expect(message).not.toHaveAttribute('aria-controls');
    await page.screenshot({ path: info.outputPath('no-command.png') });
    await page.keyboard.press('Backspace');
    await expect(model).toBeVisible();
    await expect(message).toHaveAttribute('aria-controls', await commands.evaluate((list) => list.id));
    await expect(message).toHaveAttribute('aria-activedescendant', await model.evaluate((row) => row.id));
    await page.keyboard.press('Enter');
    await expect(page.getByRole('dialog', { name: 'Model', exact: true })).toBeVisible();
    await expect(message).toHaveText('Review /model');
    await expect(page.getByRole('combobox', { name: 'Search models' })).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(message).toBeFocused();
    await expect(commands).toBeHidden();
    await expect(message).toHaveText('Review /model');
  });
}

test.describe('Code on a narrow touch screen', () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

  test('DS-10: tap a slash command on a narrow screen', async ({ page }, info) => {
    await page.goto(`${HUB_ORIGIN}/code`);
    await page.getByRole('button', { name: 'Toggle the thread list' }).tap();
    const newThread = page.getByRole('button', { name: 'New thread', exact: true });
    await newThread.tap();
    await expect(newThread).not.toBeInViewport();
    const message = page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox');
    await message.tap();
    await page.keyboard.type('/model');
    const model = page.getByRole('option', { name: /^\/model / });
    await expect(model).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('narrow-desktop-command.png') });
    await model.tap();
    await expect(page.getByRole('dialog', { name: 'Model', exact: true })).toBeVisible();
  });
});

for (const theme of ['dark', 'light']) {
  test(`DS-10: resume editing at the caret after an unsuccessful model search in ${theme}`, async ({ page }, info) => {
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto(`${HUB_ORIGIN}/code`);
    await page.getByRole('complementary', { name: 'Threads of this computer' }).getByRole('button', { name: 'New thread' }).click();
    const form = page.getByRole('form', { name: 'Composer', exact: true });
    const message = form.getByRole('textbox');
    const trigger = form.getByRole('button', { name: /^Claude Code default/ });
    const dialog = page.getByRole('dialog', { name: 'Model', exact: true });
    const search = dialog.getByRole('combobox', { name: 'Search models' });
    await message.focus();
    await page.keyboard.type('Review.');
    await page.keyboard.press('ArrowLeft');
    await page.keyboard.press('Control+Shift+M');
    await expect(search).toBeFocused();
    await page.keyboard.type('absent-model-391');
    const empty = dialog.getByRole('status').filter({ hasText: 'No models found' });
    await expect(empty).toBeInViewport({ ratio: 1 });
    await expect(search).not.toHaveAttribute('aria-activedescendant');
    await page.keyboard.press('Enter');
    await expect(search).toBeFocused();
    await expect(message).toHaveText('Review.');
    await page.screenshot({ path: info.outputPath('empty.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await page.screenshot({ path: info.outputPath('resume.png'), animations: 'disabled', scale: 'css' });
    await expect(message).toBeFocused();
    await page.keyboard.type(' notes');
    await expect(message).toHaveText('Review notes.');

    await trigger.press('Enter');
    await expect(search).toBeFocused();
    await expect(search).toHaveValue('');
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(message).toHaveText('Review notes.');
  });
}

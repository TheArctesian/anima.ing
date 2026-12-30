import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true });

const plainChat = { model: 'local-model', prompt: 'Review notes.', reply: 'Done.' };

for (const [width, height, scale, theme] of [[1280, 800, 100, 'dark'], [960, 820, 150, 'light']] as const) {
  test('DS-10: edit Chat settings by keyboard at ' + String(scale) + '% in ' + theme, async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).press('Enter');
    const form = page.getByRole('form', { name: 'Chat composer' });
    const trigger = form.getByRole('button', { name: /^Chat settings/ });
    const dialog = form.getByRole('dialog', { name: 'Chat settings' });
    const system = dialog.getByRole('textbox', { name: 'System prompt' });
    const temperature = dialog.getByRole('combobox', { name: /^Temperature/ });
    const message = form.getByRole('textbox', { name: 'Message', exact: true });
    await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
    await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
    await page.evaluate(() => document.fonts.ready);
    await message.fill(plainChat.prompt);
    await trigger.press('Enter');
    await expect(dialog).toBeVisible();
    await page.screenshot({ path: info.outputPath('opened.png'), animations: 'disabled', scale: 'css' });
    await expect(dialog).toBeInViewport({ ratio: 1 });
    await expect(system).toBeFocused();
    await expect(system).toHaveCSS('outline-style', 'solid');
    await page.keyboard.type('Keep it brief.');
    await page.keyboard.press(info.project.name === 'webkit' ? 'Alt+Tab' : 'Tab');
    await expect(temperature).toBeFocused();
    await expect(temperature).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('temperature.png'), animations: 'disabled', scale: 'css' });
    await page.setViewportSize({ width: 880, height: 720 });
    await expect(dialog).toBeInViewport({ ratio: 1 });
    await expect(temperature).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(trigger).toHaveAccessibleName('Chat settings, custom');
    await expect(message).toHaveText(plainChat.prompt);
    await page.keyboard.press('Space');
    await expect(system).toBeFocused();
    await expect(system).toHaveValue('Keep it brief.');
    await page.keyboard.press('Escape');
    await expect(trigger).toBeFocused();
    await expect(form.getByRole('button', { name: 'Send', exact: true })).toBeEnabled();
    expect(watch.pageErrors).toEqual([]);
  });
}

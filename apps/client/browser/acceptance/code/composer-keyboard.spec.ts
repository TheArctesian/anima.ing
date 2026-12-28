import { expect, test } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

const fixture = { model: 'local-model', prompt: 'A question', reply: 'A reply in progress.', pace: 1500 };

test.beforeEach(async ({ context }) => {
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  await (await installSyntheticHub(context)).signIn();
});

test('DS-10: Tab leaves the Code editor for the attachment control', async ({ page }, info) => {
  await page.goto(`${HUB_ORIGIN}/code`);
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  await inbox.getByRole('button', { name: 'New thread' }).click();
  const composer = page.getByRole('form', { name: 'Composer', exact: true });
  const message = composer.getByRole('textbox');
  await message.focus();
  await page.keyboard.press('Tab');
  const attach = composer.getByRole('button', { name: /^Add to message/ });
  await expect(attach).toBeFocused();
  await expect(attach).toHaveCSS('outline-style', 'solid');
  await expect(composer.getByRole('tooltip', { name: /^Add to message/ })).toHaveCSS('opacity', '1');
  await page.screenshot({ path: info.outputPath('code-focus.png') });
  await page.keyboard.press('Shift+Tab');
  await expect(message).toBeFocused();
});

for (const theme of ['dark', 'light']) {
  test(`DS-10: Tab reaches Chat composer actions and the reason Send is unavailable in ${theme}`, async ({ page }, info) => {
    await page.addInitScript((choice) => localStorage.setItem('anima.theme', choice), theme);
    await page.goto(`${HUB_ORIGIN}/code`);
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const composer = page.getByRole('form', { name: 'Chat composer' });
    const model = composer.getByRole('button', { name: 'Model, ' + fixture.model, exact: true });
    const message = composer.getByRole('textbox', { name: 'Message' });
    const send = composer.getByRole('button', { name: 'Send', exact: true });
    await expect(model).toBeVisible();
    await message.focus();
    await page.keyboard.press('Tab');
    await expect(composer.getByRole('button', { name: 'Attach files' })).toBeFocused();
    await expect(composer.getByRole('tooltip', { name: 'Attach files' })).toHaveCSS('opacity', '1');
    await page.screenshot({ path: info.outputPath(`chat-${theme}-focus.png`) });
    await page.keyboard.press('Tab');
    await expect(composer.getByRole('button', { name: 'Chat settings' })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(model).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(send).toBeFocused();
    await expect(send).toBeDisabled();
    await expect(send).toHaveAccessibleDescription('Write a message first');
    await expect(send).toHaveCSS('outline-style', 'solid');
    await page.keyboard.press('Enter');
    await expect(send).toBeDisabled();
    await page.keyboard.press('Shift+Tab');
    await expect(model).toBeFocused();

    await message.fill(fixture.prompt);
    await model.focus();
    await page.keyboard.press('Tab');
    await expect(send).toBeFocused();
    await page.keyboard.press('Enter');
    const stop = composer.getByRole('button', { name: 'Stop generation' });
    await expect(stop).toBeVisible();
    await model.focus();
    await page.keyboard.press('Tab');
    await expect(stop).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(stop).toBeHidden();
    await expect(message).toHaveText(fixture.prompt);
  });
}

for (const theme of ['dark', 'light']) {
  test('DS-10: resetting Chat settings clears the custom marker in ' + theme, async ({ page }, info) => {
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.goto(HUB_ORIGIN + '/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message', exact: true });
    const trigger = form.getByRole('button', { name: /^Chat settings/ });
    const panel = form.getByRole('dialog', { name: 'Chat settings' });
    const system = panel.getByRole('textbox', { name: 'System prompt' });
    const temperature = panel.getByRole('combobox', { name: /^Temperature/ });
    await expect(form.getByRole('button', { name: 'Model, ' + fixture.model })).toBeVisible();
    await message.fill(fixture.prompt);
    await trigger.press('Space');
    await expect(system).toBeFocused();
    await system.fill('Answer briefly.');
    await temperature.selectOption({ label: '0.5' });
    await page.keyboard.press('Escape');
    await expect(panel).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(trigger).toHaveAccessibleName('Chat settings, custom');
    await page.keyboard.press('Enter');
    await expect(system).toBeFocused();
    await expect(system).toHaveValue('Answer briefly.');
    await system.fill('');
    await expect(trigger).toHaveAccessibleName('Chat settings, custom');
    await temperature.selectOption({ label: 'Default' });
    await expect(trigger).toHaveAccessibleName('Chat settings');
    await expect(form.locator('.trigger.custom')).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(panel).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(message).toHaveText(fixture.prompt);
    await page.screenshot({ path: info.outputPath('reset.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('Space');
    await expect(system).toHaveValue('');
    await expect(temperature.locator('option:checked')).toHaveText('Default');
    await page.keyboard.press('Escape');
    await expect(trigger).toBeFocused();
  });
}

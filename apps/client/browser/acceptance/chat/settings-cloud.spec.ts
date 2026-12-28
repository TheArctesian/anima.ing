import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

const plainChat = { model: 'local-model', cloud: ['@claude/opus'], prompt: 'Keep this draft.', reply: 'Unused.' };

async function changeModel(model: Locator, name: string, touch: boolean) {
  const picker = model.page().getByRole('dialog', { name: 'Model', exact: true });
  if (touch) await model.tap();
  else await model.press('Enter');
  const search = picker.getByRole('combobox', { name: 'Search models' });
  await search.fill(name);
  const match = picker.getByRole('option', { name });
  await expect(match).toBeInViewport();
  if (touch) await match.tap();
  else await search.press('Enter');
  await expect(picker).toBeHidden();
  await expect(model).toHaveAccessibleName(new RegExp('^Model, ' + name));
}

for (const [width, height, scale, theme, touch] of [[1280, 800, 100, 'dark', false], [390, 844, 200, 'light', true]] as const) {
  test.describe(`DS-10 Chat settings at ${width}px and ${scale}% text`, () => {
    test.use({ signedIn: true, hasTouch: touch, colorScheme: theme, reducedMotion: touch ? 'reduce' : 'no-preference' });

    test('cloud models manage temperature while preserving local preferences', async ({ page, context, watch }, info) => {
      const activate = (control: Locator) => touch ? control.tap() : control.press('Enter');
      await page.setViewportSize({ width, height });
      await installDesktopShell(context, { ...EVERY_STATE, plainChat });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code');
      await activate(page.getByRole('button', { name: 'Chat mode', exact: true }));
      const form = page.getByRole('form', { name: 'Chat composer' });
      const message = form.getByRole('textbox', { name: 'Message', exact: true });
      const model = form.getByRole('button', { name: /^Model, / });
      const trigger = form.getByRole('button', { name: /^Chat settings/ });
      const dialog = form.getByRole('dialog', { name: 'Chat settings' });
      const system = dialog.getByRole('textbox', { name: 'System prompt' });
      const temperature = dialog.getByRole('combobox', { name: /^Temperature/ });

      async function closeSettings() {
        if (touch) await dialog.getByRole('button', { name: 'Close Chat settings' }).tap();
        else await page.keyboard.press('Escape');
        await expect(dialog).toBeHidden();
        await expect(trigger).toBeFocused();
        await expect(message).toHaveText(plainChat.prompt);
      }

      await expect(model).toHaveAccessibleName('Model, local-model');
      await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
      await page.evaluate(() => document.fonts.ready);
      await message.fill(plainChat.prompt);
      await activate(trigger);
      await system.fill('Be brief.');
      await temperature.selectOption({ label: '0.5' });
      await closeSettings();

      await changeModel(model, 'Claude Opus', touch);
      await activate(trigger);
      await expect(dialog).toHaveCSS('opacity', '1');
      await expect(system).toHaveValue('Be brief.');
      if (touch) await system.tap();
      await expect(system).toBeFocused();
      await system.fill('Use bullets.');
      await expect(temperature).toBeDisabled();
      await expect(temperature.locator('option:checked')).toHaveText('Auto');
      await expect(temperature).toHaveAccessibleName('Temperature Claude Opus sets its own.');
      await expect(dialog.getByText('Claude Opus sets its own.')).toBeInViewport({ ratio: 1 });
      await expect(temperature).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('cloud.png'), scale: 'css', animations: 'disabled' });
      await closeSettings();

      await changeModel(model, 'local-model', touch);
      await activate(trigger);
      await expect(dialog).toHaveCSS('opacity', '1');
      await expect(system).toHaveValue('Use bullets.');
      await expect(temperature).toBeEnabled();
      await expect(temperature.locator('option:checked')).toHaveText('0.5');
      await page.screenshot({ path: info.outputPath('local.png'), scale: 'css', animations: 'disabled' });
      await closeSettings();
      await expect(page.getByRole('article')).toHaveCount(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

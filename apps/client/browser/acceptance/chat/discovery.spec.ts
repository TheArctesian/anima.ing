import { expect, test, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const draft = 'What changed last night?';

async function arrange(page: Page, theme: string): Promise<void> {
  await installDesktopShell(page.context(), { ...EVERY_STATE, plainChat: { model: 'local-model', prompt: draft, reply: 'Ready.' } });
  await (await installSyntheticHub(page.context())).signIn();
  await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
  await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.evaluate(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: { checkModel?: string }) => Promise<unknown> };
    const invoke = shell.invoke;
    const counts = { lists: 0, messages: 0 };
    Reflect.set(window, '__discovery', counts);
    shell.invoke = (name, args) => {
      if (name === 'model_chat_send') counts.messages++;
      if (name !== 'model_chat_models' || args?.checkModel !== undefined) return invoke(name, args);
      const attempt = ++counts.lists;
      return new Promise((resolve, reject) => {
        window.addEventListener('answer-models', () => {
          if (attempt === 1) reject(new Error('Synthetic offline'));
          else resolve({ data: attempt === 2 ? [] : [{ id: 'local-model' }] });
        }, { once: true });
      });
    };
  });
  await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
}

async function answer(page: Page): Promise<void> {
  await expect(page.getByText('Loading local models…')).toBeVisible();
  await page.evaluate(() => window.dispatchEvent(new Event('answer-models')));
}

async function help(page: Page): Promise<void> {
  const disclosure = page.getByText('Connect a local model', { exact: true });
  const hosting = page.getByRole('link', { name: 'Hosting → Models' });
  await expect(hosting).toBeHidden();
  await disclosure.press('Enter');
  await expect(hosting).toHaveAttribute('href', '/hosting/models');
  await expect(hosting).toBeInViewport({ ratio: 1 });
  await expect(page.getByText('anima model address register --device <device-id>')).toBeVisible();
  // WebKit uses Option-Tab to include links in keyboard navigation.
  const links = test.info().project.name === 'webkit' ? 'Alt+' : '';
  await page.keyboard.press(links + 'Tab');
  await expect(hosting).toBeFocused();
  await expect(page.locator('details .region').filter({ has: hosting })).toHaveCSS('opacity', '1');
  await page.screenshot({ path: test.info().outputPath('help.png'), animations: 'disabled' });
  await page.keyboard.press(links + 'Shift+Tab');
  await expect(disclosure).toBeFocused();
  await page.keyboard.press('Space');
  await expect(hosting).toBeHidden();
}

for (const viewport of [{ width: 1280, height: 800 }, { width: 900, height: 600 }]) {
  test.describe(`Desktop Chat model discovery at ${String(viewport.width)}px`, () => {
    test.use({ viewport });
    for (const theme of ['dark', 'light']) {
      test(`recover from offline and empty catalogs without losing draft or focus in ${theme}`, async ({ page }) => {
        await arrange(page, theme);
        const composer = page.getByRole('form', { name: 'Chat composer' });
        const message = composer.getByRole('textbox', { name: 'Message' });
        const send = composer.getByRole('button', { name: 'Send', exact: true });
        const refresh = page.getByRole('button', { name: 'Refresh models', exact: true });
        await message.fill(draft);
        await answer(page);
        await expect(page.getByRole('alert').filter({ hasText: 'Could not load local models' })).toBeVisible();
        await expect(send).toBeDisabled();
        await help(page);
        await refresh.press('Enter');
        await answer(page);
        await expect(page.getByText('No chat models are available on this computer.')).toBeVisible();
        await expect(refresh).toBeFocused();
        await expect(send).toBeDisabled();
        await page.screenshot({ path: test.info().outputPath('empty.png'), animations: 'disabled' });
        await refresh.press('Enter');
        await answer(page);
        await expect(composer.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
        await expect(refresh).toBeHidden();
        await expect(message).toHaveText(draft);
        await expect(message).toBeFocused();
        await expect(send).toBeEnabled();
        expect(await page.evaluate(() => Reflect.get(window, '__discovery'))).toEqual({ lists: 3, messages: 0 });
        await page.screenshot({ path: test.info().outputPath('ready.png'), animations: 'disabled' });
      });
    }
  });
}

test('a slow model refresh leaves focus in the draft when the user resumes typing', async ({ page }) => {
  await arrange(page, 'dark');
  await answer(page);
  const refresh = page.getByRole('button', { name: 'Refresh models', exact: true });
  await refresh.press('Enter');
  await expect(page.getByText('Loading local models…')).toBeVisible();
  const message = page.getByRole('form', { name: 'Chat composer' }).getByRole('textbox', { name: 'Message' });
  await message.fill(draft);
  await expect(message).toBeFocused();
  await answer(page);
  await expect(page.getByText('No chat models are available on this computer.')).toBeVisible();
  await expect(message).toBeFocused();
  await expect(message).toHaveText(draft);
});

for (const [width, theme] of [[390, 'light'], [1024, 'dark']] as const) {
  test.describe('Chat touch recovery at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 750 }, hasTouch: true });
    test('open setup help and recover a local model without sending the draft', async ({ page }) => {
      await arrange(page, theme);
      const message = page.getByRole('textbox', { name: 'Message' });
      await message.fill(draft);
      await answer(page);
      const refresh = page.getByRole('button', { name: 'Refresh models', exact: true });
      const toggle = page.getByText('Connect a local model', { exact: true });
      const link = page.getByRole('link', { name: 'Hosting → Models' });
      await expect(refresh).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: test.info().outputPath('offline.png'), animations: 'disabled' });
      for (const control of [toggle, refresh]) {
        const box = await control.boundingBox();
        expect(box?.height).toBeGreaterThanOrEqual(44);
        await expect(control).toBeInViewport({ ratio: 1 });
      }
      await toggle.tap();
      await expect(link).toHaveAttribute('href', '/hosting/models');
      await expect(page.locator('details .region').filter({ has: link })).toHaveCSS('opacity', '1');
      await link.tap({ trial: true });
      await expect(link).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: test.info().outputPath('setup.png'), animations: 'disabled' });
      await toggle.tap();
      await expect(link).toBeHidden();
      await refresh.tap();
      await answer(page);
      await expect(page.getByText('No chat models are available on this computer.')).toBeVisible();
      await refresh.tap();
      await answer(page);
      await expect(page.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
      await expect(message).toHaveText(draft);
      expect(await page.evaluate(() => Reflect.get(window, '__discovery'))).toEqual({ lists: 3, messages: 0 });
    });
  });
}

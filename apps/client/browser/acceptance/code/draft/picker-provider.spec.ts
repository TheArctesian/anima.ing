import { expect, test, type Page } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

test.beforeEach(async ({ context }) => {
  const model = { value: 'review', name: 'Review model', efforts: ['medium'], default_effort: 'medium' };
  await installDesktopShell(context, { ...EVERY_STATE, models: [{ program: 'codex', models: [model] }] });
  await (await installSyntheticHub(context)).signIn();
});

async function refuseCatalogue(page: Page) {
  // The runner asks on draft creation and again when opening the picker. Recover only on Retry.
  await page.evaluate(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call?: string } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    shell.invoke = (command, args) => {
      if (command === 'agent_runner_call' && args?.action?.call === 'models') {
        return Promise.resolve({ outcome: 'refused', why: { refusal: 'program_does_not_answer' } });
      }
      return invoke(command, args);
    };
    Reflect.set(window, 'restoreCatalogue', () => { shell.invoke = invoke; });
  });
}

for (const theme of ['dark', 'light']) {
  test(`DS-10: recover a provider list by keyboard without changing the draft model in ${theme}`, async ({ page, browserName }, info) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto(`${HUB_ORIGIN}/code`);
    await refuseCatalogue(page);
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await inbox.getByRole('button', { name: 'New thread' }).click();
    await page.mouse.move(1, 1);
    const form = page.getByRole('form', { name: 'Composer', exact: true });
    const message = form.getByRole('textbox');
    const dialog = page.getByRole('dialog', { name: 'Model', exact: true });
    const search = dialog.getByRole('combobox', { name: 'Search models' });
    const rail = dialog.getByRole('toolbar', { name: 'Providers' });
    const codex = rail.getByRole('button', { name: 'Codex', exact: true });
    const notice = dialog.getByRole('status').filter({ hasText: 'Models could not load' });
    const retry = notice.getByRole('button', { name: 'Retry' });
    await expect(form.getByRole('button', { name: /^Claude Code default/ })).toBeVisible();
    await message.focus();
    await page.keyboard.type('Review.');
    await page.keyboard.press('ArrowLeft');
    await page.keyboard.press('Control+Shift+M');
    await expect(search).toBeFocused();
    await expect(notice).toContainText('The program did not answer.');
    await page.keyboard.press('ArrowLeft');
    await expect(rail.getByRole('button', { name: 'Claude Code' })).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect(codex).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(codex).toHaveAttribute('aria-pressed', 'true');
    await expect(dialog.getByRole('option', { name: /Codex default/ })).toBeVisible();
    await expect(dialog.getByRole('option', { name: /Review model/ })).toHaveCount(0);
    await expect(codex).toHaveCSS('outline-style', 'solid');
    await expect(notice).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('refused.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('ArrowRight');
    await expect(search).toBeFocused();
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    for (let i = 0; i < 8 && !await retry.evaluate(node => node === document.activeElement); i++) await page.keyboard.press(tab);
    await expect(retry).toBeFocused();
    await expect(retry).toHaveCSS('outline-style', 'solid');
    await page.screenshot({ path: info.outputPath('retry.png'), animations: 'disabled', scale: 'css' });
    await page.evaluate(() => (Reflect.get(window, 'restoreCatalogue') as () => void)());
    await page.keyboard.press('Enter');
    await expect(notice).toHaveCount(0);
    await expect(dialog.getByRole('option', { name: /Review model/ })).toHaveAttribute('aria-selected', 'false');
    await expect(codex).toHaveAttribute('aria-pressed', 'true');
    await expect(search).toBeFocused();
    await expect(dialog.getByRole('status').filter({ hasText: 'Waited' })).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('recovered.png'), animations: 'disabled', scale: 'css' });
    await expect(dialog).toHaveCSS('visibility', 'visible');
    await page.keyboard.press('Escape');
    await expect(message).toBeFocused();
    await expect(form.getByRole('button', { name: /^Claude Code default/ })).toBeVisible();
    await page.keyboard.type(' notes');
    await expect(message).toHaveText('Review notes.');
  });
}

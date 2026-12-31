import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const repository = 'https://example.test/release.git';

async function openPalette(page: Page, theme: string): Promise<Locator> {
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await installDesktopShell(page.context(), EVERY_STATE);
  await (await installSyntheticHub(page.context())).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('complementary', { name: 'Threads of this computer' }).getByRole('button', { name: 'New thread' }).click();
  await page.evaluate(() => {
    interface Args { action?: { call: string; folder: string } }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Args) => Promise<unknown> };
    const invoke = shell.invoke;
    const submitted: unknown[] = [];
    Reflect.set(window, '__submitted', submitted);
    shell.invoke = (name, args) => {
      const action = args?.action;
      if (name !== 'agent_runner_call' || !action) return invoke(name, args);
      if (action.call === 'folders') {
        if (action.folder === '/restricted') return new Promise(resolve => {
          window.addEventListener('deny-folder', () => resolve({ outcome: 'refused', why: { refusal: 'folder_not_permitted' } }), { once: true });
        });
        if (action.folder === '/') return Promise.resolve({ outcome: 'folders', folder: '/', folders: ['work'], more: false });
        return Promise.resolve({ outcome: 'folders', folder: '/work', folders: ['notes', 'release'], more: true });
      }
      if (action.call !== 'create_project' && action.call !== 'clone_project') return invoke(name, args);
      submitted.push(action);
      return new Promise(resolve => {
        window.addEventListener('deny-project', () => resolve({ outcome: 'refused', why: { refusal: 'cannot_create_project' } }), { once: true });
      });
    };
  });
  const trigger = page.getByRole('group', { name: 'Project and computer' }).locator('button[aria-haspopup="listbox"]').first();
  await trigger.click();
  await page.getByRole('option', { name: 'Add project' }).click();
  const palette = page.getByRole('dialog', { name: 'Add project' });
  await expect(palette.getByRole('combobox')).toBeFocused();
  return palette;
}

async function browse(page: Page, palette: Locator): Promise<void> {
  const field = palette.getByRole('combobox');
  await field.fill('nonexistent');
  await expect(palette.getByText('No matching sources.')).toBeVisible();
  await field.clear();
  await field.press('ArrowDown');
  await expect(palette.getByRole('option', { selected: true })).toContainText('Local folder');
  await field.press('Enter');
  await expect(palette.getByRole('option', { name: 'notes' })).toBeVisible();
  await field.fill('none');
  await expect(palette.getByText('No matching folders.')).toBeVisible();
  await field.fill('rel');
  await expect(palette.getByRole('option')).toHaveText('release');
  await field.fill('/restricted');
  await field.press('Enter');
  await expect(palette.getByRole('status')).toHaveText('Loading folders…');
  await page.screenshot({ path: test.info().outputPath('loading.png'), animations: 'disabled' });
  await expect(palette.getByRole('option')).toHaveCount(0);
  await field.press('Enter');
  await expect(palette).toBeVisible();
  await page.evaluate(() => window.dispatchEvent(new Event('deny-folder')));
  await expect(palette.getByRole('alert')).toContainText('not an absolute folder');
  await expect(field).toHaveAttribute('aria-expanded', 'false');
  await page.screenshot({ path: test.info().outputPath('folder-error.png'), animations: 'disabled' });
  await field.fill('/work');
  await expect(palette.getByRole('option', { name: 'Go to /work' })).toBeVisible();
  await field.press('Enter');
  await expect(palette.getByRole('option', { name: 'release' })).toBeVisible();
  await field.press('Backspace');
  await expect(palette.getByRole('option', { name: 'work', exact: true })).toBeVisible();
  await field.press('Backspace');
  await expect(palette.getByText('Sources')).toBeVisible();
  await expect(palette.getByRole('status')).toHaveText('4 results');
  await field.press('Escape');
  await expect(palette).toBeHidden();
}

async function formCase(page: Page, palette: Locator, clone: boolean): Promise<void> {
  const search = palette.getByRole('combobox');
  await search.fill(clone ? 'Git URL' : 'New project');
  await search.press('Enter');
  const form = page.getByRole('dialog', { name: clone ? 'Clone Git repository' : 'New project' });
  const url = form.getByRole('textbox', { name: 'Git URL' });
  const name = form.getByRole('textbox', { name: 'Name' });
  const location = form.getByRole('textbox', { name: 'Location' });
  const submit = form.getByRole('button', { name: clone ? 'Clone project' : 'Create project' });
  await name.fill('bad/name');
  await location.fill('../work');
  await submit.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(location).toHaveAttribute('aria-invalid', 'true');
  if (clone) await expect(url).toHaveAttribute('aria-invalid', 'true');
  await expect(clone ? url : name).toBeFocused();
  expect(await name.evaluate((el: HTMLInputElement) => el.offsetWidth === el.parentElement?.clientWidth)).toBe(true);
  await page.screenshot({ path: test.info().outputPath('invalid.png'), animations: 'disabled' });
  expect(await page.evaluate(() => Reflect.get(window, '__submitted'))).toEqual([]);
  if (clone) await url.fill(repository);
  await name.fill('release');
  await location.fill('/work');
  await expect(form.getByText('/work/release')).toBeVisible();
  await submit.press('Enter');
  await expect(form.getByRole('status')).toContainText(clone ? 'Cloning' : 'Creating');
  await expect(location).toBeDisabled();
  await expect(form.getByRole('button', { name: 'Cancel' })).toBeDisabled();
  await page.screenshot({ path: test.info().outputPath('pending.png'), animations: 'disabled' });
  await page.keyboard.press('Escape');
  await expect(form).toBeVisible();
  await page.evaluate(() => window.dispatchEvent(new Event('deny-project')));
  const refusal = form.getByRole('alert').filter({ hasText: 'Check the location before retrying' });
  await expect(refusal).toContainText('The project could not be created.');
  await expect(refusal).toBeInViewport({ ratio: 1 });
  await expect(name).toHaveValue('release');
  const action = { name: 'release', folder: '/work/release', call: clone ? 'clone_project' : 'create_project', ...(clone && { url: repository }) };
  expect(await page.evaluate(() => Reflect.get(window, '__submitted'))).toEqual([action]);
  await page.screenshot({ path: test.info().outputPath('refused.png'), animations: 'disabled' });
  await form.getByRole('button', { name: 'Cancel' }).press('Enter');
  await expect(form).toBeHidden();
}

for (const width of [1280, 900]) {
  test.describe(`Desktop project entry ${String(width)}px`, () => {
    test.use({ viewport: { width, height: width === 900 ? 600 : 800 } });
    for (const theme of ['dark', 'light']) {
      test(`keyboard browsing with delayed folder refusal in ${theme}`, async ({ page }) => {
        await browse(page, await openPalette(page, theme));
      });
      for (const clone of [false, true]) {
        test(`${clone ? 'clone' : 'create'} validation and recovery in ${theme}`, async ({ page }) => {
          await formCase(page, await openPalette(page, theme), clone);
        });
      }
    }
  });
}

import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

const opener = (page: Page) => page.getByRole('button', { name: 'Open the command palette' });
const lastAction = (page: Page) => page.locator('[data-kit="palette-open"]').getByRole('status');
const search = (page: Page) => page.getByRole('combobox', { name: 'Search commands and chats' });
const paletteKey = 'Open or close the command palette';

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function showRow(row: Locator, name: string) {
  await row.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(row).toBeInViewport({ ratio: 1 });
  for (const cell of await row.getByRole('cell').all()) await expect(cell).toBeInViewport({ ratio: 1 });
  await capture(row.page(), name);
}

async function reference(page: Page) {
  const web = page.locator('[data-kit="web-keys"]');
  await expect(web.getByRole('columnheader')).toHaveText(['Command', 'T3 Code', 'Web client', 'Platform', "The browser's key"]);
  const remap = web.getByRole('row').filter({ has: page.getByRole('rowheader', { name: paletteKey }) });
  await expect(remap.getByRole('cell')).toHaveText(['Ctrl+K', 'Alt+Shift+K', 'Windows and Linux', 'Search the web from the address bar']);
  await showRow(remap, 'browser-remap');

  const clashes = page.locator('[data-kit="clashes"]');
  await expect(clashes.getByRole('columnheader')).toHaveText(['Keys', 'Client', 'In Code', 'Already', 'Kept because']);
  const windows = clashes.getByRole('row').filter({ hasText: 'Start NVDA' });
  await expect(windows.getByRole('rowheader')).toHaveText('Ctrl+Alt+N');
  await expect(windows.getByRole('cell')).toHaveText([
    'Desktop app, Windows and Linux', /New chat without a project/, /Windows: Start NVDA/, /Ctrl\+Shift\+U.*Linux keeps/,
  ]);
  await expect(clashes.getByText('Not ruled yet')).toHaveCount(0);
  await showRow(windows, 'screen-reader-conflict');
}

async function switchClient(page: Page) {
  const keys = page.locator('[data-kit="key-table"]');
  const toggle = keys.getByRole('row').filter({ hasText: paletteKey }).locator('kbd');
  await expect(toggle).toHaveText('⌘K');
  await page.getByRole('radio', { name: 'Mac', exact: true }).press('End');
  await expect(page.getByRole('radio', { name: 'Windows and Linux' })).toBeChecked();
  await expect(toggle).toHaveText('Ctrl+K');
  await page.getByRole('radio', { name: 'Desktop app' }).press('End');
  await expect(page.getByRole('radio', { name: 'Web', exact: true })).toBeChecked();
  await expect(toggle).toHaveText('Alt+Shift+K');
  await expect(keys.getByRole('row').filter({ hasText: 'Open agent usage' }).locator('kbd')).toHaveText('Alt+Shift+U');
}

async function runAction(page: Page) {
  await opener(page).press('Alt+Shift+k');
  const field = search(page);
  await expect(field).toBeFocused();
  await field.fill('>usage');
  const usage = page.getByRole('option', { name: 'Open usage', selected: true });
  await expect(usage).toContainText('Alt+Shift+U');
  await expect(field).toHaveAttribute('aria-activedescendant', await usage.evaluate(node => node.id));
  await capture(page, 'web-shortcut');
  await field.press('Enter');
  await expect(field).toBeHidden();
  await expect(lastAction(page)).toHaveText('Last action: usage.open');
  await expect(opener(page)).toBeFocused();
}

async function unavailable(page: Page, state: string, note: string) {
  await page.getByRole('radio', { name: state, exact: true }).click();
  await opener(page).press('Enter');
  const field = search(page);
  await expect(field).toBeFocused();
  await expect(field).toHaveValue('');
  await field.fill('release');
  const dialog = page.getByRole('dialog', { name: 'Command palette' });
  await expect(dialog.getByRole('status')).toHaveText('0 results. ' + note);
  await expect(dialog.getByText(note, { exact: true })).toBeInViewport({ ratio: 1 });
  await expect(dialog.locator('kbd')).toHaveText(['↑', '↓', 'Enter', 'Esc']);
  await expect(field).toHaveAttribute('aria-expanded', 'false');
  await field.press('Enter');
  await expect(field).toBeFocused();
  await capture(page, state);
  await field.fill('>release');
  await expect(dialog.getByRole('status')).toHaveText('0 results');
  await expect(dialog.getByText(note, { exact: true })).toHaveCount(0);
  await expect(dialog.getByText('No matching actions.')).toBeVisible();
  await field.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(opener(page)).toBeFocused();
  await expect(lastAction(page)).toHaveText('Last action: Nothing yet');
}

async function recover(page: Page) {
  await page.getByRole('radio', { name: 'Ready', exact: true }).click();
  await opener(page).press('Enter');
  const field = search(page);
  await expect(field).toBeFocused();
  await field.fill('release');
  await expect(page.getByRole('dialog').getByRole('status')).toHaveText('2 results');
  const selected = page.getByRole('option', { selected: true });
  await expect(selected).toContainText('Release record for the daemon');
  await field.press('ArrowDown');
  await expect(selected).toContainText('Release notes for 0.8');
  await expect(field).toHaveAttribute('aria-activedescendant', await selected.evaluate(node => node.id));
  await capture(page, 'recovered-selection');
  await field.press('Enter');
  await expect(field).toBeHidden();
  await expect(lastAction(page)).toHaveText('Last action: open chat c7');
  await expect(opener(page)).toBeFocused();
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const [width, theme] of [[1024, 'dark'], [1280, 'light']] as const) {
    test.describe('Code palette kit ' + theme, () => {
      test.use({ signedIn: true, viewport: { width, height: 800 }, reducedMotion: 'reduce' });
      test.beforeEach(async ({ page }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/palette');
        await expect(page.getByRole('heading', { level: 1, name: 'Command palette' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await page.evaluate(() => document.fonts.ready);
        await page.mouse.move(0, 0);
      });
      test.afterEach(({ hub, watch }) => {
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: check browser and screen reader conflicts and open the palette with the remapped shortcut', async ({ page }) => {
        await reference(page);
        await switchClient(page);
        await runAction(page);
      });

      test('DS-10: announce unavailable chats only during chat search and navigate the recovered results', async ({ page }) => {
        await unavailable(page, 'Loading', 'Loading chats…');
        await unavailable(page, 'Failed', "Couldn't load chats.");
        await recover(page);
      });
    });
  }
}

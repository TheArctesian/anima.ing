import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

// The panel specimen only changes local state or reports the requested action.
// Its localhost strings must never be opened in another browser or requested.
test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 1000 } });

async function capture(region: Locator, name: string) {
  await region.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

// macOS WebKit uses Option+Tab to include buttons in keyboard traversal.
function tabKey() {
  return test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
}

async function expectKeyboardFocus(action: Locator) {
  await expect(action).toBeFocused();
  await expect(action).toBeInViewport({ ratio: 1 });
  expect(await action.evaluate(el => el.matches(':focus-visible'))).toBe(true);
  await expect(action).toHaveCSS('outline-style', 'solid');
  expect(await action.evaluate(el => parseFloat(getComputedStyle(el).outlineWidth))).toBeGreaterThan(0);
}

async function addressRecovery(live: Locator) {
  const address = live.getByRole('textbox', { name: 'Enter URL' });
  const external = live.getByRole('button', { name: 'Open in system browser' });
  const reason = 'Could not open this address. Enter an http or https URL.';
  await expect(live.getByRole('button', { name: 'Forward' })).toBeDisabled();
  await address.focus();
  await expect(external).toBeVisible();
  await address.fill('not an address');
  await address.press('Enter');
  await expect(address).toHaveValue('not an address');
  await expect(address).toHaveAttribute('aria-invalid', 'true');
  await expect(address).toHaveAccessibleDescription(reason);
  await expect(live.getByRole('alert')).toHaveText(reason);
  await expect(external).toHaveCount(0);
  await capture(live, 'refusal');
  await address.press('Escape');
  await expect(address).toHaveValue('http://localhost:5173/sign-in');
  await expect(live.getByRole('alert')).toHaveCount(0);
  await address.fill('localhost:8080/health');
  await address.press('Enter');
  await expect(address).toHaveValue('http://localhost:8080/health');
  await address.focus();
  await expect(external).toBeVisible();
}

async function devicePreview(page: Page, live: Locator) {
  const trigger = live.getByRole('button', { name: 'Preview menu' });
  await trigger.press('ArrowDown');
  const menu = page.getByRole('menu', { name: 'Preview menu' });
  await expect(menu.getByRole('menuitem', { name: /Find on page/ })).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await expect(menu.getByRole('menuitem', { name: 'Show device toolbar' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(trigger).toBeFocused();
  const toolbar = live.getByRole('toolbar', { name: 'Browser device toolbar' });
  const preset = toolbar.getByRole('combobox', { name: 'Browser device preset' });
  const lock = toolbar.getByRole('button', { name: 'Lock aspect ratio' });
  const width = toolbar.getByRole('spinbutton', { name: 'Viewport width' });
  const height = toolbar.getByRole('spinbutton', { name: 'Viewport height' });
  await expect(preset).toHaveValue('iphone-se');
  await preset.selectOption('iphone-12-pro');
  await expect(live.getByText('390 × 844')).toBeVisible();
  await lock.press('Space');
  await expect(lock).toHaveAttribute('aria-pressed', 'true');
  await width.fill('195');
  await width.blur();
  await expect(height).toHaveValue('422');
  await expect(preset).toHaveValue('');
  await toolbar.getByRole('button', { name: 'Rotate viewport' }).press('Enter');
  await expect(width).toHaveValue('422');
  await expect(height).toHaveValue('195');
  await expect(live.getByText('422 × 195')).toBeVisible();
  await capture(live, 'locked-rotated');
  await toolbar.getByRole('button', { name: 'Close device toolbar' }).press('Enter');
  await expect(toolbar).toHaveCount(0);
  await expect(live.getByText('The page fills the tab.')).toBeVisible();
  await expect(live.getByRole('textbox', { name: 'Enter URL' })).toHaveValue('http://localhost:8080/health');
}

async function historyAndFailure(page: Page) {
  const empty = page.locator('[data-kit="browser-nothing"]');
  await expect(empty.getByRole('heading', { name: 'No preview yet' })).toBeVisible();
  await expect(empty.getByRole('button', { name: 'Refresh' })).toBeDisabled();
  await expect(empty.getByRole('list')).toHaveCount(0);
  await capture(empty, 'empty');
  const start = page.locator('[data-kit="browser-start"]');
  const recent = start.getByRole('region', { name: 'Recently used' });
  const servers = start.getByRole('region', { name: 'Local servers' });
  await expect(recent.getByRole('listitem')).toHaveCount(3);
  await expect(servers.getByRole('listitem')).toHaveCount(2);
  await recent.getByRole('button', { name: 'Remove http://localhost:8080/health from history' }).press('Enter');
  await expect(page.getByText('Last action: forget http://localhost:8080/health', { exact: true })).toBeVisible();
  const hub = servers.getByRole('button', { name: /anima-hub/ });
  await servers.getByRole('button', { name: /vite/ }).focus();
  await page.keyboard.press(tabKey());
  await expectKeyboardFocus(hub);
  await page.keyboard.press('Enter');
  await expect(page.getByText('Last action: open http://localhost:8080', { exact: true })).toBeVisible();
  await expectKeyboardFocus(hub);
  await capture(start, 'local-server');

  const failed = page.locator('[data-kit="browser-unreachable"]');
  const alert = failed.getByRole('alert');
  const reason = alert.getByText('ERR_CONNECTION_REFUSED at http://localhost:5173/');
  await expect(alert.getByRole('heading')).toHaveText("This site can't be reached");
  await expect(reason).toBeHidden();
  await alert.getByRole('button', { name: 'Reload' }).focus();
  await page.keyboard.press('Shift+' + tabKey());
  await expectKeyboardFocus(alert.getByRole('button', { name: 'Details' }));
  await page.keyboard.press('Enter');
  const hide = alert.getByRole('button', { name: 'Hide details' });
  await expect(hide).toHaveAttribute('aria-expanded', 'true');
  await expect(reason).toBeVisible();
  await expectKeyboardFocus(hide);
  await capture(failed, 'connection-details');
  await hide.press('Enter');
  await expect(reason).toBeHidden();
  await alert.getByRole('button', { name: 'Reload' }).press('Enter');
  // Reload passes its click directly to the fixture, which appends the serialized event.
  const action = page.locator('p[aria-live="polite"]').filter({ hasText: /^Last action:/ });
  await expect(action).toHaveText(/^Last action: reload \{.*\}$/);
  await expect(action).toBeVisible();
  await expect(failed.getByRole('textbox', { name: 'Enter URL' })).toHaveValue('http://localhost:5173/');
}

async function panelTabs(page: Page) {
  const panel = page.locator('[data-kit="panel"]');
  const edge = panel.getByRole('separator', { name: 'Resize the panel' });
  const file = panel.getByRole('tab', { name: '+page.svelte' });
  const files = panel.getByRole('tab', { name: 'Files', exact: true });
  await expect(file).toHaveAttribute('aria-selected', 'true');
  const explorer = panel.getByRole('complementary', { name: 'File explorer' });
  const tree = explorer.getByRole('group', { name: 'anima files' });
  await expect(tree.getByRole('treeitem', { name: /README\.md/ })).toBeVisible();
  await expect(explorer.getByRole('separator', { name: 'Resize file explorer' })).toBeVisible();
  await capture(panel, 'file-explorer');
  await file.press('ArrowLeft');
  await expect(files).toHaveAttribute('aria-selected', 'true');
  await expect(explorer).toHaveCount(0);
  const list = panel.getByRole('tabpanel', { name: 'Files' });
  const search = list.getByRole('searchbox', { name: 'Search anima files' });
  await search.fill('README.md');
  await expect(list.getByRole('treeitem', { name: /README\.md/ })).toBeVisible();
  await expect(list.getByRole('treeitem', { name: /package\.json/ })).toHaveCount(0);
  await capture(panel, 'filtered-files');
  await search.press('Escape');
  await expect(search).toHaveValue('');
  await expect(list.getByRole('treeitem', { name: /package\.json/ })).toBeVisible();
  await files.press('Delete');
  await expect(file).toHaveAttribute('aria-selected', 'true');
  await file.press('Delete');
  await expect(panel.getByRole('tab')).toHaveCount(0);
  await edge.press('End');
  await expect(edge).toHaveAttribute('aria-valuenow', '360');
  const choices = panel.getByRole('list', { name: 'Open a surface' });
  const browser = choices.getByRole('button', { name: /^Browser/ });
  await expect(browser).toHaveAttribute('aria-keyshortcuts', 'B');
  await choices.getByRole('button', { name: /^Terminal/ }).focus();
  await page.keyboard.press('Shift+' + tabKey());
  await expectKeyboardFocus(browser);
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(page.getByText('Last action: open surface terminal', { exact: true })).toBeVisible();
  await page.keyboard.press('b');
  await expect(page.getByText('Last action: open surface browser', { exact: true })).toBeVisible();
  await page.keyboard.press('ArrowUp');
  await expectKeyboardFocus(browser);
  await capture(panel, 'empty-panel');
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['dark', 'light'] as const) {
    test.describe('Code panel specimen in ' + theme, () => {
      test.beforeEach(async ({ page }) => {
        await page.emulateMedia({ colorScheme: theme });
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/panel');
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(page.locator('[data-kit="browser-live"]')).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
      });

      test.afterEach(async ({ page, watch, hub }) => {
        expect(new URL(page.url()).pathname).toBe('/code-kit/panel');
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: recover from a refused address, lock a device size and rotate', async ({ page }) => {
        const live = page.locator('[data-kit="browser-live"]');
        await addressRecovery(live);
        await devicePreview(page, live);
      });

      test('DS-10: inspect empty and recent previews, server choice and unreachable details', async ({ page }) => {
        await historyAndFailure(page);
      });

      test('DS-10: filter the file tree and close tabs to reach keyboard surface choices', async ({ page }) => {
        await panelTabs(page);
      });
    });
  }
}

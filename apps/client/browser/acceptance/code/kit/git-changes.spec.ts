import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

// The kit's scoped panels render static checkpoints. Requests update only its local "Asked" receipt.
const panel = (page: Page, label: string) => page.getByRole('region', { name: 'Changes panel ' + label, exact: true });
const scope = (root: Locator) => root.getByRole('combobox', { name: 'Show changes of' });

async function centre(root: Locator) {
  await root.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(root).toBeInViewport({ ratio: 1 });
}

async function capture(root: Locator, name: string) {
  await expect(root).toBeInViewport({ ratio: 1 });
  await root.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function checkSigns(patch: Locator) {
  const added = patch.locator('tr.added');
  const removed = patch.locator('tr.removed');
  await expect(added).toHaveCount(4);
  await expect(removed).toHaveCount(1);
  await expect(added.first().locator('.sign')).toHaveText('+added');
  await expect(removed.locator('.sign')).toHaveText('-removed');
  const colours = (row: Locator) => row.evaluate(node => {
    const sign = node.querySelector('.sign');
    if (!sign) throw new Error('Missing diff sign');
    return { tint: getComputedStyle(node).backgroundColor, sign: getComputedStyle(sign).color };
  });
  const plus = await colours(added.first());
  const minus = await colours(removed);
  expect(plus.tint).not.toBe(minus.tint);
  expect(plus.sign).not.toBe(minus.sign);
}

async function findEdits(ready: Locator, tab: string) {
  const file = ready.getByRole('button', { name: /push\.rs/ });
  const patch = ready.getByRole('region', { name: /Diff of .*push\.rs/ });
  await checkSigns(patch);
  await file.press('Enter');
  await expect(file).toBeFocused();
  await expect(file).toHaveAttribute('aria-expanded', 'false');
  await expect(patch).toHaveCount(0);

  const find = ready.getByRole('button', { name: 'Find in changes' });
  await scope(ready).press(tab);
  await expect(find).toBeFocused();
  await ready.page().keyboard.press('Enter');
  const query = ready.getByRole('searchbox', { name: 'Find in changes' });
  await expect(query).toBeFocused();
  await query.fill('status.is_default_branch');
  await expect(file).toHaveAttribute('aria-expanded', 'true');
  const removed = patch.locator('tr.removed mark');
  const added = patch.locator('tr.added mark');
  await expect(removed).toHaveText('status.is_default_branch');
  await expect(removed).toBeInViewport({ ratio: 1 });
  await query.press('Enter');
  await expect(added).toBeInViewport({ ratio: 1 });
  await expect(removed).toHaveCount(0);
  await expect(query).toBeFocused();
  await capture(ready, 'added-match');
  await query.press('Shift+Enter');
  await expect(removed).toBeInViewport({ ratio: 1 });
  await query.press('Escape');
  await expect(find).toBeFocused();
  await expect(find).toHaveAttribute('aria-expanded', 'false');
  await expect(file).toHaveAttribute('aria-expanded', 'false');
  await expect(patch).toHaveCount(0);
}

async function refresh(ready: Locator, tab: string) {
  const page = ready.page();
  await page.keyboard.press(tab);
  const wrap = ready.getByRole('button', { name: 'Enable line wrapping' });
  await expect(wrap).toBeFocused();
  await page.keyboard.press('Enter');
  const unwrap = ready.getByRole('button', { name: 'Disable line wrapping' });
  await expect(unwrap).toHaveAttribute('aria-pressed', 'true');
  await page.keyboard.press(tab);
  const reload = ready.getByRole('button', { name: 'Refresh diff' });
  await expect(reload).toBeFocused();
  await expect(reload).toHaveCSS('outline-style', 'solid');
  await expect(reload).not.toHaveCSS('outline-width', '0px');
  await page.keyboard.press('Enter');
  await expect(page.getByText('Asked: refresh', { exact: true })).toBeAttached();
  await expect(scope(ready)).toHaveValue('turn-3');
  await expect(unwrap).toHaveAttribute('aria-pressed', 'true');
  await capture(ready, 'refresh-turn');
}

async function incomplete(page: Page) {
  const limited = panel(page, 'over the limit');
  await centre(limited);
  await expect(scope(limited)).toHaveValue('uncommitted');
  await expect(limited.getByText(/This preview exceeds the size limit/)).toBeInViewport({ ratio: 1 });
  await expect(limited).toContainText('Totals include all changes.');
  await expect(limited.getByText('+254', { exact: true })).toBeVisible();
  await expect(limited.getByText('-22', { exact: true })).toBeVisible();
  await expect(limited.getByText('No patch available for this selection.')).toHaveCount(6);
  await expect(limited.getByRole('region', { name: /^Diff of/ })).toHaveCount(0);
  await capture(limited, 'size-limit');
  const empty = panel(page, 'with no changes');
  await expect(scope(empty)).toHaveValue('turn-2');
  await expect(empty.getByText('No net changes in this selection.')).toBeVisible();
  await expect(empty.getByRole('article')).toHaveCount(0);
}

async function unavailable(page: Page) {
  const loading = panel(page, 'phase=loading');
  await expect(scope(loading)).toBeDisabled();
  await expect(loading.getByRole('status')).toHaveText('Loading changes...');
  await expect(loading.getByRole('button', { name: /Refreshing diff/ })).toBeDisabled();
  const absent = panel(page, 'phase=no-repository');
  await expect(scope(absent)).toBeDisabled();
  await expect(absent).toContainText('Changes are available for threads with an Anima worktree.');
  const first = panel(page, 'phase=no-turns');
  await expect(scope(first)).toBeEnabled();
  await expect(scope(first).locator('option')).toHaveText(['Changes', 'Uncommitted']);
  await expect(first).toContainText('No completed turns yet.');
  const failed = panel(page, 'phase=failed');
  await centre(failed);
  await expect(failed.getByRole('alert')).toHaveText('Checkpoint ref is unavailable for diff operation.');
  await expect(failed.getByRole('alert')).toBeInViewport({ ratio: 1 });
  await expect(failed.getByRole('button', { name: 'Refresh diff' })).toBeEnabled();
  await capture(failed, 'checkpoint-failure');
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['light', 'dark'] as const) {
    test.describe('Git checkpoint specimen in ' + theme, () => {
      test.use({ signedIn: true, reducedMotion: 'reduce', colorScheme: theme, viewport: { width: 1440, height: 1000 } });
      test.beforeEach(async ({ page }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/git');
        await expect(page.getByRole('heading', { level: 1, name: 'Code kit: Git' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(page.getByText('Asked: none', { exact: true })).toBeAttached();
        await page.evaluate(() => document.fonts.ready);
        await page.mouse.move(1, 1);
      });
      test.afterEach(({ hub, watch }) => {
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: find both sides of a collapsed edit and restore the fold on Escape', async ({ page, browserName }) => {
        const ready = panel(page, 'ready');
        await centre(ready);
        await expect(scope(ready).locator('option')).toHaveText(['Changes', 'Uncommitted', 'Turn 3', 'Turn 2', 'Turn 1']);
        await scope(ready).selectOption('turn-3');
        const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
        await findEdits(ready, tab);
        await refresh(ready, tab);
      });

      test('DS-10: distinguish incomplete, empty, loading and failed checkpoint previews', async ({ page }) => {
        await incomplete(page);
        await unavailable(page);
        await expect(page.getByText('Asked: none', { exact: true })).toBeAttached();
      });
    });
  }
}

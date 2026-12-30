import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { sampleInk } from '../../chat/draft/source-paint';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 1000 } });

const renamed = 'docs/sign-in.md';
const added = 'src/routes/sign-in/back.test.ts';
const deleted = 'src/routes/sign-in/first.ts';

function button(region: Locator, name: string) {
  return region.getByRole('button', { name, exact: true });
}

async function capture(region: Locator, name: string) {
  await region.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function greenMinusRed(node: Locator, layer: 'foreground' | 'background') {
  await expect(node).toBeInViewport({ ratio: 1 });
  const [sample] = await sampleInk(node);
  if (!sample) throw new Error('Missing visible diff sample');
  expect(sample.opacity).toBe(1);
  expect(sample[layer].alpha).toBe(255);
  const hex = sample[layer].hex;
  return parseInt(hex.slice(3, 5), 16) - parseInt(hex.slice(1, 3), 16);
}

async function checkRename(file: Locator, layout: 'single' | 'split') {
  const body = file.locator('[data-diff-type="' + layout + '"]');
  const before = body.locator('[data-line][data-line-type="change-deletion"]');
  const after = body.locator('[data-line][data-line-type="change-addition"]');
  await expect(before).toHaveText('After the sign-in the person goes to the first page.');
  await expect(after).toHaveText('After the sign-in the person goes back to the page that the link named.');
  await file.scrollIntoViewIfNeeded();
  const heading = body.locator('[data-line][data-line-type="context"]').filter({ hasText: '# Sign-in' }).first();
  const neutral = await greenMinusRed(heading, 'background');
  expect(await greenMinusRed(before, 'background')).toBeLessThan(neutral);
  expect(await greenMinusRed(after, 'background')).toBeGreaterThan(neutral);
  const counts = file.getByRole('img', { name: '1 additions, 1 deletions' });
  expect(await greenMinusRed(counts.getByText('+1', { exact: true }), 'foreground')).toBeGreaterThan(0);
  expect(await greenMinusRed(counts.getByText('-1', { exact: true }), 'foreground')).toBeLessThan(0);
}

async function selectRename(page: Page) {
  const panel = page.locator('[data-kit="diff-surface"]');
  const tree = panel.getByRole('group', { name: 'Changes files' });
  const file = panel.getByRole('region', { name: renamed, exact: true });
  await panel.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(button(file, 'Expand ' + renamed)).toHaveAttribute('aria-expanded', 'false');
  await tree.getByRole('treeitem', { name: /sign-in\.md/ }).click();
  await page.mouse.move(1, 1);
  await expect(button(file, 'Collapse ' + renamed)).toHaveAttribute('aria-expanded', 'true');
  await expect(file.getByRole('img', { name: 'Renamed' })).toBeVisible();
  await expect(file.getByText('from docs/login.md')).toBeVisible();
  await checkRename(file, 'single');
  await capture(panel, 'renamed');
  await button(file, renamed).press('Enter');
  await expect(page.getByText('Last action: open file ' + renamed, { exact: true })).toBeVisible();
  await expect(button(file, 'Collapse ' + renamed)).toHaveAttribute('aria-expanded', 'true');
  await button(panel, 'File tree').press('Enter');
  await expect(tree).toHaveCount(0);
  await button(panel, 'Split diff view').press('Enter');
  await button(panel, 'Diff line wrapping').press('Space');
  await expect(button(panel, 'Diff line wrapping')).toHaveAttribute('aria-pressed', 'true');
  await checkRename(file, 'split');
  await capture(panel, 'renamed-split');
  await button(file, 'Collapse ' + renamed).press('Enter');
  await expect(file.locator('[data-diff-type]')).toHaveCount(0);
  await expect(button(file, 'Expand ' + renamed)).toBeFocused();
}

async function inspectTurn(page: Page) {
  const panel = page.locator('[data-kit="diff-surface-folded"]');
  const addition = panel.getByRole('region', { name: added, exact: true });
  const deletion = panel.getByRole('region', { name: deleted, exact: true });
  await expect(panel.getByText(/Changes shown are incomplete. Totals include all changes./)).toBeVisible();
  await expect(button(panel, 'Refresh diff')).toHaveCount(0);
  await expect(panel.locator('[data-diff-type]')).toHaveCount(0);
  await expect(addition.getByRole('img', { name: 'Added', exact: true })).toBeVisible();
  await expect(deletion.getByRole('img', { name: 'Deleted', exact: true })).toBeVisible();
  await expect(addition.getByRole('img', { name: '8 additions, 0 deletions' })).toBeVisible();
  await expect(deletion.getByRole('img', { name: '0 additions, 3 deletions' })).toBeVisible();
  await capture(panel, 'limited-turn');
  await button(panel, 'Expand all files').press('Enter');
  await expect(panel.locator('[data-diff-type="single"]')).toHaveCount(4);
  await expect(addition.locator('[data-line-type="change-addition"][data-line]')).toHaveCount(8);
  await expect(deletion.locator('[data-line-type="change-deletion"][data-line]')).toHaveCount(3);
  await button(panel, 'Collapse all files').press('Enter');
  await expect(panel.locator('[data-diff-type]')).toHaveCount(0);
  await expect(button(panel, 'Expand all files')).toBeFocused();
  await expect(panel.getByRole('img', { name: '15 additions, 8 deletions' })).toBeVisible();
}

async function inspectStatus(page: Page) {
  const empty = page.locator('[data-kit="diff-surface-blank"]');
  const loading = page.locator('[data-kit="diff-surface-loading"]');
  await expect(empty.getByText('No net changes in this selection.')).toBeVisible();
  await expect(button(empty, 'Refresh diff')).toBeEnabled();
  const refresh = button(empty, 'Refresh diff');
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await refresh.focus();
  await page.keyboard.press('Shift+' + tab);
  await expect(refresh).not.toBeFocused();
  await page.keyboard.press(tab);
  await expect(refresh).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(refresh).toBeFocused();
  expect(await refresh.evaluate(el => el.matches(':focus-visible'))).toBe(true);
  expect(await refresh.evaluate(el => parseFloat(getComputedStyle(el).outlineWidth))).toBeGreaterThan(0);
  await expect(page.getByText(/^Last action: refresh\b/)).toBeVisible();
  await capture(empty, 'no-net-changes');
  await expect(loading.getByRole('status', { name: 'Loading commit...' })).toBeVisible();
  await expect(button(loading, 'Refreshing diff')).toBeDisabled();
  for (const panel of [empty, loading]) {
    await expect(button(panel, 'File tree')).toHaveCount(0);
    await expect(panel.getByRole('img', { name: /additions/ })).toHaveCount(0);
  }
  await capture(loading, 'loading-commit');
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['dark', 'light'] as const) {
    test.describe('Code diff specimen in ' + theme, () => {
      test.beforeEach(async ({ page }) => {
        await page.emulateMedia({ colorScheme: theme });
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/panel');
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await page.evaluate(() => document.fonts.ready);
      });

      test.afterEach(async ({ page, watch, hub }) => {
        await expect(page.locator('[data-kit^="diff-surface"]').getByRole('alert')).toHaveCount(0);
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: select a renamed file in the tree and distinguish additions and deletions in both layouts', async ({ page }) => {
        await selectRename(page);
      });

      test('DS-10: expand a truncated turn and distinguish an empty selection from a loading commit', async ({ page }) => {
        await inspectTurn(page);
        await inspectStatus(page);
      });
    });
  }
}

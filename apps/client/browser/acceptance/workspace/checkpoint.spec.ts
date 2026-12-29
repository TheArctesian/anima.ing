import { reviewSettings } from './git-settings';
import { expect, test, type Page, type Locator } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expectRestoreRows, installRestorePreview } from './restore-preview';

const longLine = 'segment/'.repeat(70);
const patch = '@@ -1 +1 @@\n-old marker\n+new code\n@@ -50 +50 @@\n-old\n+' + longLine + 'marker\n';
const file = { path: 'settings.ts', kind: 'modified', additions: 2, deletions: 2, patch, binary: false };
const changes = { files: [file], additions: 2, deletions: 2, truncated: false };

async function openChanges(page: Page, theme: string, selectedPatch = patch): Promise<Locator> {
  const workspace = { kind: 'worktree', top: '/Users/you/anima', branch: 'code/gates-limits' };
  const running = EVERY_STATE.running.map(row => row['id'] === IDS.talked ? { ...row, preview_files: true, workspace } : row);
  await installDesktopShell(page.context(), { ...EVERY_STATE, running });
  await (await installSyntheticHub(page.context())).signIn();
  await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
  await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await page.goto(`${HUB_ORIGIN}/code`);
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/u });
  if (await toggle.getAttribute('aria-pressed') === 'false') await toggle.click();
  await page.getByRole('button', { name: /Why does the gates run stop at limits/u }).first().click({ position: { x: 24, y: 12 } });
  await page.evaluate(({ changes, thread }) => {
    interface Args { action?: { call: string; thread: string; scope: { scope: string; turn?: number } } }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Args) => Promise<unknown> };
    const invoke = shell.invoke;
    let attempts = 0;
    shell.invoke = (name, args) => {
      const action = args?.action;
      if (name !== 'agent_runner_call' || action?.call !== 'workspace_changes' || action.thread !== thread) return invoke(name, args);
      const ready = { result: 'ready', turns: [1, 2], changes };
      const outcome = 'workspace_changes';
      if (action.scope.turn === 1) return Promise.resolve({ outcome, result: { ...ready, changes: { ...changes, truncated: true } } });
      if (action.scope.turn !== 2) return Promise.resolve({ outcome, result: ready });
      Reflect.set(window, '__turnRequests', ++attempts);
      if (attempts === 1) return Promise.resolve({ outcome, result: { result: 'refused', why: 'unknown_checkpoint' } });
      return new Promise(resolve => {
        window.addEventListener('release-changes', () => resolve({ outcome, result: {
          ...ready, changes: { files: [], additions: 0, deletions: 0, truncated: false },
        } }), { once: true });
      });
    };
  }, { changes: { ...changes, files: [{ ...file, patch: selectedPatch }] }, thread: IDS.talked });
  await page.getByRole('button', { name: 'Add to message', exact: true }).press('Enter');
  const menu = page.getByRole('dialog', { name: 'Add to message' });
  await menu.getByRole('button', { name: 'Diff hunk', exact: true }).press('Enter');
  const panel = page.getByRole('region', { name: 'Changes', exact: true });
  await expect(panel.getByRole('button', { name: /settings.ts/u })).toBeVisible();
  return panel;
}

async function recover(panel: Locator): Promise<void> {
  const scope = panel.getByRole('combobox', { name: 'Show changes of' });
  await scope.selectOption('turn-1');
  await expect(panel.getByText(/Changes shown are incomplete/u)).toBeVisible();
  await panel.getByRole('button', { name: /settings.ts/u }).press('Enter');
  await expect(panel.getByRole('region', { name: 'Diff of settings.ts' })).toBeVisible();
  await expect(panel.getByRole('button', { name: 'Add hunk to draft' })).toHaveCount(0);
  await scope.selectOption('turn-2');
  await expect(panel.getByRole('alert')).toContainText('An exact checkpoint for this turn is unavailable.');
  await expect(panel.getByText(/Changes shown are incomplete/u)).toHaveCount(0);
  await expect(panel.getByRole('region', { name: 'Diff of settings.ts' })).toHaveCount(0);
  await panel.page().screenshot({ path: test.info().outputPath('refused.png'), animations: 'disabled' });
  const refresh = panel.getByRole('button', { name: 'Refresh diff' });
  await refresh.press('Enter');
  await expect(panel.getByText('Loading changes...')).toBeVisible();
  await expect(scope).toBeDisabled();
  await expect(panel.getByRole('button', { name: 'Refreshing diff…' })).toBeDisabled();
  await expect(panel.getByRole('button', { name: 'Refreshing diff…' })).toBeFocused();
  await panel.page().keyboard.press('Enter');
  await panel.page().evaluate(() => window.dispatchEvent(new Event('release-changes')));
  await expect(panel.getByText('No net changes in this selection.')).toBeVisible();
  await expect(refresh).toBeFocused();
  expect(await panel.page().evaluate(() => Reflect.get(window, '__turnRequests'))).toBe(2);
  await expect(scope).toHaveValue('turn-2');
  await scope.selectOption('thread');
  await expect(panel.getByRole('button', { name: /settings.ts/u })).toBeVisible();
}

async function expectVisibleMatch(mark: Locator): Promise<void> {
  await expect(mark).toBeInViewport({ ratio: 1 });
  await expect.poll(() => mark.evaluate(node => {
    const bounds = node.getBoundingClientRect();
    return document.elementFromPoint(bounds.left + bounds.width / 2, bounds.top + bounds.height / 2) === node;
  })).toBe(true);
}

async function search(panel: Locator): Promise<void> {
  const button = panel.getByRole('button', { name: 'Find in changes' });
  await button.press('Enter');
  const field = panel.getByRole('searchbox', { name: 'Find in changes' });
  await expect(field).toBeFocused();
  await field.fill('marker');
  const mark = panel.locator('mark[data-patch-match]');
  await expect(mark).toBeInViewport({ ratio: 1 });
  await field.press('Enter');
  await expect(panel.getByRole('search')).toContainText('2/2');
  await expectVisibleMatch(mark);
  const diff = panel.getByRole('region', { name: 'Diff of settings.ts' });
  expect(await diff.evaluate(el => el.scrollLeft)).toBeGreaterThan(0);
  await panel.getByRole('button', { name: 'Enable line wrapping' }).press('Enter');
  await panel.page().screenshot({ path: test.info().outputPath('wrapped.png'), animations: 'disabled' });
  await expectVisibleMatch(mark);
  await panel.getByRole('button', { name: 'Disable line wrapping' }).press('Enter');
  await expectVisibleMatch(mark);
  await panel.page().screenshot({ path: test.info().outputPath('unwrapped.png'), animations: 'disabled' });
  await field.press('Shift+Enter');
  await expect(panel.getByRole('search')).toContainText('1/2');
  await expect(mark).toBeInViewport({ ratio: 1 });
  await field.press('Escape');
  await expect(button).toBeFocused();
  await expect(mark).toHaveCount(0);
}

for (const width of [1280, 900]) {
  test.describe(`Code changes at ${String(width)}px`, () => {
    test.use({ viewport: { width, height: width === 900 ? 600 : 800 } });
    for (const theme of ['dark', 'light']) {
      test(`recover an unavailable turn and keep the selected match visible in ${theme}`, async ({ page }) => {
        const panel = await openChanges(page, theme);
        await recover(panel);
        await search(panel);
      });
    }
  });
}

for (const [width, theme] of [[900, 'light'], [1280, 'dark']] as const) {
  test('Review Git settings before commit without granting trust in ' + theme, async ({ page }, info) => {
    await page.setViewportSize({ width, height: width === 900 ? 600 : 800 });
    const panel = await openChanges(page, theme);
    await reviewSettings(page, panel, info);
  });
}

async function obscuredEdges(control: Locator): Promise<string[]> {
  return control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    const y = box.top + box.height / 2;
    const points = { top: [x, box.top + 1], center: [x, y], bottom: [x, box.bottom - 1], left: [box.left + 1, y], right: [box.right - 1, y] } as const;
    return Object.entries(points).flatMap(([edge, point]) => {
      const hit = document.elementFromPoint(point[0], point[1]);
      return node.contains(hit) ? [] : [edge + ' under ' + (hit?.getAttribute('data-direction') ?? hit?.tagName ?? 'outside viewport')];
    });
  });
}

async function expectToolbarFits(panel: Locator): Promise<void> {
  const scope = panel.getByRole('combobox', { name: 'Show changes of' });
  await expect(scope).toHaveValue('uncommitted');
  const buttons = ['Find in changes', 'Enable line wrapping', 'Refresh diff'];
  for (const control of [scope, ...buttons.map(name => panel.getByRole('button', { name, exact: true }))]) {
    const { height, line, fits } = await control.evaluate(node => {
      const style = getComputedStyle(node);
      const line = parseFloat(style.fontSize) * parseFloat(style.getPropertyValue('--leading-normal'));
      const box = node.getBoundingClientRect();
      const range = document.createRange();
      range.selectNodeContents(node);
      const text = range.getBoundingClientRect();
      const fits = node instanceof HTMLSelectElement || (text.top >= box.top && text.bottom <= box.bottom);
      return { height: node.clientHeight, line, fits };
    });
    expect(height).toBeGreaterThanOrEqual(Math.floor(line));
    expect(fits).toBe(true);
    expect(await obscuredEdges(control)).toEqual([]);
  }
}

const distant = ['@@ -1,41 +1,41 @@', '-old top', '+new top',
  ...Array.from({ length: 40 }, (_, index) => ' line ' + String(index + 2)),
  '@@ -90 +90 @@', '-old end', '+new end', ''].join('\n');

test('Keep the file and keyboard controls visible while stepping between distant hunks', async ({ page }, info) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const panel = await openChanges(page, 'light', distant);
  await page.evaluate(() => document.documentElement.style.setProperty('--code-text-scale', '2'));
  const header = panel.getByRole('button', { name: /settings.ts/u });
  await header.press('Enter');
  const navigation = panel.getByRole('group', { name: 'Hunk navigation for settings.ts' });
  const next = navigation.getByRole('button', { name: 'Next hunk' });
  const previous = navigation.getByRole('button', { name: 'Previous hunk' });
  const diff = panel.getByRole('region', { name: 'Diff of settings.ts' });
  await expect(navigation.getByRole('status')).toHaveText('Hunk 1 of 2');
  await expect(previous).toHaveAttribute('aria-disabled', 'true');
  await expectToolbarFits(panel);
  await expect(diff.getByText('new end', { exact: true })).not.toBeInViewport();
  for (const [control, key, count, line] of [[next, 'Enter', '2', 'end'], [previous, 'Space', '1', 'top']] as const) {
    await control.press(key);
    await expect(navigation.getByRole('status')).toHaveText('Hunk ' + count + ' of 2');
    await expect(control).toBeFocused();
    await expect(control).toHaveAttribute('aria-disabled', 'true');
    await page.screenshot({ path: info.outputPath(line + '.png'), scale: 'css', animations: 'disabled' });
    for (const target of [header, previous, next]) {
      expect.soft(await obscuredEdges(target), String(await target.textContent()) + ' is unobscured').toEqual([]);
    }
    for (const [label, sign] of [['old ', '-removed'], ['new ', '+added']] as const) {
      const change = diff.getByRole('row').filter({ hasText: label + line });
      const marker = change.locator('.sign');
      await expect(marker).toHaveText(sign);
      await expect.soft(marker).toBeInViewport({ ratio: 1 });
      expect.soft(await obscuredEdges(marker), 'Visible sign on ' + label + line).toEqual([]);
    }
  }
});

test('Hunk navigation reveals line signs after Find pans to a distant column', async ({ page }, info) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const panel = await openChanges(page, 'dark');
  await panel.getByRole('button', { name: /settings.ts/u }).press('Enter');
  await panel.getByRole('button', { name: 'Find in changes' }).press('Enter');
  const field = panel.getByRole('searchbox', { name: 'Find in changes' });
  await field.fill('marker');
  await field.press('Enter');
  await expect(panel.getByRole('search')).toContainText('2/2');
  await expectVisibleMatch(panel.locator('mark[data-patch-match]'));
  const diff = panel.getByRole('region', { name: 'Diff of settings.ts' });
  const offset = () => diff.evaluate(el => el.scrollLeft);
  const marker = diff.locator('tr.added .sign').last();
  await expect.poll(offset).toBeGreaterThan(0);
  await expect(marker).not.toBeInViewport();
  const next = panel.getByRole('button', { name: 'Next hunk' });
  await next.press('Enter');
  await expect(next).toBeFocused();
  await expect(panel.getByText('Hunk 2 of 2')).toBeVisible();
  await page.screenshot({ path: info.outputPath('after-find.png'), scale: 'css', animations: 'disabled' });
  expect(await offset()).toBe(0);
  await expect(marker).toHaveText('+added');
  await expect(marker).toBeInViewport({ ratio: 1 });
  expect(await obscuredEdges(marker)).toEqual([]);
  await field.press('Shift+Enter');
  await expect(panel.getByRole('search')).toContainText('1/2');
  await expectVisibleMatch(panel.locator('mark[data-patch-match]'));
});

test('Reopening a collapsed file restarts keyboard navigation at the first visible hunk', async ({ page }, info) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const panel = await openChanges(page, 'light', distant);
  const header = panel.getByRole('button', { name: /settings.ts/u });
  const navigation = panel.getByRole('group', { name: 'Hunk navigation for settings.ts' });
  const next = navigation.getByRole('button', { name: 'Next hunk' });
  const diff = panel.getByRole('region', { name: 'Diff of settings.ts' });
  await header.press('Enter');
  await next.press('Enter');
  await expect(navigation.getByRole('status')).toHaveText('Hunk 2 of 2');
  await expect(diff.getByText('new end', { exact: true })).toBeInViewport();
  await header.press('Space');
  await expect(diff).toBeHidden();
  await expect(header).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(header).toBeFocused();
  await expect(diff.getByText('new top', { exact: true })).toBeInViewport();
  await expect(diff.getByText('new end', { exact: true })).not.toBeInViewport();
  await page.screenshot({ path: info.outputPath('reopened.png'), scale: 'css', animations: 'disabled' });
  expect(await navigation.getByRole('status').textContent()).toBe('Hunk 1 of 2');
  await expect(navigation.getByRole('button', { name: 'Previous hunk' })).toHaveAttribute('aria-disabled', 'true');
  await expect(next).toHaveAttribute('aria-disabled', 'false');
  await next.press('Space');
  await expect(next).toBeFocused();
  await expect(diff.getByText('new end', { exact: true })).toBeInViewport();
});

for (const theme of ['dark', 'light']) {
  test('TC7: inspect a checkpoint restore diff by keyboard without applying it in ' + theme, async ({ page }, info) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    const panel = await openChanges(page, theme);
    const requests = await installRestorePreview(page);
    await panel.getByRole('combobox', { name: 'Show changes of' }).selectOption('turn-1');
    const opener = panel.getByRole('button', { name: 'Preview file restore' });
    await opener.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Restore files', exact: true });
    await expect(dialog.getByRole('button', { name: 'Restore these files' })).toBeEnabled();
    await dialog.locator('summary').filter({ hasText: 'settings.ts' }).press('Enter');
    const diff = dialog.getByRole('region', { name: 'Diff of settings.ts' });
    await page.keyboard.press('Tab');
    await expect(diff).toBeFocused();
    await expectRestoreRows(diff);
    await page.screenshot({ path: info.outputPath('restore-preview.png'), animations: 'disabled' });
    expect(await diff.evaluate(el => el.scrollLeft)).toBe(0);
    await page.keyboard.press('ArrowRight');
    await expect.poll(() => diff.evaluate(el => el.scrollLeft)).toBeGreaterThan(0);
    await expect(diff).toBeFocused();
    await page.screenshot({ path: info.outputPath('restore-panned.png'), animations: 'disabled' });
    await page.keyboard.press('ArrowLeft');
    await expect.poll(() => diff.evaluate(el => el.scrollLeft)).toBe(0);
    await expect(diff).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);
    await expect(opener).toBeFocused();
    expect(await requests()).toEqual([
      { call: 'git_v2', git: 'restore_files', thread: IDS.talked, repository: 'anima', restore: 'preview', turn: 1 },
    ]);
  });
}

import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

// TerminalScenes draws static output. Actions update the specimen's local group or its last-action label.
test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 1000 } });

function scene(page: Page, name: string) {
  return page.locator('[data-kit="' + name + '"]');
}

function button(region: Locator, name: string) {
  return region.getByRole('button', { name, exact: true });
}

function action(page: Page, words: string) {
  return page.getByText('Last action: ' + words, { exact: true });
}

// The empty-state button passes its click directly to the specimen's action reporter.
// The toolbar calls onnew() without the event, so its action remains an exact string.
async function expectEmptyAction(page: Page, name: 'new terminal' | 'new terminal tab') {
  const report = page.locator('p[aria-live="polite"]').filter({ hasText: /^Last action:/ });
  const prefix = 'Last action: ' + name + ' ';
  await expect(report).toBeVisible();
  await expect(report).toHaveText(new RegExp('^' + prefix + '\\{.*\\}$'));
  const payload: unknown = JSON.parse((await report.innerText()).slice(prefix.length));
  expect(payload).toEqual(expect.any(Object));
}

async function capture(region: Locator, name: string) {
  await region.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function expectReadable(text: Locator) {
  await expect(text).toBeInViewport({ ratio: 1 });
  await expect.poll(() => text.evaluate(node => {
    const range = document.createRange();
    range.selectNodeContents(node);
    const lines = Array.from(range.getClientRects()).filter(rect => rect.width > 0);
    return lines.length > 0 && lines.every(rect => {
      const y = rect.top + rect.height / 2;
      return [rect.left + 1, rect.left + rect.width / 2, rect.right - 1].every(x =>
        node.contains(document.elementFromPoint(x, y)));
    });
  })).toBe(true);
}

async function captureTip(region: Locator, name: string, words: string) {
  const tip = region.getByRole('tooltip').filter({ hasText: words });
  // The previous tooltip stays inert in the DOM until its exit transition ends.
  await expect(tip).toHaveCount(1);
  await expect(tip).not.toHaveAttribute('inert', '');
  await expect(tip).toHaveText(words);
  await expectReadable(tip);
  // Fixed tips can extend beyond their specimen. Preserve the actual viewport.
  await region.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function advance(target: Locator) {
  const macWebKit = test.info().project.name === 'webkit' && process.platform === 'darwin';
  await target.page().keyboard.press(macWebKit ? 'Alt+Tab' : 'Tab');
  await expect(target).toBeFocused();
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect(target).toHaveCSS('outline-style', 'solid');
}

async function layout(panel: Locator, direction: 'horizontal' | 'vertical', count: number) {
  const panes = panel.locator('[data-terminal]');
  await expect(panes).toHaveCount(count);
  await expect(panel.getByRole('list', { name: 'Terminals' }).getByRole('listitem')).toHaveCount(count);
  await expect(panel.getByText(direction === 'horizontal' ? 'Side by side' : 'Stacked', { exact: true })).toBeVisible();
  await expect.poll(() => panes.evaluateAll((nodes, axis) => {
    const rects = nodes.map(node => node.getBoundingClientRect());
    return rects.every((rect, i) => {
      if (!rect.width || !rect.height) return false;
      const prev = rects[i - 1];
      if (!prev) return true;
      return axis === 'horizontal'
        ? rect.top === prev.top && Math.abs(rect.left - prev.right) < 1
        : rect.left === prev.left && Math.abs(rect.top - prev.bottom) < 1;
    });
  }, direction)).toBe(true);
}

async function splitAndClose(page: Page) {
  const live = scene(page, 'terminal-live');
  const toolbar = live.getByRole('toolbar', { name: 'Terminal actions' });
  const horizontal = button(toolbar, 'Split Terminal Horizontally (⌘D)');
  const vertical = button(toolbar, 'Split Terminal Vertically (⇧⌘D)');
  const close = button(toolbar, 'Close Terminal (⌘W)');
  const first = button(live, 'zsh 1');
  const second = button(live, 'zsh 2');
  await live.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(live.locator('pre')).toContainText('14 pass');
  await horizontal.focus();
  await advance(vertical);
  await page.keyboard.press('Enter');
  await layout(live, 'vertical', 2);
  await expect(second).toHaveAttribute('aria-current', 'true');
  await expect(live.locator('[data-terminal="2"]')).toContainText('█');
  await close.focus();
  await advance(first);
  await page.keyboard.press('Space');
  await expect(first).toHaveAttribute('aria-current', 'true');
  await expect(live.locator('[data-terminal="1"]')).toContainText('█');
  await expect(live.locator('[data-terminal="2"]')).not.toContainText('█');
  await advance(button(live, 'Close zsh 1 (⌘W)'));
  await captureTip(live, 'active-row', 'Close zsh 1 (⌘W)');
  await page.keyboard.press('Enter');
  await expect(action(page, 'close Close terminal "zsh 1"?')).toBeVisible();
  await expect(live.getByRole('list')).toHaveCount(0);
  await expect(live.locator('[data-terminal="2"]')).toContainText('█');
  await horizontal.press('Enter');
  await layout(live, 'horizontal', 2);
  await expect(button(live, 'zsh 3')).toHaveAttribute('aria-current', 'true');
  await live.locator('[data-terminal="2"]').click();
  await expect(second).toHaveAttribute('aria-current', 'true');
  await capture(live, 'horizontal');
  await close.press('Enter');
  await expect(action(page, 'close Close terminal "zsh 2"?')).toBeVisible();
  await expect(live.locator('[data-terminal="3"]')).toContainText('█');
  await close.press('Enter');
  await expect(action(page, 'close Close terminal "zsh 3"?')).toBeVisible();
  await expect(live.getByText('No terminal sessions for this thread yet.')).toBeVisible();
  await expect(toolbar).toHaveCount(0);
  await button(live, 'New Terminal (⌘N)').press('Enter');
  await expectEmptyAction(page, 'new terminal tab');
  await capture(live, 'closed-group');
}

async function limits(page: Page) {
  const side = scene(page, 'terminal-side');
  const stacked = scene(page, 'terminal-stacked');
  const locked = scene(page, 'terminal-locked');
  const empty = scene(page, 'terminal-empty');
  await layout(side, 'horizontal', 2);
  await button(side, 'zsh 1').press('Enter');
  await expect(action(page, 'activate 1')).toBeVisible();
  await layout(stacked, 'vertical', 4);
  await stacked.evaluate(node => node.scrollIntoView({ block: 'center' }));
  const full = button(stacked, 'Split Terminal Horizontally (max 4 per group)');
  await expect(full).toBeDisabled();
  await full.focus();
  await page.keyboard.press('Enter');
  const vertical = button(stacked, 'Split Terminal Vertically (max 4 per group)');
  await advance(vertical);
  await expect(vertical).toBeDisabled();
  await page.keyboard.press('Space');
  await expect(action(page, 'activate 1')).toBeVisible();
  await captureTip(stacked, 'limit', 'Split Terminal Vertically (max 4 per group)');
  await advance(button(stacked, 'New Terminal (⌘N)'));
  await page.keyboard.press('Enter');
  await expect(action(page, 'new')).toBeVisible();

  await advance(button(stacked, 'Close Terminal (⌘W)'));
  await page.keyboard.press('Enter');
  await expect(action(page, 'close 4')).toBeVisible();
  await expect(locked.locator('pre')).toHaveText('Unable to start the terminal. Close and reopen the terminal to retry.');
  const disabled = locked.getByRole('button', { name: /: You do not have permission to operate terminals here\.$/ });
  await expect(disabled).toHaveCount(4);
  await locked.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await disabled.first().focus();
  for (let index = 0; index < 4; index++) {
    const control = disabled.nth(index);
    if (index > 0) await advance(control);
    await expect(control).toBeDisabled();
    await page.keyboard.press('Enter');
    await expect(action(page, 'close 4')).toBeVisible();
  }
  await expectReadable(locked.locator('pre'));
  await captureTip(locked, 'permission-denied', 'You do not have permission to operate terminals here.');
  await expect(empty.getByText('No terminal sessions for this thread yet.')).toBeVisible();
  await advance(button(empty, 'New Terminal (⌘N)'));
  await page.keyboard.press('Space');
  await expectEmptyAction(page, 'new terminal');
  await capture(empty, 'empty');
}

async function trees(page: Page) {
  const project = scene(page, 'tree-project');
  const changes = scene(page, 'tree-changes');
  const closed = scene(page, 'tree-closed');
  await expect(page.locator('[data-kit-tree]')).toHaveAttribute('data-kit-tree', 'drawn');
  await project.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(project.getByRole('treeitem', { name: /back\.ts/ })).toBeVisible();
  await expect(project.getByRole('treeitem', { name: /first\.ts/ })).toHaveCount(0);
  await changes.getByRole('treeitem', { name: /first\.ts/ }).click();
  await expect(action(page, 'pick src/routes/sign-in/first.ts')).toBeVisible();
  await capture(changes, 'changed-files');
  const docs = closed.getByRole('treeitem', { name: /docs/ });
  const file = closed.getByRole('treeitem', { name: /sign-in\.md/ });
  await expect(docs).toHaveAttribute('aria-expanded', 'false');
  await expect(file).toHaveCount(0);
  await docs.click();
  await expect(docs).toHaveAttribute('aria-expanded', 'true');
  await file.click();
  await expect(action(page, 'pick docs/sign-in.md')).toBeVisible();
  await capture(closed, 'folder-open');
  await docs.click();
  await expect(file).toHaveCount(0);
  await expect(action(page, 'pick docs/sign-in.md')).toBeVisible();
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['dark', 'light'] as const) {
    test.describe('Code terminal and tree specimen in ' + theme, () => {
      test.beforeEach(async ({ page }) => {
        await page.emulateMedia({ colorScheme: theme });
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/panel');
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(scene(page, 'terminal-live')).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
      });

      test.afterEach(async ({ page, watch, hub }) => {
        expect(new URL(page.url()).pathname).toBe('/code-kit/panel');
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: split, activate and close terminals down to an empty group', async ({ page }) => {
        await splitAndClose(page);
      });

      test('DS-10: traverse disabled terminal actions at capacity and without permission', async ({ page }) => {
        await limits(page);
      });

      test('DS-10: select a deleted file and expand a closed project folder', async ({ page }) => {
        await trees(page);
      });
    });
  }
}

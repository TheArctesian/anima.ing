import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

test.use({ viewport: { width: 1440, height: 960 }, reducedMotion: 'reduce' });

async function openThread(page: Page, theme: string) {
  const workspace = { kind: 'worktree', top: '/Users/you/anima', branch: 'main' };
  const running = EVERY_STATE.running.map(row => row['id'] === IDS.talked ? { ...row, preview_files: true, workspace } : row);
  await installDesktopShell(page.context(), { ...EVERY_STATE, running });
  await (await installSyntheticHub(page.context())).signIn();
  await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
  await page.goto(HUB_ORIGIN + '/code');
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/u });
  if (await toggle.getAttribute('aria-pressed') === 'false') await toggle.click();
  await page.getByRole('button', { name: /Why does the gates run stop at limits/u }).first().click({ position: { x: 24, y: 12 } });
}

async function installReview(page: Page) {
  await page.evaluate(thread => {
    interface Action { call: string; thread: string; git?: string; repository?: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (name: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const requests: Action[] = [];
    Reflect.set(window, 'commitReviewRequests', requests);
    const common = { kind: 'modified', binary: false, additions: 1, deletions: 1 };
    const files = [
      { ...common, path: 'limits.ts', patch: '@@ -1 +1 @@\n-const limit = 3;\n+const limit = 5;\n' },
      { ...common, path: 'local.txt', patch: '@@ -1 +1 @@\n-old note\n+private note\n' },
    ];
    const changes = { files, additions: 2, deletions: 2, truncated: false };
    shell.invoke = (name, args) => {
      const action = args?.action;
      if (name !== 'agent_runner_call' || !action) return invoke(name, args);
      if (action.call === 'workspace_changes' && action.thread === thread) {
        return Promise.resolve({ outcome: 'workspace_changes', result: { result: 'ready', turns: [], changes } });
      }
      if (action.call !== 'git_v2') return invoke(name, args);
      requests.push(action);
      if (action.git === 'status') return Promise.resolve({ outcome: 'git', result: 'status', branch: 'main', is_default_branch: true });
      if (action.git === 'review_commit') return Promise.resolve({ outcome: 'git', result: 'changes', ...changes, snapshot: 'a'.repeat(40) });
      return Promise.reject(new Error('Unexpected Git write during review'));
    };
  }, IDS.talked);
  return () => page.evaluate(() => Reflect.get(window, 'commitReviewRequests') as unknown[]);
}

async function highlighted(diff: Locator) {
  for (const change of ['removed', 'added']) {
    const code = diff.locator('tr.' + change + ' td.text');
    await expect.poll(() => code.evaluate(cell => {
      const tokens = Array.from(cell.querySelectorAll('span'));
      return tokens.map(token => token.textContent).join('') === cell.textContent &&
        new Set(tokens.map(token => getComputedStyle(token).color)).size >= 2;
    })).toBe(true);
  }
}

async function solidDialog(dialog: Locator) {
  await expect(dialog).toHaveCSS('opacity', '1');
  const layer = dialog.locator(':scope > .glass-layer[data-solid]');
  await expect(layer).toHaveCSS('opacity', '1');
  await expect.poll(() => layer.evaluate(node => {
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.backgroundColor = 'var(--surface-overlay)';
    node.append(probe);
    const expected = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return getComputedStyle(node).backgroundColor === expected;
  })).toBe(true);
}

async function inspectChanges(page: Page) {
  await page.getByRole('button', { name: 'Add to message', exact: true }).press('Enter');
  await page.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'Diff hunk' }).press('Enter');
  const tabs = page.getByRole('tablist', { name: 'Workspace panel' });
  await expect(tabs.getByRole('tab', { name: 'Changes', selected: true })).toBeVisible();
  const panel = page.getByRole('region', { name: 'Changes', exact: true });
  const file = panel.getByRole('button', { name: /limits\.ts/u });
  await expect(file).toHaveAccessibleName(/1 added\s*1 removed/u);
  await expect(file.locator('svg[aria-hidden="true"]')).toBeVisible();
  const opener = panel.getByRole('button', { name: 'Review for commit' });
  await panel.getByRole('button', { name: 'Refresh diff' }).focus();
  const option = process.platform === 'darwin' && page.context().browser()?.browserType().name() === 'webkit';
  const tab = option ? 'Alt+Tab' : 'Tab';
  await page.keyboard.press(tab);
  await expect(opener).toBeFocused();
  await page.keyboard.press(tab);
  await expect(file).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(file).toHaveAttribute('aria-expanded', 'true');
  const diff = panel.getByRole('region', { name: 'Diff of limits.ts' });
  await expect(diff).toContainText('const limit = 3;');
  await expect(diff).toContainText('const limit = 5;');
  await highlighted(diff);
  await expect(file).toBeFocused();
  await expect(file).toHaveCSS('outline-style', 'solid');
  await expect(file).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('changes.png'), animations: 'disabled' });
  await page.keyboard.press('Shift+' + tab);
  await expect(opener).toBeFocused();
  await page.keyboard.press('Enter');
  return opener;
}

async function chooseFiles(dialog: Locator, branch: Locator) {
  const keyboard = dialog.page().keyboard;
  await expect(dialog.getByRole('button', { name: 'Edit', exact: true })).toBeFocused();
  await keyboard.press('Enter');
  const all = dialog.getByRole('checkbox', { name: 'All', exact: true });
  await keyboard.press('Shift+Tab');
  await expect(all).toBeFocused();
  await keyboard.press('Space');
  await expect(dialog.getByText('(0 of 2)')).toBeVisible();
  const message = dialog.getByRole('textbox', { name: 'Commit message' });
  await message.fill('Raise the request limit');
  await expect(branch).toBeDisabled();
  const include = dialog.getByRole('checkbox', { name: 'Include limits.ts' });
  await include.press('Space');
  await expect(include).toBeChecked();
  await expect(all).toBeChecked({ indeterminate: true });
  await expect(dialog.getByText('(1 of 2)')).toBeVisible();
  const files = dialog.getByRole('list', { name: 'Files to commit' });
  await expect(files.getByRole('listitem').filter({ hasText: 'local.txt' })).toContainText('Excluded');
  await expect(dialog.getByRole('checkbox', { name: 'Include local.txt' })).not.toBeChecked();
  await expect(branch).toBeEnabled();
}

for (const theme of ['dark', 'light']) {
  test('Review selected files on the default branch and cancel without writing in ' + theme, async ({ page }, info) => {
    await openThread(page, theme);
    const requests = await installReview(page);
    const opener = await inspectChanges(page);
    const dialog = page.getByRole('dialog', { name: 'Commit changes' });
    await expect(dialog.getByText('main', { exact: true })).toBeVisible();
    await expect(dialog.getByText('This is the default branch. Commit on a new branch.')).toBeVisible();
    await expect(dialog.getByRole('button', { name: 'Commit', exact: true })).toHaveCount(0);
    const branch = dialog.getByRole('button', { name: 'Commit on new branch' });
    await expect(branch).toBeDisabled();
    await solidDialog(dialog);
    await chooseFiles(dialog, branch);
    await page.screenshot({ path: info.outputPath('selection.png'), animations: 'disabled' });
    await branch.press('Enter');
    const name = dialog.getByRole('textbox', { name: 'New branch' });
    await expect(name).toBeVisible();
    await name.fill('   ');
    await expect(branch).toBeDisabled();
    await name.fill('feature/limits');
    await expect(branch).toBeEnabled();
    await expect(dialog.getByRole('textbox', { name: 'Commit message' })).toHaveValue('Raise the request limit');
    await page.keyboard.press('Tab');
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await solidDialog(dialog);
    await page.screenshot({ path: info.outputPath('branch.png'), animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(opener).toBeFocused();
    const target = { call: 'git_v2', thread: IDS.talked, repository: 'anima' };
    expect(await requests()).toEqual([{ ...target, git: 'status' }, { ...target, git: 'review_commit' }]);
  });
}

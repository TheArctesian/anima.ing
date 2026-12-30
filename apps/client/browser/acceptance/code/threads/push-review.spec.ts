import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ON_TITLE } from '../../../gallery/code-shell/draft';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });

const branch = 'feature/request-limit';
const url = 'https://example.invalid/team/anima.git';
const commit = 'abcd1234'.repeat(5);

async function openDetails(page: Page, theme: string) {
  const workspace = { kind: 'worktree', top: '/Users/you/anima', branch };
  const running = EVERY_STATE.running.map(row => row['id'] === IDS.talked
    ? { ...row, workspace, local_terminal_capable: true } : row);
  await installDesktopShell(page.context(), { ...EVERY_STATE, running });
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.goto('/code');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  await inbox.getByRole('button', { name: /Why does the gates run stop at limits/u }).first().click(ON_TITLE);
  await page.mouse.move(1, 1);
  const card = page.getByRole('complementary', { name: 'Thread details' });
  const workspaceSection = card.getByRole('region', { name: 'Workspace', exact: true });
  await expect(workspaceSection.getByRole('img', { name: 'Run context: anima' })).toBeVisible();
  const version = card.getByRole('region', { name: 'Version Control' });
  const current = version.getByRole('button', { name: 'Branch: ' + branch, exact: true });
  await expect(current).toBeVisible();
  await expect(current).toBeDisabled();
  await expect(current).toHaveAttribute('aria-expanded', 'false');
  return version;
}

// Wrap after mount so the automatic remote status read is separate from the user's two reviews.
async function previewOnly(page: Page) {
  await page.evaluate(destination => {
    interface Action { call: string; git: string; thread: string; repository: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (name: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const calls: Action[] = [];
    Reflect.set(window, 'pushReviewCalls', calls);
    let attempts = 0;
    shell.invoke = (name, args) => {
      const action = args?.action;
      if (name !== 'agent_runner_call' || action?.call !== 'git_v2') return invoke(name, args);
      calls.push(action);
      if (action.git === 'status') {
        return Promise.resolve({ outcome: 'git', result: 'status', branch: destination.branch, is_default_branch: false });
      }
      if (action.git !== 'preview_push') return Promise.reject(new Error('Only push previews are allowed'));
      attempts += 1;
      if (attempts === 1) {
        return new Promise(resolve => {
          window.addEventListener('refuse-preview', () => {
            resolve({ outcome: 'git', result: 'refused', why: { refusal: 'no_remote' } });
          }, { once: true });
        });
      }
      return Promise.resolve({
        outcome: 'git', result: 'push_preview', review: '25500000-0000-4000-8000-000000000001', remote: 'origin', ...destination,
      });
    };
  }, { branch, url, commit });
  return () => page.evaluate(() => Reflect.get(window, 'pushReviewCalls') as unknown[]);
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

async function ring(control: Locator) {
  await expect(control).toBeFocused();
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect(control).not.toHaveCSS('outline-width', '0px');
}

for (const theme of ['dark', 'light']) {
  test('Thread details recover a refused push preview without sending in ' + theme, async ({ page, browserName, watch }, info) => {
    const version = await openDetails(page, theme);
    const calls = await previewOnly(page);
    const target = { call: 'git_v2', thread: IDS.talked, repository: 'anima' };
    const reads = [{ ...target, git: 'status' }, { ...target, git: 'preview_push' }];
    const review = version.getByRole('button', { name: 'Review push', exact: true });
    const dialog = page.getByRole('dialog', { name: 'Review push' });
    await version.getByRole('button', { name: 'Check remote branch' }).focus();
    await page.keyboard.press(browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await ring(review);
    await page.keyboard.press('Enter');
    await expect.poll(calls).toEqual(reads);
    await expect(review).toHaveAttribute('aria-busy', 'true');
    await expect(review).toBeDisabled();
    await page.keyboard.press('Enter');
    await page.evaluate(() => window.dispatchEvent(new Event('refuse-preview')));
    const warning = version.getByRole('alert');
    await expect(warning).toHaveText('Add an "origin" remote before pushing.');
    await expect(warning).toBeInViewport({ ratio: 1 });
    await expect(dialog).toBeHidden();
    await expect(review).toBeEnabled();
    await ring(review);
    expect(await calls()).toEqual(reads);
    await page.screenshot({ path: info.outputPath('no-remote.png'), animations: 'disabled', scale: 'css' });

    await page.keyboard.press('Enter');
    await solidDialog(dialog);
    await expect(dialog.getByText(url, { exact: true })).toBeVisible();
    await expect(dialog.getByText(branch, { exact: true })).toBeVisible();
    await expect(dialog.getByText(commit, { exact: true })).toBeInViewport({ ratio: 1 });
    await expect(dialog.getByText('Git LFS transfers are not verified by Anima.')).toBeVisible();
    const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
    const push = dialog.getByRole('button', { name: 'Push reviewed commit' });
    await expect(push).not.toBeFocused();
    await expect(cancel).toBeEnabled();
    await ring(cancel);
    await page.keyboard.press('Tab');
    await ring(push);
    await page.keyboard.press('Shift+Tab');
    await ring(cancel);
    await page.screenshot({ path: info.outputPath('review-destination.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(warning).toHaveCount(0);
    await ring(review);
    expect(await calls()).toEqual([...reads, ...reads]);
    expect(watch.pageErrors).toEqual([]);
  });
}

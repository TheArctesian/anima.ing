import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../../synthetic/access';

const thread = '0190b000-0000-7000-8000-000000000045';
const title = 'Review release branch';
const run = { id: thread, title, program: 'codex', folder: '/work/release', state: 'idle', mode: 'ask',
  local_terminal_capable: true, workspace: { kind: 'worktree', top: '/work/release', branch: 'code/release' },
  started: '2026-10-01T12:00:00.000Z', open: [] };

async function intercept(page: Page) {
  await page.evaluate(() => {
    interface Action { call: string; thread: string; repository: string; git: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (name: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const requests: string[] = [];
    Reflect.set(window, 'remoteReads', requests);
    const remote = { branch: 'release', remote: 'origin', url: 'https://example.invalid/project',
      local: 'a'.repeat(40), commit: 'b'.repeat(40), asked_at: 1790812800, failed: false, from_anima: false };
    let checks = 0;
    shell.invoke = (name, args) => {
      const action = args?.action;
      if (name !== 'agent_runner_call' || action?.call !== 'git_v2') return invoke(name, args);
      requests.push([action.git, action.repository, action.thread].join('/'));
      if (action.git === 'status' && action.repository === 'second') {
        return Promise.resolve({ outcome: 'git', result: 'status', is_default_branch: false,
          remote_check: { ...remote, branch: 'second', commit: 'd'.repeat(40) } });
      }
      if (action.git === 'status') return new Promise(resolve => {
        window.addEventListener('finish-status', () => resolve({
          outcome: 'git', result: 'status', is_default_branch: false,
          remote_check: { ...remote, branch: 'obsolete', commit: 'c'.repeat(40), asked_at: 1790800000 },
        }), { once: true });
      });
      if (action.git !== 'ask_remote') throw new Error('Unexpected Git action');
      checks++;
      if (checks === 2) return Promise.resolve({ outcome: 'git', result: 'refused', why: { refusal: 'remote_check_busy' } });
      const answer = { ...remote, outcome: 'git', result: 'remote_checked', asked_at: remote.asked_at + checks };
      if (checks > 1) return Promise.resolve({ ...answer, commit: remote.local });
      return new Promise(resolve => {
        window.addEventListener('finish-check', () => resolve(answer), { once: true });
      });
    };
  });
  return () => page.evaluate(() => Reflect.get(window, 'remoteReads') as string[]);
}

for (const [width, theme] of [[1440, 'dark'], [390, 'light']] as const) {
  test.describe('Remote branch at ' + String(width), () => {
    test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: width === 390, viewport: { width, height: 820 } });
    test('retain the latest observation and recover from a busy remote', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, {
        rows: [], threads: {}, running: [run], listings: [{ thread, title, started_by_anima: true, pinned: true }], updates: [],
      });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto(HUB_ORIGIN + '/code');
      const list = page.getByRole('button', { name: /Toggle the thread list/ });
      await expect(list).toBeVisible();
      const reads = await intercept(page);
      if (await list.getAttribute('aria-pressed') === 'false') await list.click();
      await page.getByRole('button', { name: /^Codex Pinned\. Review release branch/ }).press('Enter');
      const toggle = page.getByRole('button', { name: 'Toggle thread details' });
      await expect(toggle).toBeVisible();
      await expect(toggle).toHaveAttribute('aria-pressed', width === 390 ? 'false' : 'true');
      if (width === 390) {
        expect(await reads()).toEqual([]);
        await toggle.tap();
      }
      const details = page.getByRole('complementary', { name: 'Thread details' });
      const button = details.getByRole('button', { name: 'Check remote branch' });
      const activate = () => width === 390 ? button.tap() : button.press('Enter');
      const initial = 'status/release/' + thread;
      const check = 'ask_remote/release/' + thread;
      await expect.poll(reads).toEqual([initial]);
      await activate();
      await expect(details.getByRole('button', { name: /Checking remote branch/ })).toHaveAttribute('aria-busy', 'true');
      await page.evaluate(() => window.dispatchEvent(new Event('finish-check')));
      const report = details.getByRole('status').filter({ hasText: 'origin · release' });
      await expect(report).toContainText('bbbbbbbbbbbb');
      await page.evaluate(() => window.dispatchEvent(new Event('finish-status')));
      await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
      await expect(report.locator('time')).toHaveAttribute('datetime', new Date(1790812801000).toISOString());
      await expect(report).toContainText('bbbbbbbbbbbb');
      await page.screenshot({ path: info.outputPath('remote.png'), scale: 'css' });
      await activate();
      await expect(details.getByRole('alert')).toContainText('Try again in a minute');
      await expect(report).toHaveCount(0);
      await page.screenshot({ path: info.outputPath('busy.png'), scale: 'css' });
      await activate();
      await expect(report).toContainText('Local commit matches');
      await expect(details.getByRole('alert')).toHaveCount(0);
      expect(await reads()).toEqual([initial, check, check, check]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('Switching worktrees during a remote check', () => {
  test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 820 } });
  test('ignore the first worktree after opening another thread', async ({ page, context, watch }, info) => {
    const other = { ...run, id: '0190b000-0000-7000-8000-000000000046', title: 'Second workspace', folder: '/work/second',
      workspace: { kind: 'worktree', top: '/work/second', branch: 'second' } };
    const running = [run, other];
    await installDesktopShell(context, {
      rows: [], threads: {}, running, updates: [],
      listings: running.map(item => ({ thread: item.id, title: item.title, pinned: true, started_by_anima: true })),
    });
    await page.goto(HUB_ORIGIN + '/code');
    const first = page.getByRole('button', { name: /^Codex Pinned\. Review release branch/ });
    await expect(first).toBeVisible();
    const reads = await intercept(page);
    await first.press('Enter');
    await page.getByRole('button', { name: 'Check remote branch' }).press('Enter');
    await expect.poll(reads).toEqual(['status/release/' + thread, 'ask_remote/release/' + thread]);
    await page.getByRole('button', { name: /^Codex Pinned\. Second workspace/ }).press('Enter');
    const panel = page.getByRole('complementary', { name: 'Thread details' });
    await expect(panel).toContainText('origin · second');
    await page.evaluate(async () => {
      window.dispatchEvent(new Event('finish-status'));
      window.dispatchEvent(new Event('finish-check'));
      await new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
    });
    await expect(panel).toContainText('dddddddddddd');
    await expect(panel).not.toContainText('origin · release');
    await expect(panel.getByRole('button', { name: 'Check remote branch' })).toBeEnabled();
    await panel.screenshot({ path: info.outputPath('second.png'), scale: 'css' });
    expect(watch.pageErrors).toEqual([]);
  });
});

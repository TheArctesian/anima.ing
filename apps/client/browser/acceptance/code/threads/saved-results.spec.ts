import type { Locator, Page } from '@playwright/test';
import { test, expect } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../../synthetic/access';

const thread = '0190b000-0000-7000-8000-000000000045';
const title = 'Review command results';
const run = { id: thread, title, program: 'codex', folder: '/work/release', state: 'idle', mode: 'ask',
  workspace: { kind: 'worktree', top: '/work/release', branch: 'code/release' }, started: '2026-10-01T12:00:00.000Z', open: [] };

type Outcome = 'unsupported' | 'empty' | 'recover';

async function watchRunner(page: Page, outcome: Outcome) {
  await page.evaluate(({ outcome, thread }) => {
    interface Action { call: string; thread?: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const reads: string[] = [];
    Reflect.set(window, '__resultReads', reads);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || !action) return invoke(command, args);
      if (action.call === 'version') return Promise.resolve({ outcome: 'version', version: 'fixture', execution_receipts: outcome !== 'unsupported' });
      if (action.call !== 'execution_receipts') return invoke(command, args);
      reads.push(action.thread ?? '');
      const receipts = ['effects_unconfirmed', 'reported_failure', 'reported_success'].map((result, index) => ({ turn: 1, attempt: index + 1, result }));
      if (outcome === 'empty') return Promise.resolve({ outcome: 'execution_receipts', thread, receipts: [] });
      if (reads.length === 1) return new Promise(resolve => {
        window.addEventListener('finish-read', () => resolve({ outcome: 'execution_receipts', thread: 'other-thread', receipts }), { once: true });
      });
      return Promise.resolve({ outcome: 'execution_receipts', thread, receipts });
    };
  }, { outcome, thread });
  return () => page.evaluate(() => Reflect.get(window, '__resultReads') as string[]);
}

async function activate(control: Locator, touch: boolean) {
  if (touch) await control.tap();
  else await control.press('Enter');
}

async function openResults(page: Page, width: number, outcome: Outcome) {
  const touch = width < 600;
  await installDesktopShell(page.context(), {
    rows: [], threads: {}, running: [run], listings: [{ thread, title, started_by_anima: true, pinned: true }], updates: [],
  });
  await page.goto(HUB_ORIGIN + '/code');
  const threads = page.getByRole('button', { name: /Toggle the thread list/ });
  await expect(threads).toBeVisible();
  if (await threads.getAttribute('aria-pressed') === 'false') await activate(threads, touch);
  await activate(page.getByRole('button', { name: /^Codex Pinned\. Review command results/ }), touch);
  const toggle = page.getByRole('button', { name: 'Toggle thread details' });
  await expect(toggle).toHaveAttribute('aria-pressed', width >= 1440 ? 'true' : 'false');
  const breadcrumb = page.getByRole('navigation', { name: 'Thread breadcrumb' });
  await expect(breadcrumb).toBeInViewport();
  await expect(toggle).toBeInViewport({ ratio: 0.99 });
  await expect.poll(() => toggle.evaluate(el => {
    const box = el.getBoundingClientRect();
    return el.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
  })).toBe(true);
  if (width < 1440) await activate(toggle, touch);
  const section = page.getByRole('region', { name: 'Run history' });
  const summary = section.getByText('Saved command results', { exact: true });
  await expect(summary).toBeVisible();
  await summary.scrollIntoViewIfNeeded();
  await expect(summary).toBeInViewport({ ratio: 0.99 });
  const reads = await watchRunner(page, outcome);
  await activate(summary, touch);
  return { section, summary, reads };
}

async function capture(page: Page, name: string) {
  const details = page.getByRole('complementary', { name: 'Thread details' });
  await expect(details).toBeInViewport({ ratio: 0.99 });
  expect(await details.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

for (const [width, theme] of [[1440, 'dark'], [1440, 'light'], [960, 'light'], [390, 'dark'], [320, 'light']] as const) {
  test.describe(`Saved results at ${width}px in ${theme}`, () => {
    const touch = width < 600;
    test.use({ signedIn: true, viewport: { width, height: 800 }, hasTouch: touch, reducedMotion: 'reduce' });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    for (const outcome of ['unsupported', 'empty'] as const) {
      test(`distinguish ${outcome} results`, async ({ page }) => {
        const { section, reads } = await openResults(page, width, outcome);
        await expect(section).toContainText(outcome === 'empty' ? 'No saved command results for this thread.' : 'The connected runner does not provide saved command results.');
        await expect(section.getByRole('button')).toHaveCount(0);
        expect(await reads()).toEqual(outcome === 'empty' ? [thread] : []);
        await capture(page, outcome);
      });
    }

    test('reject a foreign thread and retry once to see ordered attempts', async ({ page }) => {
      const { section, summary, reads } = await openResults(page, width, 'recover');
      await expect(section.getByRole('status')).toHaveText('Reading saved command results…');
      await expect.poll(reads).toEqual([thread]);
      await capture(page, 'loading');
      await page.evaluate(() => window.dispatchEvent(new Event('finish-read')));
      await expect(section.getByRole('status')).toHaveText('Saved command results are unavailable.');
      await expect(section.getByRole('listitem')).toHaveCount(0);
      const retry = section.getByRole('button', { name: 'Try again' });
      await capture(page, 'unavailable');
      if (touch) {
        expect((await summary.boundingBox())?.height).toBeGreaterThanOrEqual(44);
        expect((await retry.boundingBox())?.height).toBeGreaterThanOrEqual(44);
      }
      await activate(retry, touch);
      await expect(section.getByRole('listitem')).toHaveText(['Effects unconfirmed', 'Provider reported failure', 'Provider reported success']);
      if (!touch) await expect(summary).toBeFocused();
      await capture(page, 'attempts');
      await activate(summary, touch);
      await activate(summary, touch);
      await expect(section.getByRole('list')).toBeVisible();
      expect(await reads()).toEqual([thread, thread]);
    });
  });
}

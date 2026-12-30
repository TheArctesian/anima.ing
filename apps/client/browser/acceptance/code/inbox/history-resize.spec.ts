import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ON_TITLE } from '../../../gallery/code-shell/draft';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 900 } });

const gates = 'Why does the gates run stop at limits?';
const batching = 'Fix the flaky batching test';
const accounts = 'Group the accounts on Agent usage';

// The fixture numbers updates across all threads. Later threads start above sequence one
// but have no earlier turns. The generic desktop runner returns an invalid 'ok' for this read.
async function completeHistory(page: Page) {
  await page.evaluate((ids: string[]) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call: string; thread: string } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command === 'agent_runner_call' && action?.call === 'earlier' && ids.includes(action.thread)) {
        return Promise.resolve({ outcome: 'earlier', updates: [] });
      }
      return invoke(command, args);
    };
  }, [IDS.talked, IDS.working, IDS.asks]);
}

async function capture(page: Page, name: string) {
  await expect(page.getByText('The thread runner could not load earlier turns.')).toHaveCount(0);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

function thread(inbox: Locator, title: string) {
  return inbox.getByRole('button', { name: title });
}

async function current(inbox: Locator, title: string) {
  await expect(thread(inbox, title)).toHaveAttribute('aria-current', 'true');
  await expect(inbox.locator('[data-thread] > [aria-current="true"]')).toHaveCount(1);
  const crumb = inbox.page().getByRole('button', { name: 'Thread actions for ' + title, exact: true });
  await expect(crumb).toBeInViewport({ ratio: 1 });
  await expect(crumb).toHaveAttribute('aria-haspopup', 'menu');
}

async function visits(inbox: Locator, tab: string) {
  const page = inbox.page();
  const history = inbox.getByRole('group', { name: 'History' });
  const back = history.getByRole('button', { name: /^Go back/ });
  const forward = history.getByRole('button', { name: /^Go forward/ });
  for (const title of [gates, batching, accounts]) {
    await thread(inbox, title).click(ON_TITLE);
    await current(inbox, title);
  }
  await page.mouse.move(1, 1);
  await expect(back).toBeEnabled();
  await expect(forward).toBeDisabled();
  await back.press('Enter');
  await current(inbox, batching);
  await expect(back).toBeEnabled();
  await expect(forward).toBeEnabled();
  await back.press(tab);
  await expect(forward).toBeFocused();
  await expect(forward).toHaveCSS('outline-style', 'solid');
  await expect(forward).not.toHaveCSS('outline-width', '0px');
  await expect(forward).toBeInViewport({ ratio: 1 });
  await page.keyboard.press('Escape');
  await expect(forward).toBeFocused();
  await capture(page, 'forward');
  await page.keyboard.press('Enter');
  await current(inbox, accounts);
  await expect(forward).toBeDisabled();
  await back.press('Enter');
  await current(inbox, batching);
  await expect(forward).toBeEnabled();
  await thread(inbox, gates).click(ON_TITLE);
  await current(inbox, gates);
  await expect(forward).toBeDisabled();
  await expect(back).toBeEnabled();
}

async function keyboardFocus(control: Locator, tab: string) {
  const { keyboard } = control.page();
  await control.focus();
  await keyboard.press('Shift+' + tab);
  await keyboard.press(tab);
  await expect(control).toBeFocused();
  expect(await control.evaluate(node => node.matches(':focus-visible'))).toBe(true);
}

async function resize(inbox: Locator, tab: string) {
  const page = inbox.page();
  const rail = inbox.getByRole('separator', { name: 'Resize the thread list' });
  await expect(rail).toHaveAttribute('aria-orientation', 'vertical');
  await expect(rail).toHaveAttribute('aria-valuemin', '208');
  await page.mouse.move(1, 1);
  await keyboardFocus(rail, tab);
  await page.keyboard.press('Home');
  await expect(rail).toHaveAttribute('aria-valuenow', '208');
  await page.keyboard.press('ArrowRight');
  await expect(rail).toBeFocused();
  await expect(rail).toHaveAttribute('aria-valuenow', '224');
  await expect.poll(() => inbox.evaluate(node => node.getBoundingClientRect().width)).toBe(224);
  await expect.poll(() => page.evaluate(() => localStorage.getItem('anima.code.inbox-width'))).toBe('224');
  await capture(page, 'resized');
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/ });
  await keyboardFocus(toggle, tab);
  await page.keyboard.press('Enter');
  await expect(toggle).toHaveAttribute('aria-pressed', 'false');
  await expect(toggle).toBeFocused();
  await expect(inbox).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Thread actions for ' + gates })).toBeInViewport({ ratio: 1 });
  await capture(page, 'folded');
  await page.keyboard.press('Enter');
  await expect(toggle).toHaveAttribute('aria-pressed', 'true');
  await expect(toggle).toBeFocused();
  await expect(rail).toHaveAttribute('aria-valuenow', '224');
  await expect.poll(() => inbox.evaluate(node => node.getBoundingClientRect().width)).toBe(224);
  await current(inbox, gates);
  await inbox.getByRole('button', { name: /^Go back/ }).press('Enter');
  await current(inbox, batching);
  await expect(inbox.getByRole('button', { name: /^Go forward/ })).toBeEnabled();
  await capture(page, 'returned');
}

for (const theme of ['dark', 'light'] as const) {
  test('DS-10: replace forward history and retain a resized thread list in ' + theme, async ({ page, context, watch, browserName }) => {
    const pin = { thread: IDS.working, pinned: true, archived: false, title: null, removed: false };
    await installDesktopShell(context, { ...EVERY_STATE, listings: [...EVERY_STATE.listings, pin] });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    expect(await page.evaluate(() => matchMedia('(prefers-reduced-motion: reduce)').matches)).toBe(true);
    await expect(page.locator('html')).not.toHaveAttribute('data-motion', 'full');
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await expect(thread(inbox, gates)).toBeVisible();
    await completeHistory(page);
    await page.evaluate(() => document.fonts.ready);
    await visits(inbox, browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await resize(inbox, browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    expect(watch.pageErrors).toEqual([]);
  });
}

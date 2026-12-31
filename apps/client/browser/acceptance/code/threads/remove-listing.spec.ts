import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';
import { ON_TITLE } from '../../../gallery/code-shell/draft';
import { outsideMarked } from '../../../gallery/code-shell/outside';

test.use({ signedIn: true, viewport: { width: 1024, height: 700 } });

async function openInbox(page: Page, dark: boolean, ids = [IDS.yourTurn, IDS.earlier]) {
  const rows = EVERY_STATE.rows.filter(row => ids.includes(String(row['id']))).map(row => ({ ...row, last: '@-10' }));
  await installDesktopShell(page.context(), outsideMarked({ ...EVERY_STATE, rows, running: [], updates: [], listings: [] }, ids));
  await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), dark ? 'dark' : 'light');
  await page.emulateMedia({ reducedMotion: dark ? 'reduce' : 'no-preference' });
  await page.goto('/code');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  const first = inbox.getByRole('button', { name: /Review the sign-in flow/ });
  const second = inbox.getByRole('button', { name: /Tidy the device page/ });
  return { inbox, first, second };
}

for (const many of [true, false]) {
  test('DS-10: keep ' + (many ? 'two selected threads' : 'one thread') + ' in the Code inbox', async ({ page, watch }, info) => {
    const { inbox, first, second } = await openInbox(page, many);
    if (many) {
      await first.press('Enter');
      await second.click({ ...ON_TITLE, modifiers: ['Shift'] });
      await expect(first).toHaveAttribute('aria-pressed', 'true');
      await expect(second).toHaveAttribute('aria-pressed', 'true');
    }
    await expect(second).toBeVisible();
    await second.press('Shift+F10');
    await expect(page.getByRole('menu', { name: many ? '2 threads' : 'Thread actions' })).toBeVisible();
    const remove = page.getByRole('menuitem', { name: many ? 'Remove from the list (2)' : 'Remove from the list', exact: true });
    await expect(remove).toBeEnabled();
    await remove.press('Enter');
    const dialog = page.getByRole('alertdialog', { name: many ? 'Remove 2 threads from the list' : 'Remove from the list' });
    await expect(dialog).toBeVisible();
    await page.screenshot({ path: info.outputPath('confirm.png'), scale: 'css', animations: 'disabled' });
    await expect(dialog).toHaveAccessibleDescription(/session files.*stay on disk/i);
    if (many) await expect(dialog).toHaveAccessibleDescription(/these threads/);
    const cancel = dialog.getByRole('button', { name: many ? 'Keep them' : 'Keep it' });
    await expect(cancel).toBeFocused();
    await page.keyboard.press(many ? 'Enter' : 'Escape');
    await expect(dialog).toBeHidden();
    await expect(second).toBeFocused();
    await expect(first).toBeVisible();
    await expect(second).toBeVisible();
    if (many) await expect(inbox.getByRole('button', { pressed: true })).toHaveCount(2);
    expect(watch.pageErrors).toEqual([]);
  });
}

async function refuseRemoval(page: Page, attempt: number) {
  await page.evaluate(refuseAt => {
    interface Action { call: string; thread: string; change?: { change: string } }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const { world } = Reflect.get(window, '__gallery') as { world: { listings: { thread: string; removed: boolean }[] } };
    const invoke = shell.invoke;
    const removals: string[] = [];
    Reflect.set(window, '__removals', removals);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action?.call !== 'change_listing') return invoke(command, args);
      const row = world.listings.find(item => item.thread === action.thread);
      if (!row || action.change?.change !== 'remove') throw new Error('Unexpected listing change');
      removals.push(action.thread);
      if (removals.length === refuseAt) return Promise.resolve({ outcome: 'refused', why: { refusal: 'program_does_not_answer' } });
      row.removed = true;
      return Promise.resolve({ outcome: 'listings', listings: world.listings });
    };
  }, attempt);
}

async function confirmRemoval(page: Page, row: Locator, count = 1) {
  await row.press('Shift+F10');
  const choice = count > 1 ? 'Remove from the list (' + String(count) + ')' : 'Remove from the list';
  const entry = page.getByRole('menuitem', { name: choice, exact: true });
  await expect(entry).toBeEnabled();
  await entry.press('Enter');
  const title = count > 1 ? 'Remove ' + String(count) + ' threads from the list' : 'Remove from the list';
  const dialog = page.getByRole('alertdialog', { name: title });
  await expect(dialog.getByRole('button', { name: count > 1 ? 'Keep them' : 'Keep it' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Remove from the list' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(dialog).toBeHidden();
}

for (const dark of [true, false]) {
  test('DS-10: retry a refused removal and reach the empty inbox in ' + (dark ? 'dark' : 'light'), async ({ page, watch }, info) => {
    const { inbox, first, second } = await openInbox(page, dark);
    await refuseRemoval(page, 1);
    await second.press('Enter');
    await expect(second).toHaveAttribute('aria-current', 'true');
    await confirmRemoval(page, second);
    const failure = inbox.getByRole('alert');
    await expect(failure).toContainText('Failed to remove thread: The program did not answer.');
    await expect(failure).toBeInViewport({ ratio: 1 });
    await expect(second).toHaveAttribute('aria-current', 'true');
    await expect(second).toBeFocused();
    await page.screenshot({ path: info.outputPath('refused.png'), scale: 'css', animations: 'disabled' });
    await confirmRemoval(page, second);
    await expect(failure).toBeHidden();
    await expect(second).toHaveCount(0);
    await expect(first).toBeFocused();
    await page.screenshot({ path: info.outputPath('remaining.png'), scale: 'css', animations: 'disabled' });
    await confirmRemoval(page, first);
    await expect(first).toHaveCount(0);
    await expect(inbox.getByRole('combobox', { name: 'Search threads' })).toBeFocused();
    expect(await page.evaluate(() => Reflect.get(window, '__removals'))).toEqual([IDS.earlier, IDS.earlier, IDS.yourTurn]);
    await page.screenshot({ path: info.outputPath('empty.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const dark of [true, false]) {
  test('DS-10: partial removal retries only the remaining selection in ' + (dark ? 'dark' : 'light'), async ({ page, watch }, info) => {
    const { inbox } = await openInbox(page, dark, [IDS.yourTurn, IDS.earlier, IDS.pinnedFile, IDS.archivedA]);
    await refuseRemoval(page, 2);
    const rows = inbox.locator('li[data-thread]');
    await expect(rows).toHaveCount(4);
    const order = await rows.evaluateAll(items => items.map(row => row.getAttribute('data-thread')));
    const buttons = rows.locator('> button.main');
    await buttons.first().click({ ...ON_TITLE, modifiers: ['Shift'] });
    await buttons.nth(2).click({ ...ON_TITLE, modifiers: ['Shift'] });
    const selected = inbox.getByRole('button', { pressed: true });
    await expect(selected).toHaveCount(3);
    await confirmRemoval(page, buttons.first(), 3);
    const alert = inbox.getByRole('alert');
    await expect(alert).toContainText('The program did not answer.');
    await expect(selected).toHaveCount(2);
    expect(await selected.evaluateAll(items => items.map(row => row.closest('[data-thread]')?.getAttribute('data-thread')))).toEqual(order.slice(1, 3));
    await expect(selected.first()).toBeFocused();
    const calls = () => page.evaluate(() => Reflect.get(window, '__removals'));
    expect(await calls()).toEqual(order.slice(0, 2));
    expect(await rows.evaluateAll(items => items.map(row => row.getAttribute('data-thread')))).toEqual(order.slice(1));
    await page.screenshot({ path: info.outputPath('partial.png'), scale: 'css', animations: 'disabled' });
    await expect(alert).toContainText('Removed 1 of 3 threads from the list.');
    const tooltip = inbox.getByRole('tooltip', { name: 'Claude Code' });
    await buttons.last().getByRole('img', { name: 'Claude Code' }).hover();
    await expect(tooltip).toHaveCSS('opacity', '1');
    await confirmRemoval(page, selected.first(), 2);
    await expect(alert).toBeHidden();
    await expect(rows).toHaveCount(1);
    await expect(rows).toHaveAttribute('data-thread', order[3] ?? '');
    await expect(buttons.first()).toBeFocused();
    await expect(selected).toHaveCount(0);
    expect(await calls()).toEqual([order[0], order[1], order[1], order[2]]);
    // The surviving row slides out from under the stationary pointer. Include fading and inert copies.
    await expect(inbox.locator('[role="tooltip"]')).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('retried.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}

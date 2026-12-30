import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ timezoneId: 'UTC' });

async function watchListings(page: Page) {
  return page.evaluateHandle(() => {
    const calls: unknown[] = [];
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call: string } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    shell.invoke = (command, args) => {
      if (command === 'agent_runner_call' && args?.action?.call === 'change_listing') calls.push(args.action);
      return invoke(command, args);
    };
    return calls;
  });
}

async function openCustom(page: Page, row: Locator, dialog: Locator) {
  await row.getByRole('button', { name: 'Snooze thread' }).press('Enter');
  const menu = page.getByRole('menu', { name: 'Thread actions' });
  await expect(menu.getByRole('menuitem').first()).toBeFocused();
  await page.keyboard.press('End');
  await expect(menu.getByRole('menuitem', { name: 'Custom…' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(dialog).toHaveCSS('opacity', '1');
}

test('DS-10: cancelling an invalid custom snooze restores keyboard focus and a fresh schedule next day', async ({ page, context }, info) => {
  const start = Date.parse('2027-01-15T10:00:00Z');
  await page.clock.setFixedTime(start);
  await installDesktopShell(context, EVERY_STATE);
  await (await installSyntheticHub(context)).signIn();
  await page.goto(HUB_ORIGIN + '/code');

  const writes = await watchListings(page);
  const row = page.getByRole('listitem').filter({ hasText: 'Why does the gates run stop at limits?' });
  const thread = row.getByRole('button', { name: /Why does the gates/ });
  const dialog = page.getByRole('dialog', { name: 'Custom snooze' });
  const dateMode = dialog.getByRole('radio', { name: 'Date and time' });
  const amount = dialog.getByRole('spinbutton', { name: 'Amount' });

  await openCustom(page, row, dialog);
  await dateMode.press('ArrowRight');
  await expect(dialog.getByRole('radio', { name: 'Duration' })).toBeChecked();
  await amount.fill('');
  await dialog.getByRole('button', { name: 'Snooze', exact: true }).press('Enter');
  await expect(amount).toBeFocused();
  await expect(amount).toHaveAttribute('aria-invalid', 'true');
  await expect(amount).toHaveAccessibleDescription('Enter a positive duration.');
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: info.outputPath('invalid.png'), scale: 'css', animations: 'disabled' });
  const top = (element: Element) => element.getBoundingClientRect().top;
  const unit = dialog.getByRole('combobox', { name: 'Unit' });
  expect(Math.abs(await amount.evaluate(top) - await unit.evaluate(top))).toBeLessThanOrEqual(1);
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(thread).toBeFocused();

  await page.clock.setFixedTime(start + 86_400_000);
  await openCustom(page, row, dialog);
  await page.screenshot({ path: info.outputPath('reopened.png'), scale: 'css', animations: 'disabled' });
  await expect(dateMode).toBeChecked();
  await expect(dialog.getByLabel('Date', { exact: true })).toHaveValue('2027-01-16');
  await expect(dialog.getByLabel('Time', { exact: true })).toHaveValue('11:00');
  await dateMode.press('ArrowRight');
  await expect(amount).toHaveValue('2');
  await expect(amount).not.toHaveAttribute('aria-invalid', 'true');
  await dialog.getByRole('button', { name: 'Cancel' }).press('Enter');
  await expect(dialog).toHaveCount(0);
  await expect(thread).toBeFocused();
  expect(await writes.jsonValue()).toEqual([]);

  await openCustom(page, row, dialog);
  await dialog.getByRole('button', { name: 'Snooze', exact: true }).press('Enter');
  await expect(dialog).toHaveCount(0);
  expect(await page.pageErrors()).toEqual([]);
  await expect.poll(() => writes.jsonValue()).toEqual([
    { call: 'change_listing', thread: IDS.talked, change: { change: 'snooze', until: '2027-01-16T11:00:00.000Z' } },
  ]);
  await writes.dispose();
});

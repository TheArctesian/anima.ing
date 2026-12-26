import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { serveThreads } from '../../../gallery/code-phone/marked-threads';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

async function showInbox(page: Page, width: number) {
  const context = page.context();
  await page.setViewportSize({ width, height: width === 600 ? 390 : width === 320 ? 700 : 844 });
  await context.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await serveThreads(page, true);
  await page.goto('/code');
  await expect(page.getByRole('link', { name: /Read the audit/ })).toBeVisible();
  if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
}

async function reveal(page: Page, action: string) {
  const button = page.getByRole('button', { name: action + ' Read the audit', exact: true });
  await button.evaluate(el => { el.scrollIntoView({ inline: 'start', block: 'center' }); });
  await expect(button).toBeInViewport({ ratio: 0.99 });
  expect(await button.evaluate(el => el.clientHeight >= 44 && el.clientWidth >= 44)).toBe(true);
  await page.screenshot({ path: test.info().outputPath(action + '-row.png'), scale: 'css' });
  await button.tap();
}

async function checkDialog(dialog: Locator) {
  await expect(dialog).toBeVisible();
  await expect.poll(() => dialog.evaluate(el => getComputedStyle(el).opacity)).toBe('1');
  const failures = await dialog.evaluate(panel => Array.from(panel.querySelectorAll('input,select,button')).filter(el => {
    const rect = el.getBoundingClientRect();
    const bounds = panel.getBoundingClientRect();
    return rect.width < 44 || rect.height < 44 || rect.left < bounds.left || rect.right > bounds.right + 1 ||
      (el.tagName === 'BUTTON' && el.scrollWidth > el.clientWidth + 1);
  }).map(el => el.getAttribute('aria-label') ?? el.textContent));
  expect(failures).toEqual([]);
}

for (const width of [320, 390]) {
  test('DS-14: snooze, wake and un-settle a phone conversation at ' + String(width) + 'px', async ({ page, watch }, info) => {
    await showInbox(page, width);
    await reveal(page, 'Snooze');
    const sheet = page.getByRole('dialog', { name: 'Snooze', exact: true });
    await checkDialog(sheet);
    await page.screenshot({ animations: 'disabled', path: info.outputPath('snooze.png'), scale: 'css' });
    await sheet.getByRole('button', { name: /Custom/ }).tap();
    const custom = page.getByRole('dialog', { name: 'Custom snooze' });
    await expect(custom).toBeVisible();
    await expect(sheet).toHaveCount(0);
    await checkDialog(custom);
    await page.screenshot({ animations: 'disabled', path: info.outputPath('custom.png'), scale: 'css' });
    await custom.getByRole('button', { name: 'Cancel' }).tap();
    await expect(custom).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Snooze Read the audit' })).toBeFocused();
    await reveal(page, 'Snooze');
    await sheet.getByRole('button', { name: /Tomorrow/ }).tap();
    const snoozed = page.getByRole('button', { name: /^Snoozed/ });
    await snoozed.tap();
    await expect(page.getByRole('link', { name: /Read the audit/ })).toContainText('Wakes');
    await page.screenshot({ animations: 'disabled', path: info.outputPath('snoozed.png'), scale: 'css' });
    await reveal(page, 'Wake');
    await expect(snoozed).toHaveCount(0);
    await expect(page.getByRole('link', { name: /Read the audit/ })).not.toContainText('Wakes');
    await reveal(page, 'Settle');
    await page.getByRole('button', { name: /^Settled/ }).tap();
    await reveal(page, 'Un-settle');
    await expect(page.getByRole('button', { name: 'Snooze Read the audit' })).toBeAttached();
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-14: discard a stale evening preset and schedule a duration from a phone', async ({ page, watch }, info) => {
  await showInbox(page, 320);
  const evening = await page.evaluate(() => {
    const tomorrow = new Date();
    tomorrow.setDate(tomorrow.getDate() + 1);
    return tomorrow.setHours(17, 59, 0, 0);
  });
  await page.clock.setFixedTime(evening);
  await reveal(page, 'Snooze');
  const sheet = page.getByRole('dialog', { name: 'Snooze', exact: true });
  const tonight = sheet.getByRole('button', { name: /This evening/ });
  await expect(tonight).toBeVisible();
  await page.clock.setFixedTime(evening + 120_000);
  await tonight.tap();
  await expect(sheet).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^Snoozed/ })).toHaveCount(0);
  await reveal(page, 'Snooze');
  await sheet.getByRole('button', { name: /Custom/ }).tap();
  const custom = page.getByRole('dialog', { name: 'Custom snooze' });
  await custom.getByRole('radio', { name: 'Duration' }).tap();
  await custom.getByRole('spinbutton').fill('35');
  await custom.getByRole('combobox').selectOption('minutes');
  await checkDialog(custom);
  await page.screenshot({ animations: 'disabled', path: info.outputPath('duration.png'), scale: 'css' });
  await custom.getByRole('button', { name: 'Snooze' }).tap();
  await page.getByRole('button', { name: /^Snoozed/ }).tap();
  const row = page.getByRole('link', { name: /Read the audit/ });
  await expect(row.locator('time')).toHaveAttribute('datetime', new Date(evening + 37 * 60_000).toISOString());
  expect(watch.pageErrors).toEqual([]);
});

test('DS-14: keep questions awake and pin a phone thread in landscape', async ({ page, watch }, info) => {
  await showInbox(page, 600);
  const questions = page.getByRole('list', { name: 'Needs you' });
  await expect(questions.getByRole('button', { name: 'Settle Check the totals' })).toBeAttached();
  await expect(questions.getByRole('button', { name: /Snooze/ })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Pin Older computer' })).toBeAttached();
  await expect(page.getByRole('button', { name: /^(Settle|Snooze) Older computer/ })).toHaveCount(0);
  await reveal(page, 'Pin');
  const pinned = page.getByRole('list', { name: 'Pinned' });
  await expect(pinned.getByRole('link', { name: /Read the audit/ })).toBeVisible();
  await page.screenshot({ animations: 'disabled', path: info.outputPath('pinned.png'), scale: 'css' });
  await reveal(page, 'Unpin');
  await expect(pinned).toHaveCount(0);
  await page.getByRole('button', { name: 'Snooze Read the audit' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Snooze' });
  await checkDialog(dialog);
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Snooze Read the audit' })).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});

test('DS-14: correct a past time without losing the selected phone date', async ({ page, watch }, info) => {
  await showInbox(page, 320);
  const noon = await page.evaluate(() => new Date().setHours(12, 0, 0, 0));
  await page.clock.setFixedTime(noon);
  const writes: string[] = [];
  page.on('request', request => {
    if (request.postData()?.includes('MobileMarkThread')) writes.push(request.method());
  });
  await reveal(page, 'Snooze');
  await page.getByRole('dialog', { name: 'Snooze', exact: true }).getByRole('button', { name: /Custom/ }).tap();
  const custom = page.getByRole('dialog', { name: 'Custom snooze' });
  const date = custom.locator('input[type=date]');
  const time = custom.locator('input[type=time]');
  const original = await date.inputValue();
  const submit = custom.getByRole('button', { name: 'Snooze', exact: true });
  await time.fill('11:30');
  await submit.tap();
  const alert = custom.getByText('Choose a valid date and time in the future.');
  await expect(alert).toBeVisible();
  await page.screenshot({ path: info.outputPath('past.png'), animations: 'disabled', scale: 'css' });
  await expect(alert).toBeInViewport({ ratio: 0.99 });
  await expect(date).toHaveValue(original);
  await expect(date).not.toHaveAttribute('aria-invalid', 'true');
  await expect(time).toHaveAttribute('aria-invalid', 'true');
  await expect(time).toHaveAccessibleDescription(/in the future/);
  await expect(time).toBeFocused();
  expect(writes).toEqual([]);
  const preview = custom.getByText(/^Returns /);
  await expect(preview).toHaveCount(0);
  await time.fill('13:45');
  await expect(preview).toContainText(/1:45|13:45/);
  await expect(alert).toBeHidden();
  await expect(time).not.toHaveAttribute('aria-invalid', 'true');
  await submit.tap();
  await expect(custom).toBeHidden();
  await page.getByRole('button', { name: /^Snoozed/ }).tap();
  const row = page.getByRole('link', { name: /Read the audit/ });
  await expect(row.locator('time')).toHaveAttribute('datetime', new Date(noon + 105 * 60_000).toISOString());
  expect(writes).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});

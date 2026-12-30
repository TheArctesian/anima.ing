import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 800 } });

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function filterProject(inbox: Locator) {
  const page = inbox.page();
  const filter = inbox.getByRole('button', { name: /^Filter threads by project/ });
  await filter.press('Enter');
  const field = inbox.getByRole('combobox', { name: 'Search projects' });
  await expect(field).toBeFocused();
  await page.keyboard.type('sable');
  const option = inbox.getByRole('option', { name: 'sable', exact: true });
  await expect(option).toBeInViewport({ ratio: 1 });
  await page.keyboard.press('ArrowDown');
  await expect(field).toHaveAttribute('aria-activedescendant', await option.evaluate(node => node.id));
  await expect(option).toHaveAttribute('aria-selected', 'false');
  await expect(option).toHaveCSS('outline-style', 'solid');
  expect(await option.evaluate(node => {
    const style = getComputedStyle(node);
    return parseFloat(style.outlineWidth) > 0 && style.outlineColor !== style.backgroundColor;
  })).toBe(true);
  await capture(page, 'project');
  await page.keyboard.press('Enter');
  await expect(filter).toBeFocused();
  await expect(filter).toHaveAccessibleName('Filter threads by project: sable');
  await expect(field).toHaveCount(0);
}

async function findPinned(inbox: Locator) {
  const page = inbox.page();
  const search = inbox.getByRole('combobox', { name: 'Search threads' });
  await search.fill('Group the accounts');
  await expect(inbox.getByText('No threads found', { exact: true })).toBeVisible();
  await expect(search).not.toHaveAttribute('aria-activedescendant');
  await capture(page, 'excluded');
  await search.fill('gates');
  const results = inbox.getByRole('listbox', { name: 'Search results' });
  const hit = results.getByRole('option', { name: /Why does the gates run stop/ });
  await expect(results.getByRole('option')).toHaveCount(1);
  await expect(hit).toHaveAttribute('aria-selected', 'true');
  await expect(search).toHaveAttribute('aria-activedescendant', 'hit-' + IDS.talked);
  await expect(hit).toBeInViewport({ ratio: 1 });
  await expect(search).toBeFocused();
  await capture(page, 'match');
  await page.keyboard.press('Enter');
  await expect(search).toHaveValue('');
  await expect(results).toHaveCount(0);
}

async function checkRename(pinned: Locator) {
  await expect(pinned.locator('.slot')).toHaveCSS('opacity', '1');
  await expect.poll(() => pinned.evaluate(node => {
    const row = node.getBoundingClientRect();
    const main = node.querySelector('.main')?.getBoundingClientRect();
    const field = node.querySelector('.field')?.getBoundingClientRect();
    const stamp = node.querySelector('.slot')?.getBoundingClientRect();
    if (!main || !field || !stamp) throw new Error('Missing rename field or timestamp');
    return {
      fits: main.left >= row.left && main.right <= row.right,
      separate: field.right <= stamp.left && stamp.right <= row.right,
    };
  })).toEqual({ fits: true, separate: true });
}

async function checkPinActions(pinned: Locator) {
  await expect(pinned.locator('.slot')).toHaveCSS('opacity', '0');
  await expect(pinned.locator('.acts .anchor').first()).toHaveCSS('opacity', '1');
  await expect.poll(() => pinned.evaluate(node => {
    const row = node.getBoundingClientRect();
    const title = node.querySelector('.title')?.getBoundingClientRect();
    const actions = node.querySelector('.acts')?.getBoundingClientRect();
    if (!title || !actions) throw new Error('Missing title or actions');
    return {
      separate: title.width > 0 && title.right <= actions.left,
      fits: actions.width > 0 && actions.right <= row.right,
    };
  })).toEqual({ separate: true, fits: true });
}

for (const theme of ['dark', 'light']) {
  test(`DS-10: find a pinned thread inside one project and cancel its rename in ${theme}`, async ({ page, context, watch, browserName }) => {
    const running = EVERY_STATE.running.map(row => row['id'] === IDS.talked ? { ...row, folder: '/Users/you/sable' } : row);
    await installDesktopShell(context, { ...EVERY_STATE, running });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.mouse.move(1, 1);
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    const threads = inbox.getByRole('list', { name: 'Threads', exact: true });
    const excluded = threads.getByRole('button', { name: /Group the accounts on Agent usage/ });
    const pinned = threads.locator('li[data-thread="' + IDS.talked + '"]');
    const row = pinned.getByRole('button', { name: /Why does the gates run stop/ });
    const pin = pinned.getByRole('button', { name: 'Unpin thread', exact: true });
    await expect(excluded).toBeVisible();
    await expect(pin).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await filterProject(inbox);
    await expect(excluded).toHaveCount(0);
    await expect(row).toBeVisible();
    await findPinned(inbox);
    await expect(row).toHaveAttribute('aria-current', 'true');
    await expect(excluded).toHaveCount(0);
    await row.press('F2');
    const title = pinned.getByRole('textbox', { name: 'Thread title' });
    await expect(title).toBeFocused();
    await expect(title).toHaveValue('Why does the gates run stop at limits?');
    await title.fill('Temporary review');
    await expect(pin).toHaveCount(0);
    await checkRename(pinned);
    await capture(page, 'renaming');
    await page.keyboard.press('Escape');
    await expect(title).toHaveCount(0);
    await expect(row).toBeFocused();
    await expect(row).toHaveAttribute('aria-current', 'true');
    await page.keyboard.press(browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(pin).toBeFocused();
    await expect(pin).toHaveCSS('outline-style', 'solid');
    await expect(pin).toBeInViewport({ ratio: 1 });
    await expect(inbox.getByRole('button', { name: 'Filter threads by project: sable' })).toBeVisible();
    await checkPinActions(pinned);
    await capture(page, 'pin');
    expect(watch.pageErrors).toEqual([]);
  });
}

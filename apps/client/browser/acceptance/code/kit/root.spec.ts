import type { Locator, Page } from '@playwright/test';
import { IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { expect, test } from '../../../test-hub';

const part = (page: Page, name: string) => page.locator('[data-kit="' + name + '"]');
const button = (lane: Locator, name: string) => lane.getByRole('button', { name, exact: true });

async function centre(anchor: Locator) {
  await anchor.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(anchor).toBeInViewport();
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function tabTo(action: Locator, tab: string) {
  await action.page().keyboard.press(tab);
  await expect(action).toBeFocused();
  await expect(action).toBeInViewport({ ratio: 1 });
  expect(await action.evaluate(node => node.matches(':focus-visible'))).toBe(true);
}

async function reader(page: Page, phone: boolean, tab: string) {
  const root = page.locator('.kit[data-code-width]');
  const size = root.locator('.sizes li').filter({ hasText: '--code-band' });
  await expect(size).toContainText('Top band, 52 px');
  const measured = await size.locator('.bar').evaluate(node => node.getBoundingClientRect().height);
  expect(measured).toBeGreaterThan(0);
  const band = part(page, 'band-chat').locator('[data-code-band]');
  expect(await band.evaluate(node => node.getBoundingClientRect().height)).toBe(measured);
  const status = part(page, 'status').getByText('Working', { exact: true });
  const font = () => status.evaluate(node => parseFloat(getComputedStyle(node).fontSize));
  const normal = await font();
  // Enter the first group by keyboard so Firefox uses its keyboard focus indicator.
  if (!phone) await root.getByRole('radiogroup', { name: 'Text size' }).getByRole('radio', { checked: true }).focus();
  for (const [label, attribute, option] of [
    ['Chat width', 'width', 'Full'], ['Text size', 'text', 'Larger'], ['Contrast', 'contrast', 'More'],
  ] as const) {
    const group = root.getByRole('radiogroup', { name: label });
    const next = group.getByRole('radio', { name: option, exact: true });
    if (phone) await next.tap();
    else {
      await tabTo(group.getByRole('radio', { checked: true }), attribute === 'width' ? 'Shift+' + tab : tab);
      await page.keyboard.press('End');
      await expect(next).toBeFocused();
      await expect(next).toBeInViewport({ ratio: 1 });
      expect(await next.evaluate(node => node.matches(':focus-visible'))).toBe(true);
      await expect(next).toHaveCSS('outline-style', 'solid');
      expect(await next.evaluate(node => parseFloat(getComputedStyle(node).outlineWidth))).toBeGreaterThanOrEqual(2);
    }
    await expect(next).toBeChecked();
    await expect(root).toHaveAttribute('data-code-' + attribute, option.toLowerCase());
  }
  expect(await font()).toBeGreaterThan(normal);
  await centre(size);
  await capture(page, 'reader-sizes');
}

async function bands(page: Page, tab: string, phone: boolean) {
  const chat = part(page, 'band-chat');
  const empty = part(page, 'band-empty');
  await centre(chat);
  await expect(empty.getByText('No active thread')).toBeVisible();
  await expect(empty.locator('kbd')).toHaveText('⌘N');
  const terminal = button(chat, 'Toggle terminal drawer');
  const panel = button(chat, 'Toggle right panel');
  await expect(terminal).toHaveAttribute('aria-pressed', 'true');
  await expect(panel).toHaveAttribute('aria-pressed', 'false');
  await expect(button(chat, 'Maximize panel')).toBeDisabled();
  if (phone) {
    await terminal.tap();
    await panel.tap();
  } else {
    await button(chat, 'Toggle thread details').focus();
    await tabTo(terminal, tab);
    await page.keyboard.press('Space');
    await tabTo(panel, tab);
    await page.keyboard.press('Enter');
    await expect(panel).toHaveCSS('outline-style', 'solid');
  }
  await expect(terminal).toHaveAttribute('aria-pressed', 'false');
  await expect(panel).toHaveAttribute('aria-pressed', 'true');
  await capture(page, 'panel-toggles');
}

async function statuses(page: Page) {
  const cell = part(page, 'status');
  await centre(cell);
  const marks = cell.getByRole('listitem');
  await expect(marks).toHaveText([
    'Setting up', 'Working', 'Waiting', 'Approval', 'Input', 'Request', 'Limited', 'Failed', 'Woke', 'Done', 'Ready',
  ]);
  await expect(marks.locator('svg[aria-hidden="true"]')).toHaveCount(11);
  await expect(cell.getByText('No status: now, 5m, 3h, 2d')).toBeVisible();
  const keys = part(page, 'kbd').locator('kbd');
  await expect(keys).toHaveText(['⌘K', '⇧⌘O', 'Esc', '⌘K', 'Enter']);
  await expect(keys.last()).toHaveCSS('border-bottom-style', 'solid');
  await capture(page, 'status-keys');
}

async function actions(page: Page, tab: string, phone: boolean) {
  const tips = part(page, 'tooltip');
  const lane = part(page, 'menu');
  const trigger = button(lane, 'Chat actions');
  const menu = page.getByRole('menu', { name: 'Chat actions' });
  await centre(lane);
  await expect(button(lane, 'Locked options')).toBeDisabled();
  if (phone) await trigger.tap();
  else {
    await button(tips, 'Settle').focus();
    const snooze = button(tips, 'Snooze');
    await tabTo(snooze, tab);
    const tip = page.getByRole('tooltip').filter({ hasText: 'Snooze thread' });
    await expect(tip).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(tip).toBeHidden();
    await expect(snooze).toBeFocused();
    await tabTo(trigger, tab);
    await page.keyboard.press('ArrowDown');
  }
  await expect(trigger).toHaveAttribute('aria-expanded', 'true');
  await expect(menu.getByRole('menuitem', { name: 'Pin' })).toBeFocused();
  await expect(menu.getByRole('menuitem', { name: 'Copy link' })).toBeDisabled();
  const hour = menu.getByRole('menuitem', { name: /^In an hour/ });
  if (!phone) {
    await page.keyboard.press('ArrowDown');
    await expect(menu.getByRole('menuitem', { name: /^Rename/ })).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect(hour).toBeFocused();
  }
  await expect(menu).toBeInViewport({ ratio: 1 });
  await capture(page, 'chat-menu');
  if (phone) await hour.tap();
  else await page.keyboard.press('Enter');
  await expect(menu).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(lane.getByText('Chosen: hour')).toBeVisible();
}

async function scrollChats(page: Page, tab: string) {
  const lane = part(page, 'scroll');
  await centre(lane);
  const first = lane.getByRole('region', { name: 'Chats with a bar' });
  const second = lane.getByRole('region', { name: 'Chats with no bar' });
  await expect(first).toHaveAttribute('data-more-below', '');
  await first.focus();
  await tabTo(second, tab);
  await second.evaluate(el => { el.scrollTop = el.scrollHeight; });
  await expect(second).toHaveAttribute('data-more-above', '');
  await expect(second).not.toHaveAttribute('data-more-below', '');
  await expect(second.getByText('Chat 24', { exact: true })).toBeInViewport();
  await expect(first.getByText('Chat 24', { exact: true })).not.toBeInViewport();
  await capture(page, 'chat-edges');
}

// These specimen decisions only change the local Answer text. No agent runs.
async function decisions(page: Page, phone: boolean, tab: string) {
  const change = part(page, 'approval-file-change');
  const patch = change.getByRole('group', { name: 'Patch' });
  await centre(change);
  await expect(change.getByText('/work/example')).toBeVisible();
  await expect(patch.locator('.removed')).toHaveText('-old value');
  await expect(patch.locator('.added')).toHaveText('+new value');
  const colour = (selector: string) => patch.locator(selector).evaluate(el => getComputedStyle(el).color);
  expect(await colour('.added')).not.toBe(await colour('.removed'));
  await capture(page, 'patch');
  const decline = button(change, 'Decline');
  if (phone) await decline.tap();
  else {
    await patch.focus();
    await tabTo(decline, tab);
    await page.keyboard.press('Enter');
  }
  await expect(page.getByText('Answer: decline', { exact: true })).toBeVisible();
  const long = part(page, 'approval-long');
  await centre(long);
  const command = long.getByRole('group', { name: 'Command', exact: true });
  await expect(command).not.toContainText('part-13.ts');
  const more = button(long, 'Show more');
  if (phone) await more.tap();
  else await more.press('Enter');
  await expect(command).toContainText('part-13.ts');
  await expect(button(long, 'Show less')).toHaveAttribute('aria-expanded', 'true');
  await command.evaluate(node => { node.scrollTop = node.scrollHeight; });
  await centre(command);
  await capture(page, 'expanded-command');
  const locked = part(page, 'approval-locked');
  await centre(locked);
  for (const name of ['Approve', 'Decline', 'More approval options']) await expect(button(locked, name)).toBeDisabled();
  const gone = part(page, 'approval-gone');
  await expect(gone.getByRole('button')).toHaveCount(0);
  await expect(gone.getByText(/Provider process is gone/)).toBeVisible();
  await capture(page, 'unavailable-approvals');
}

async function icons(page: Page) {
  const icons = page.locator('.kit ul.icons');
  for (const name of ['alarm-clock', 'panel-left-close', 'trash-2']) {
    const item = icons.getByRole('listitem').filter({ has: page.getByText(name, { exact: true }) });
    const icon = item.locator('svg[aria-hidden="true"]');
    await expect(icon).toBeVisible();
    await expect(icon).toHaveAttribute('stroke-width', '1.5');
    if (name === 'panel-left-close') {
      await centre(item);
      await capture(page, 'icon-library');
    }
  }
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const [width, theme] of [[390, 'light'], [1440, 'dark']] as const) {
    const phone = width === 390;
    test.describe('Code kit ' + String(width) + 'px', () => {
      test.use({
        signedIn: true, reducedMotion: 'reduce', viewport: { width, height: 900 },
        hasTouch: phone, ...(phone ? { userAgent: IPHONE } : {}),
      });
      test.beforeEach(async ({ page }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit');
        await expect(page.getByRole('heading', { name: 'Code kit', level: 1 })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await page.evaluate(() => document.fonts.ready);
        if (phone) await expectPhoneFrame(page);
      });
      test.afterEach(({ hub, watch }) => {
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: change reader settings, toggle the band and navigate status primitives', async ({ page, browserName }) => {
        const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
        await reader(page, phone, tab);
        await bands(page, tab, phone);
        await statuses(page);
        await actions(page, tab, phone);
        await scrollChats(page, tab);
      });

      test('DS-10: decline a patch, inspect the expanded command and check unavailable decisions and icons', async ({ page, browserName }) => {
        const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
        await decisions(page, phone, tab);
        await icons(page);
      });
    });
  }
}

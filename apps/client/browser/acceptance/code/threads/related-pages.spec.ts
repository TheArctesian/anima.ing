import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';

const parent = {
  id: '0190f000-0000-7000-8000-000000000100', title: 'Review the report', program: 'codex', mode: 'ask',
  folder: '/projects/reports', state: 'idle', started: '@-5', ended: null, open: [], side_chat_capable: true,
};
const children = Array.from({ length: 20 }, (_, index) => ({
  ...parent, id: '0190f000-0000-7000-8000-000000000' + String(101 + index),
  title: 'Side question ' + String(index + 1) + ' about the weekly analysis',
  mode: 'plan', side_chat_capable: false, lineage: { parent: parent.id, source_turn: 'turn-' + String(index) },
}));
const running = [parent, ...children];

test.use({ signedIn: true, viewport: { width: 1024, height: 768 } });

async function openDetails(page: Page, theme: 'dark' | 'light', activate: (button: Locator) => Promise<void>) {
  const context = page.context();
  await installDesktopShell(context, {
    rows: [], threads: {}, running, updates: [],
    listings: running.map(({ id }) => ({ thread: id, started_by_anima: true, pinned: id === parent.id, title: null })),
  });
  await context.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await page.goto('/code');
  const inbox = page.getByRole('button', { name: /Toggle the thread list/ });
  if (await inbox.getAttribute('aria-pressed') !== 'true') await activate(inbox);
  await activate(page.getByRole('button').filter({ hasText: parent.title }).first());
  const toggle = page.getByRole('button', { name: 'Toggle thread details' });
  await expect(toggle).toBeVisible();
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.evaluate(() => document.fonts.ready);
  await expect(toggle).toHaveAttribute('aria-pressed', 'false');
  await activate(toggle);
  const details = page.getByRole('complementary', { name: 'Thread details' });
  const related = details.getByRole('list', { name: 'Related threads' });
  const rows = related.getByRole('button');
  await expect(rows).toHaveCount(6);
  return { toggle, details, rows };
}

for (const theme of ['dark', 'light'] as const) {
  test('DS-10: page through side chats by keyboard at double text size in ' + theme, async ({ page, watch, browserName }, info) => {
    const { toggle, details, rows } = await openDetails(page, theme, button => button.press('Enter'));
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await rows.nth(5).focus();
    await page.keyboard.press(tab);
    await expect(details.getByRole('button', { name: 'Show 12 more' })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(rows).toHaveCount(18);
    await expect(rows.nth(6)).toBeFocused();
    await expect(rows.nth(6)).toBeInViewport({ ratio: 1 });
    await expect(rows.nth(6)).toHaveCSS('outline-style', 'solid');
    await page.screenshot({ path: info.outputPath('page-two.png'), animations: 'disabled', scale: 'css' });
    for (let i = 7; i < 18; i++) {
      await page.keyboard.press(tab);
      await expect(rows.nth(i)).toBeFocused();
    }
    await page.keyboard.press(tab);
    const more = details.getByRole('button', { name: 'Show 2 more' });
    await expect(more).toBeFocused();
    await expect(more).toBeInViewport({ ratio: 1 });
    await page.keyboard.press('Space');
    await expect(rows).toHaveCount(20);
    await expect(rows.nth(18)).toBeFocused();
    await expect(rows.nth(18)).toBeInViewport({ ratio: 1 });
    await expect(rows.nth(18)).toHaveCSS('outline-style', 'solid');
    await expect(more).toHaveCount(0);
    expect(await details.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await page.screenshot({ path: info.outputPath('last-page.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(details).toBeHidden();
    await expect(toggle).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const touch of [false, true]) {
  test.describe(touch ? 'touch' : 'mouse', () => {
    test.use({ hasTouch: touch });

    test('DS-10: reveal the newly added side chats without taking keyboard focus', async ({ page, watch }, info) => {
      const activate = (button: Locator) => touch ? button.tap() : button.click();
      const { details, rows } = await openDetails(page, touch ? 'light' : 'dark', activate);
      for (const [first, count] of [[6, 12], [18, 2]] as const) {
        const more = details.getByRole('button', { name: 'Show ' + count + ' more' });
        if (touch) expect(await more.evaluate(el => el.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
        await activate(more);
        await expect(rows).toHaveCount(first + count);
        await expect(rows.nth(first)).toBeInViewport({ ratio: 1 });
        await expect(rows.nth(first + 1)).toBeInViewport({ ratio: 1 });
        await expect(rows.nth(first)).not.toBeFocused();
        expect(await details.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
        await page.screenshot({ path: info.outputPath('after-' + count + '.png'), animations: 'disabled', scale: 'css' });
      }
      await expect(details.getByRole('button', { name: /^Show \d+ more$/ })).toHaveCount(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  signedIn: true,
  reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36',
});

async function checkTarget(button: Locator) {
  await expect(button).toBeInViewport({ ratio: 1 });
  const target = await button.evaluate(node => {
    const { left, top, width, height } = node.getBoundingClientRect();
    const hits = [0.1, 0.5, 0.9].map(x => node.contains(document.elementFromPoint(left + x * width, top + height / 2)));
    return { size: Math.min(width, height), hits };
  });
  expect(target.size).toBeGreaterThanOrEqual(24);
  expect(target.hits, button.toString()).toEqual([true, true, true]);
}

async function checkDock(page: Page, inbox: Locator) {
  const modes = page.getByRole('group', { name: 'Code and Chat modes' });
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/ });
  const limits = inbox.getByRole('button', { name: /^Limits:/ });
  const archived = inbox.getByRole('button', { name: 'Archived (2)' });
  await expect(limits).toContainText('82 %');
  const edge = await inbox.evaluate(node => node.getBoundingClientRect().right);
  const rail = inbox.getByRole('separator', { name: 'Resize the thread list' });
  const gutter = await rail.evaluate(node => node.getBoundingClientRect().left);
  expect(await limits.evaluate(node => node.getBoundingClientRect().right)).toBeLessThanOrEqual(gutter);
  for (const item of [modes, archived, limits]) {
    expect(await item.evaluate(node => node.getBoundingClientRect().right)).toBeLessThanOrEqual(edge);
  }
  for (const action of [toggle, modes.getByRole('button', { name: 'Chat mode' }),
    modes.getByRole('button', { name: 'Code mode' }), archived, limits]) {
    await checkTarget(action);
  }
  const lines = await limits.evaluate(button => {
    const label = button.querySelector('span');
    if (!label) throw new Error('Missing limit percentage');
    const range = document.createRange();
    range.selectNodeContents(label);
    return range.getClientRects().length;
  });
  expect(lines).toBe(1);
}

async function checkCard(card: Locator) {
  const title = card.locator('.title');
  const stamp = card.locator('.slot');
  await expect(title).toBeInViewport({ ratio: 1 });
  await expect(stamp).toBeInViewport({ ratio: 1 });
  await expect(stamp).toHaveCSS('opacity', '1');
  await expect(stamp).toHaveText(/\S/);
  expect(await title.evaluate(node => node.clientWidth)).toBeGreaterThan(100);
  const layout = await card.evaluate(button => {
    const node = button.querySelector('.slot');
    const heading = button.querySelector('.title')?.getBoundingClientRect();
    if (!node || !heading) throw new Error('Missing card timestamp or title');
    const bounds = node.getBoundingClientRect();
    const row = button.getBoundingClientRect();
    return {
      inside: bounds.left >= row.left && bounds.right <= row.right,
      complete: node.scrollWidth <= node.clientWidth + 1,
      separate: bounds.bottom <= heading.top,
    };
  });
  expect(layout).toEqual({ inside: true, complete: true, separate: true });
}

for (const theme of ['dark', 'light'] as const) {
  test(`TH180: clear a populated 208px desktop inbox search at 200% text in ${theme}`, async ({ context, page, watch }, info) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.addInitScript(() => localStorage.setItem('anima.code.inbox-width', '208'));
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    const field = inbox.getByRole('combobox', { name: 'Search threads' });
    const project = inbox.getByRole('button', { name: /^Filter threads by project/ });
    const clear = inbox.getByRole('button', { name: 'Clear thread search' });
    await expect(project).toBeVisible();
    await page.evaluate(async () => {
      document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    });
    // The stored track includes the trailing border, while computed width measures the content.
    await expect.poll(() => inbox.evaluate(node => node.getBoundingClientRect().width)).toBe(208);
    await checkDock(page, inbox);
    await field.fill('gates');
    await expect(inbox.getByRole('option', { name: /gates run stop/ })).toBeVisible();
    const title = inbox.getByRole('option', { name: /gates run stop/ }).locator('.title');
    await expect(title).toBeVisible();
    expect(await title.evaluate(node => node.clientWidth)).toBeGreaterThan(100);
    await expect(field).toHaveValue('gates');
    await expect(field).toHaveAttribute('aria-expanded', 'true');
    await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(clear).toBeFocused();
    await page.screenshot({ path: info.outputPath('minimum-populated.png'), animations: 'disabled', scale: 'css' });
    await checkTarget(clear);
    await checkTarget(project);
    await expect(field).toBeInViewport({ ratio: 1 });
    const query = await field.evaluate((input: HTMLInputElement) => {
      const style = getComputedStyle(input);
      const canvas = document.createElement('canvas').getContext('2d');
      if (!canvas) throw new Error('Cannot measure the search query');
      canvas.font = [style.fontWeight, style.fontSize, style.fontFamily].join(' ');
      return { available: input.clientWidth, needed: canvas.measureText(input.value).width };
    });
    expect.soft(query.available).toBeGreaterThanOrEqual(query.needed);
    await page.keyboard.press('Enter');
    await expect(field).toBeFocused();
    await expect(field).toHaveValue('');
    await expect(field).toHaveAttribute('aria-expanded', 'false');
    await expect(clear).toHaveCount(0);
    await checkCard(inbox.getByRole('button', { name: /Why does the gates run stop at limits/ }).first());
    await checkCard(inbox.getByRole('button', { name: /Group the accounts on Agent usage/ }).first());
    await page.screenshot({ path: info.outputPath('minimum-cleared.png'), animations: 'disabled', scale: 'css' });
    expect(watch.pageErrors).toEqual([]);
  });
}

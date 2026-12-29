import type { Locator } from '@playwright/test';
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
  expect(target.hits).toEqual([true, true, true]);
}

test('TH180: clear a populated 208px desktop inbox search at 200% text', async ({ context, page, watch }, info) => {
  await installDesktopShell(context, EVERY_STATE);
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.addInitScript(() => localStorage.setItem('anima.code.inbox-width', '208'));
  await page.goto('/code');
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
  await page.screenshot({ path: info.outputPath('minimum-cleared.png'), animations: 'disabled', scale: 'css' });
  expect(watch.pageErrors).toEqual([]);
});

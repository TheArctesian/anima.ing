import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36',
});

async function fits(field: Locator) {
  const size = await field.evaluate((element: HTMLInputElement) => {
    const box = element.getBoundingClientRect();
    const style = getComputedStyle(element, element.value ? null : '::placeholder');
    const canvas = document.createElement('canvas').getContext('2d');
    if (!canvas) throw new Error('Cannot measure search text');
    canvas.font = [style.fontWeight, style.fontSize, style.fontFamily].join(' ');
    return { needed: canvas.measureText(element.value || element.placeholder).width, available: box.width };
  });
  expect(size.available).toBeGreaterThanOrEqual(size.needed);
}

for (const [width, scale] of [[1280, 100], [960, 150], [1280, 200]] as const) {
  test(`TH180: read and clear inbox search at ${width}px with ${scale}% text`, async ({ context, page, watch }, info) => {
    await page.setViewportSize({ width, height: 800 });
    await installDesktopShell(context, EVERY_STATE);
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), scale === 150 ? 'light' : 'dark');
    await page.goto('/code');
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    const field = inbox.getByRole('combobox', { name: 'Search threads' });
    const filter = inbox.getByRole('button', { name: /^Filter threads by project/ });
    const create = inbox.getByRole('button', { name: 'New thread', exact: true });
    await expect(filter).toBeVisible();
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = String(size) + '%';
      await document.fonts.ready;
    }, scale);
    await expect(field).toHaveAttribute('placeholder', 'Search');
    await page.screenshot({ path: info.outputPath('empty.png'), animations: 'disabled', scale: 'css' });
    await fits(field);
    await inbox.locator('.toolbar').screenshot({ path: info.outputPath('toolbar.png'), scale: 'css' });
    await field.fill('gates');
    const clear = inbox.getByRole('button', { name: 'Clear thread search' });
    await expect(inbox.getByRole('option', { name: /gates run stop/ })).toBeVisible();
    await page.screenshot({ path: info.outputPath('filtered.png'), animations: 'disabled', scale: 'css' });
    await fits(field);
    for (const action of [clear, filter, create]) {
      await expect(action).toBeInViewport({ ratio: 1 });
      expect(await action.evaluate(button => {
        const rect = button.getBoundingClientRect();
        return button.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2));
      })).toBe(true);
    }
    const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await page.keyboard.press(tab);
    await expect(clear).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(field).toBeFocused();
    await expect(field).toHaveValue('');
    await expect(field).toHaveAttribute('aria-expanded', 'false');
    await page.keyboard.press(tab);
    await expect(filter).toBeFocused();
    await page.keyboard.press('Enter');
    const projects = page.getByRole('combobox', { name: 'Search projects' });
    await expect(projects).toBeFocused();
    await expect(projects).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('projects.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(filter).toBeFocused();
    await page.keyboard.press(tab);
    await expect(create).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}

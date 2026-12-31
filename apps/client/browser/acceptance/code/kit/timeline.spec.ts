import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

const button = (scene: Locator, name: string) => scene.getByRole('button', { name, exact: true });

async function timeline(page: Page, name: string) {
  const scene = page.getByRole('region', { name: 'Timeline ' + name, exact: true });
  await scene.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(scene).toBeInViewport({ ratio: 1 });
  return scene;
}

async function capture(scene: Locator, name: string) {
  await scene.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function checkMotion(page: Page, line: Locator) {
  const band = line.locator('[data-band]');
  const shining = line.locator('[data-shining]');
  const animations = (part: Locator) => part.evaluate(node => node.getAnimations().map(animation => animation.playState));
  await expect(band).toHaveAttribute('aria-hidden', 'true');
  await expect(band).toBeHidden();
  await expect(shining).toHaveCount(0);
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await expect(shining).toHaveCount(1);
  await expect(band).toBeVisible();
  await expect.poll(() => animations(band)).toEqual(['running']);
  await expect.poll(() => animations(band.locator('span'))).toEqual(['running']);
  await expect(line).toHaveAccessibleName('Running bun');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect(band).toBeHidden();
  await expect(shining).toHaveCount(0);
  await expect.poll(() => animations(band)).toEqual([]);
  await expect.poll(() => animations(band.locator('span'))).toEqual([]);
  await expect(line).toHaveAccessibleName('Running bun');
}

function tabKey(browserName: string) {
  return browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
}

async function visibleFocus(control: Locator) {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate(node => node.matches(':focus-visible'))).toBe(true);
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect.poll(() => control.evaluate(node => parseFloat(getComputedStyle(node).outlineWidth))).toBeGreaterThanOrEqual(2);
}

async function checkToolTime(row: Locator, instant: string) {
  await visibleFocus(row);
  await expect(row.locator('.when')).toHaveCSS('opacity', '1');
  const stamp = row.locator('time');
  await expect(stamp).toHaveAttribute('datetime', instant);
  const short = await row.page().evaluate(value => new Date(value).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }), instant);
  await expect(stamp).toHaveText(short);
  await expect(stamp).toBeInViewport();
}

async function liveWork(page: Page, tab: string) {
  const scene = await timeline(page, 'working');
  const line = button(scene, 'Running bun');
  await expect(line).toHaveAttribute('aria-expanded', 'false');
  await line.press('Enter');
  await expect(line).toHaveAttribute('aria-expanded', 'true');
  await checkMotion(page, line);
  await expect(line).toBeFocused();
  await expect(scene.getByText(/^Working for 1m 12s$/)).toBeVisible();
  const tools = scene.getByRole('region', { name: 'Tool calls' });
  const running = button(tools, 'bun run gates:changed');
  const previous = button(tools, 'git status --short');
  await previous.press(tab);
  await expect(running).toBeFocused();
  await page.keyboard.press('Space');
  const loading = tools.getByText('Loading output…');
  await loading.scrollIntoViewIfNeeded();
  await expect(loading).toBeInViewport();
  await checkToolTime(running, '2026-11-21T09:00:50.000Z');
  await capture(scene, 'reduced-live-command');
  await page.keyboard.press('Space');
  await expect(loading).toHaveCount(0);
  await page.keyboard.press('Shift+' + tab);
  await expect(previous).toBeFocused();
  await page.keyboard.press('Enter');
  const output = tools.getByRole('group', { name: 'Tool output' });
  await expect(output).toHaveText('M apps/client/src/lib/code/timeline/turns.ts');
  await output.scrollIntoViewIfNeeded();
  await expect(output).toBeInViewport();
  await expect(running).toHaveAttribute('aria-expanded', 'false');
  await checkToolTime(previous, '2026-11-21T09:00:04.000Z');
  await capture(scene, 'previous-command-output');
  await line.press('Enter');
  await expect(tools).toHaveCount(0);
}

async function inspectTime(page: Page, scene: Locator, fold: Locator) {
  const stamp = scene.locator('.fold-stamp time');
  const instant = '2026-11-21T09:00:04.000Z';
  const expected = await page.evaluate(value => {
    const date = new Date(value);
    return {
      short: date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }),
      full: date.toLocaleString([], { dateStyle: 'full', timeStyle: 'medium' }),
    };
  }, instant);
  await expect(stamp).toHaveAttribute('datetime', instant);
  await expect(stamp).toHaveText(expected.short);
  await expect(stamp).toHaveCSS('font-variant-numeric', 'tabular-nums');
  await stamp.hover();
  const tip = scene.getByRole('tooltip');
  await expect(tip).toHaveText(expected.full);
  await expect(tip).toBeInViewport({ ratio: 1 });
  await visibleFocus(fold);
  await expect(stamp).toBeInViewport();
  await page.screenshot({ path: test.info().outputPath('finished-at.png'), scale: 'css', animations: 'disabled' });
  await page.mouse.move(0, 0);
  await expect(tip).toHaveCount(0);
}

async function failedWork(page: Page, tab: string) {
  const scene = await timeline(page, 'failed');
  const fold = scene.getByRole('button', { name: /^Worked for 4s$/ });
  const stamp = scene.locator('.fold-stamp');
  await expect(stamp).toHaveCSS('opacity', '0');
  await button(scene.locator('.prompt'), 'Copy message').press(tab);
  await visibleFocus(fold);
  await page.keyboard.press('Enter');
  await expect(fold).toHaveAttribute('aria-expanded', 'true');
  await expect(stamp).toHaveCSS('opacity', '1');
  await inspectTime(page, scene, fold);
  await page.keyboard.press(tab);
  const failed = button(scene, 'Failed bun, tool call failed');
  await expect(failed).toBeFocused();
  await expect(failed).toHaveCSS('outline-style', 'solid');
  await expect(failed.locator('.when')).toHaveCSS('opacity', '1');
  await expect(failed.locator('time')).toHaveAttribute('datetime', '2026-11-21T09:00:03.000Z');
  await expect(stamp).toHaveCSS('opacity', '0');
  await expect(scene.locator('[data-band]')).toHaveCount(0);
  await page.keyboard.press('Enter');
  await expect(failed).toHaveAttribute('aria-expanded', 'true');
  await expect(scene.getByText('bun run build', { exact: true })).toBeVisible();
  const output = scene.getByRole('group', { name: 'Tool output' });
  await expect(output).toHaveText('error: Cannot find module "./turns"');
  await expect(output).toBeInViewport();
  await capture(scene, 'failed-command-keyboard');
  await page.keyboard.press('Space');
  await expect(output).toHaveCount(0);
  await page.keyboard.press('Shift+' + tab);
  await expect(fold).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(failed).toHaveCount(0);
  await expect(scene).toContainText('The build failed: ./turns is missing. I will add it.');
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['light', 'dark'] as const) {
    test.describe('Code timeline in ' + theme, () => {
      test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 }, locale: 'en-US', timezoneId: 'UTC' });
      test.beforeEach(async ({ page }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/timeline');
        await expect(page.getByRole('heading', { level: 1, name: 'Code kit: timeline' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await page.evaluate(() => document.fonts.ready);
        await page.mouse.move(0, 0);
      });
      test.afterEach(({ hub, watch }) => {
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: changing motion preferences keeps live and previous command details usable', async ({ page, browserName }) => {
        await liveWork(page, tabKey(browserName));
      });

      test('DS-10: distinguish turn completion from command failure by hover and keyboard', async ({ page, browserName }) => {
        await failedWork(page, tabKey(browserName));
      });
    });
  }
}

import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

const file = (page: Page, name: string) => page.getByRole('region', { name: 'File, ' + name, exact: true });
const button = (panel: Locator, name: string) => panel.getByRole('button', { name, exact: true });
const overflow = (region: Locator) => region.evaluate(node => node.scrollWidth - node.clientWidth);

// Only the kit's fixed-size host changes. The real viewer handles resize and scrolling.
async function resize(panel: Locator, width: number) {
  await panel.evaluate((node, pixels) => {
    node.style.boxSizing = 'border-box';
    node.style.inlineSize = String(pixels) + 'px';
    node.scrollIntoView({ block: 'center', behavior: 'instant' });
  }, width);
  await expect.poll(() => panel.evaluate(node => node.getBoundingClientRect().width)).toBe(width);
  await expect(panel).toBeInViewport({ ratio: 1 });
}

async function capture(panel: Locator, name: string) {
  await panel.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function imageLimits(panel: Locator) {
  const zoom = panel.getByRole('group', { name: 'Image zoom' });
  const canvas = panel.getByRole('region', { name: 'Image', exact: true });
  const picture = button(canvas, 'Zoom mark.svg').locator('img');
  const plus = button(zoom, 'Zoom in');
  const minus = button(zoom, 'Zoom out');
  const actual = button(zoom, 'Actual image size');
  const fit = button(zoom, 'Fit image');
  await resize(panel, 320);
  await expect(panel.getByRole('status')).toHaveText('640 × 400');
  await actual.tap();
  for (let step = 0; step < 10; step++) await plus.tap();
  await expect(plus).toBeDisabled();
  await expect(minus).toBeEnabled();
  await expect(zoom).toContainText('800%');
  await expect(picture).toHaveCSS('width', '5120px');
  await expect.poll(() => overflow(canvas)).toBeGreaterThan(4700);
  await capture(panel, 'maximum');
  await actual.tap();
  for (let step = 0; step < 14; step++) await minus.tap();
  await expect(minus).toBeDisabled();
  await expect(plus).toBeEnabled();
  await expect(zoom).toContainText('5%');
  await expect(picture).toHaveCSS('width', '32px');
  await resize(panel, 540);
  await expect(fit).toHaveAttribute('aria-pressed', 'false');
  await expect(picture).toHaveCSS('width', '32px');
  await capture(panel, 'manual-after-resize');
  await fit.tap();
  await expect(minus).toBeEnabled();
  await expect.poll(() => picture.evaluate(node => node.clientWidth)).toBeGreaterThan(320);
  await resize(panel, 320);
  await expect(fit).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(() => canvas.evaluate(node => {
    const image = node.querySelector('img');
    return image ? node.clientWidth - image.clientWidth : null;
  })).toBe(32);
  await expect(picture).toBeInViewport({ ratio: 1 });
  await expect.poll(() => overflow(canvas)).toBe(0);
  await capture(panel, 'responsive-fit');
}

async function renderedMarkdown(panel: Locator) {
  await resize(panel, 320);
  const rendered = panel.getByRole('region', { name: 'Rendered markdown' });
  await expect(rendered.getByRole('heading', { name: 'Sign-in' })).toBeVisible();
  await expect(rendered.getByRole('listitem')).toHaveText([
    'The address is in the query from.', 'Only a path of this application is accepted.',
  ]);
  const code = rendered.getByRole('group', { name: 'Code', exact: true });
  await expect(code).toContainText("back('//evil.example'); // '/'");
  const tokens = code.locator('code span[style]');
  await expect.poll(async () => {
    const colors = new Set<string>();
    const count = await tokens.count();
    for (let index = 0; index < count; index++) {
      colors.add(await tokens.nth(index).evaluate(token => getComputedStyle(token).color));
      if (colors.size > 1) break;
    }
    return colors.size;
  }).toBeGreaterThan(1);
  const wrap = button(rendered, 'Wrap lines');
  await expect(wrap).toHaveAttribute('aria-pressed', 'false');
  await wrap.tap();
  await expect(wrap).toHaveAttribute('aria-pressed', 'true');
  await expect(code).toHaveCSS('white-space', 'pre-wrap');
  await expect.poll(() => overflow(code)).toBe(0);
  // The fence ends the document. Scroll through its bottom padding so a fractional
  // line height cannot leave the last row on the scrollport's clipping edge.
  await rendered.evaluate(node => node.scrollTo({ top: node.scrollHeight, behavior: 'instant' }));
  await expect(code).toBeInViewport({ ratio: 1 });
  await capture(panel, 'wrapped-typescript');
}

async function sourceMarkdown(panel: Locator) {
  const source = panel.getByRole('region', { name: 'File contents' });
  const raw = button(panel, 'Show markdown source');
  await raw.tap();
  await expect(source.locator('[data-n="2"]')).toHaveText('title: Sign-in');
  await expect.poll(() => overflow(source)).toBeGreaterThan(0);
  const line = source.locator('[data-n="7"]');
  await expect(line).toHaveText('The sign-in page keeps the page that the person came from.');
  const original = await line.evaluate(node => node.clientHeight);
  await button(panel, 'Enable word wrap').tap();
  await expect.poll(() => overflow(source)).toBe(0);
  await expect.poll(() => line.evaluate(node => node.clientHeight)).toBeGreaterThan(original);
  await expect(source.locator('[data-n="9"]')).toContainText('The address is in the query');
  await capture(panel, 'wrapped-source');
  await button(panel, 'Show rendered markdown').tap();
  await expect(button(panel, 'Disable word wrap')).toHaveCount(0);
  await expect(button(panel, 'Wrap lines')).toHaveAttribute('aria-pressed', 'false');
  await raw.press('Enter');
  await expect(button(panel, 'Disable word wrap')).toBeVisible();
  await expect.poll(() => overflow(source)).toBe(0);
  await button(panel, 'Disable word wrap').press('Space');
  await expect.poll(() => overflow(source)).toBeGreaterThan(0);
}

async function expectRetryFocus(retry: Locator) {
  await expect(retry).toBeFocused();
  await expect(retry).toBeInViewport({ ratio: 1 });
  expect(await retry.evaluate(node => node.matches(':focus-visible'))).toBe(true);
  await expect(retry).toHaveCSS('outline-style', 'solid');
  expect(await retry.evaluate(node => parseFloat(getComputedStyle(node).outlineWidth))).toBeGreaterThanOrEqual(2);
}

async function incompleteFiles(page: Page, tab: string) {
  const missing = file(page, 'read error');
  await resize(missing, 360);
  const error = missing.getByRole('alert');
  await expect(error).toContainText('The file could not be accessed or read.');
  await expect(error).toContainText('src/missing.ts');
  await expect(error).toContainText('Workspace folder: /Users/ada/anima.');
  await expect(button(missing, 'Copy contents')).toHaveCount(0);
  const retry = button(error, 'Try again');
  await button(missing, 'Browse src').focus();
  await page.keyboard.press(tab);
  await expectRetryFocus(retry);
  await page.keyboard.press('Enter');
  await expect(page.getByText(/^Last action: retry\b/)).toHaveCount(1);
  await expectRetryFocus(retry);
  await capture(missing, 'retry-requested');

  const cut = file(page, 'read-only and cut');
  await resize(cut, 360);
  await expect(cut.getByText(/Read-only connection/)).toBeInViewport({ ratio: 1 });
  await expect(cut.getByText('Preview limited to the first 1 MB of a 4,200,000 byte file.')).toBeInViewport({ ratio: 1 });
  await expect(button(cut, 'Copy contents')).toHaveCount(0);
  await expect(button(cut, 'Save')).toHaveCount(0);
  const contents = cut.getByRole('region', { name: 'File contents' });
  await expect(contents).toContainText('export function back');
  await button(cut, 'Enable word wrap').tap();
  await expect.poll(() => overflow(contents)).toBe(0);
  await capture(cut, 'limited-preview');
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['light', 'dark'] as const) {
    test.describe('Code file boundaries in ' + theme, () => {
      test.use({ signedIn: true, hasTouch: true, viewport: { width: 1280, height: 900 }, reducedMotion: 'reduce' });
      test.beforeEach(async ({ page }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/panel');
        await expect(page.getByRole('heading', { level: 1, name: 'Code kit: details and panel' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await page.evaluate(() => document.fonts.ready);
      });
      test.afterEach(({ hub, watch }) => {
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: touch zoom stops at both limits and only Fit follows panel resizing', async ({ page }) => {
        await imageLimits(file(page, 'image'));
      });

      test('DS-10: keep file wrapping independent of the highlighted Markdown code block', async ({ page }) => {
        const panel = file(page, 'markdown');
        await renderedMarkdown(panel);
        await sourceMarkdown(panel);
      });

      test('DS-10: request the missing file again and prevent copying a truncated preview as the full file', async ({ page, browserName }) => {
        await incompleteFiles(page, browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
      });
    });
  }
}

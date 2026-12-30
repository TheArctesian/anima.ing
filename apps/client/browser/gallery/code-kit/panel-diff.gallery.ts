import type { Locator } from '@playwright/test';
import { contrastRatio } from '../../../../../design/src/contrast';
import { sampleInk } from '../../acceptance/chat/draft/source-paint';
import { expect, test } from '../../test-hub';

// The app exposes this panel specimen only in a VITE_ANIMA_SPECIMEN=1 build.
test.skip(process.env['GALLERY_CODE_KIT'] !== '1', 'The Code kit gallery runs only when requested.');
test.use({ signedIn: true, viewport: { width: 1440, height: 920 } });

const source = 'src/routes/sign-in/back.ts';
const tests = 'src/routes/sign-in/back.test.ts';

async function ink(target: Locator, property: 'color' | 'backgroundColor') {
  return target.evaluate((node, key) => {
    // Resolve the library's light-dark and colour mixes in a common sRGB space.
    const paint = document.createElement('canvas').getContext('2d');
    if (!paint) throw new Error('Missing canvas for diff colour sample');
    paint.fillStyle = getComputedStyle(node)[key];
    paint.fillRect(0, 0, 1, 1);
    const [red = 0, green = 0, , alpha = 0] = paint.getImageData(0, 0, 1, 1).data;
    return { balance: green - red, alpha };
  }, property);
}

async function checkComments(body: Locator) {
  for (const kind of ['addition', 'deletion']) {
    const line = body.locator('[data-line][data-line-type="change-' + kind + '"]').filter({ hasText: 'After the sign-in' });
    await expect(line).toBeVisible();
    const samples = await sampleInk(line.locator('span:not(:has(span))'));
    const words = samples.filter(sample => sample.text?.trim());
    expect(words.map(word => word.text).join('')).toContain('After the sign-in');
    for (const word of words) {
      expect(word.background.alpha).toBe(255);
      expect(word.opacity).toBe(1);
      expect(contrastRatio(word.foreground.hex, word.background.hex), kind + ' comment ' + String(word.text)).toBeGreaterThanOrEqual(4.5);
    }
  }
}

async function changes(file: Locator, format: 'single' | 'split') {
  const body = file.locator('[data-diff-type="' + format + '"]');
  const removed = body.locator('[data-line][data-line-type="change-deletion"]').filter({ hasText: 'await goto(back());' });
  const added = body.locator('[data-line][data-line-type="change-addition"]').filter({ hasText: 'await goto(back(from));' });
  await expect(removed).toHaveAttribute('data-line', '9');
  await expect(added).toHaveAttribute('data-line', '11');
  await expect(removed).toBeInViewport({ ratio: 1 });
  await expect(added).toBeInViewport({ ratio: 1 });
  await expect.poll(() => added.locator('span').evaluateAll(nodes =>
    new Set(nodes.filter(node => node.textContent?.trim()).map(node => getComputedStyle(node).color)).size
  )).toBeGreaterThan(1);
  await checkComments(body);
  const base = await ink(body.locator('[data-line][data-line-type="context"]').first(), 'backgroundColor');
  const up = await ink(added, 'backgroundColor');
  const down = await ink(removed, 'backgroundColor');
  expect(Math.min(up.alpha, down.alpha, base.alpha)).toBe(255);
  expect(up.balance).toBeGreaterThan(base.balance);
  expect(down.balance).toBeLessThan(base.balance);
  const stats = file.getByRole('img', { name: '6 additions, 4 deletions' });
  const positive = await ink(stats.getByText('+6', { exact: true }), 'color');
  const negative = await ink(stats.getByText('-4', { exact: true }), 'color');
  expect(positive.balance).toBeGreaterThan(0);
  expect(negative.balance).toBeLessThan(0);
}

for (const theme of ['dark', 'light'] as const) {
  test(`DS-10: review signed TypeScript changes and filter tests by keyboard in ${theme}`, async ({ page, watch, browserName }, info) => {
    await page.emulateMedia({ colorScheme: theme });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code-kit/panel');
    const panel = page.getByRole('region', { name: 'Diff surface, a file open' });
    const file = panel.getByRole('region', { name: source, exact: true });
    const testFile = panel.getByRole('region', { name: tests, exact: true });
    const tree = panel.getByRole('group', { name: 'Changes files' });
    const capture = async (name: string) => {
      await panel.screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
    };
    await expect(panel.getByRole('img', { name: '15 additions, 8 deletions' })).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await panel.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await page.mouse.move(1, 1);
    await expect(tree.getByRole('treeitem', { name: /back\.test\.ts/ })).toBeVisible();
    await expect(testFile).toBeVisible();
    await changes(file, 'single');
    await capture('stacked');
    const stacked = panel.getByRole('button', { name: 'Stacked diff view' });
    const split = panel.getByRole('button', { name: 'Split diff view' });
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await stacked.press(tab);
    await expect(split).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(split).toHaveAttribute('aria-pressed', 'true');
    await expect(split).toHaveCSS('outline-style', 'solid');
    const wrap = panel.getByRole('button', { name: 'Diff line wrapping' });
    await page.keyboard.press(tab);
    await expect(wrap).toBeFocused();
    await page.keyboard.press('Space');
    await expect(wrap).toHaveAttribute('aria-pressed', 'true');
    await changes(file, 'split');
    await capture('split');
    const hide = panel.getByRole('button', { name: 'Hide test files' });
    await hide.press('Enter');
    await expect(hide).toHaveAttribute('aria-pressed', 'true');
    await expect(testFile).toHaveCount(0);
    await expect(tree.getByRole('treeitem', { name: /back\.test\.ts/ })).toHaveCount(0);
    await expect(tree.getByRole('treeitem', { name: /back\.ts/ })).toBeVisible();
    await expect(panel.getByRole('img', { name: '7 additions, 8 deletions' })).toBeVisible();
    await capture('without-tests');
    await page.keyboard.press('Enter');
    await expect(testFile).toBeVisible();
    await expect(tree.getByRole('treeitem', { name: /back\.test\.ts/ })).toBeVisible();
    await expect(panel.getByRole('img', { name: '15 additions, 8 deletions' })).toBeVisible();
    await expect(panel.getByRole('alert')).toHaveCount(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

async function checkScale(chip: Locator, height: number, label: string, filled: number) {
  await expect(chip).toHaveAccessibleName('Opus 5, ' + label + ' · Thinking');
  const glyph = chip.locator('svg.glyph');
  await expect(glyph).toHaveAttribute('aria-hidden', 'true');
  await expect(glyph).toHaveAttribute('height', String(height));
  await expect(glyph).toBeInViewport({ ratio: 1 });
  const bars = glyph.locator('rect');
  await expect(bars).toHaveCount(4);
  const levels = await bars.evaluateAll(nodes => nodes.map(node => {
    const rect = node.getBoundingClientRect();
    return { opacity: Number(getComputedStyle(node).opacity), height: rect.height, bottom: rect.bottom };
  }));
  expect(levels.map(level => level.opacity)).toEqual([0, 1, 2, 3].map(index => index < filled ? 1 : 0.4));
  const base = levels[0];
  if (!base) throw new Error('Missing reasoning scale');
  for (const [index, level] of levels.entries()) {
    expect(level.height).toBeGreaterThan(levels[index - 1]?.height ?? 0);
    expect(level.bottom).toBeCloseTo(base.bottom, 1);
  }
}

async function choose(group: Locator, level: string, phone: boolean) {
  const option = group.getByRole('radio', { name: level, exact: true });
  const current = group.getByRole('radio', { checked: true });
  await expect(current).toHaveAccessibleName(level === 'Low' ? /^High/ : /^Low/);
  if (phone) {
    await option.tap();
  } else {
    const page = group.page();
    await expect(page.locator('[data-kit="effort-bars"]').getByRole('combobox', { name: 'Search models' })).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await expect(current).toBeFocused();
    const arrows = level === 'Low' ? ['ArrowUp', 'ArrowUp'] : Array<string>(4).fill('ArrowDown');
    for (const key of arrows) await page.keyboard.press(key);
    await expect(option).toBeFocused();
    await expect(current).not.toBeFocused();
    await page.keyboard.press('Space');
  }
  await expect(option).toBeChecked();
  await expect(option).toBeInViewport({ ratio: 1 });
  return option;
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const width of [390, 1280]) {
    const phone = width === 390;
    for (const theme of ['light', 'dark'] as const) {
      test.describe('Reasoning bars at ' + width + 'px in ' + theme, () => {
        test.use({ signedIn: true, hasTouch: phone, viewport: { width, height: 844 }, colorScheme: theme,
          reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });

        test('DS-10: mirror reasoning levels and named fallback in the locked strip', async ({ page, hub, watch }, info) => {
          await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
          await page.goto('/code-kit/composer');
          await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
          const samples = page.locator('[data-kit="effort-bars"]');
          const chip = samples.locator('button[aria-haspopup="dialog"]:not([aria-disabled])');
          const locked = samples.locator('button[aria-disabled="true"]');
          await expect(chip).toBeVisible();
          await page.evaluate(() => document.fonts.ready);
          await samples.evaluate(node => node.scrollIntoView({ block: 'center' }));
          const popup = samples.getByRole('dialog', { name: 'Model', exact: true });
          const group = popup.getByRole('radiogroup', { name: 'Reasoning' });
          const capture = (name: string) => page.screenshot({ path: info.outputPath(name), animations: 'disabled', scale: 'css' });
          await checkScale(chip, 14, 'High', 3);
          await checkScale(locked, 12, 'High', 3);
          await expect(locked).toBeDisabled();
          await expect(locked).toHaveAccessibleDescription('This preview is read-only.');
          await locked.press('Enter');
          await expect(locked).toBeFocused();
          await expect(locked).toHaveAttribute('aria-expanded', 'false');
          await expect(popup).toHaveCount(0);
          await capture('locked-high.png');
          for (const level of ['Low', 'Max']) {
            if (phone) await chip.tap();
            else await chip.press('Enter');
            const option = await choose(group, level, phone);
            if (level === 'Low') await capture('low-selected.png');
            await option.press('Escape');
            await expect(popup).toBeHidden();
            await expect(chip).toBeFocused();
            if (level === 'Low') {
              await checkScale(chip, 14, 'Low', 1);
              await checkScale(locked, 12, 'Low', 1);
            } else {
              for (const button of [chip, locked]) {
                await expect(button).toHaveAccessibleName('Opus 5, Max · Thinking');
                await expect(button.locator('.word')).toHaveText('Max');
                await expect(button.locator('svg.glyph')).toHaveCount(0);
              }
            }
            await capture(level.toLowerCase() + '-preview.png');
          }
          expect(hub.recording.foreignRequests).toBe(0);
          expect(watch.pageErrors).toEqual([]);
        });
      });
    }
  }
}

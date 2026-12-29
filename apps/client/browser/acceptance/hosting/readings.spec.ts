import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { readings } from './fixtures/readings';

const modes = [
  { width: 800, light: false }, { width: 800, light: true },
  { width: 768, light: false }, { width: 1280, light: false }, { width: 390, light: true },
];
const states = ['summary with readings', 'selected application', 'no sample', 'partial sample', 'stale sample', 'wide column handoff', 'phone handoff'];

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

for (const { width, light } of modes) {
  test.describe(`HSE-024 readings at ${width} px ${light ? 'light' : 'dark'}`, () => {
    for (const state of states) {
      test(state, async ({ page, watch }, info) => {
        await page.setViewportSize({ width, height: 844 });
        await page.addInitScript(({ light, width }) => {
          localStorage.setItem('anima.theme', light ? 'light' : 'dark');
          if (light && width === 800) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        }, { light, width });
        const requests = await readings(page, capture(state));
        await page.goto('/hosting');
        const table = page.getByRole('table', { name: 'Applications across machines' });
        const select = page.getByRole('button', { name: 'mosaic on atlas', exact: true });
        const group = table.locator('tbody').filter({ has: select });
        const compact = group.locator('.compact-readings');
        const usage = page.getByRole('button', { name: 'Resource use', exact: true });
        await expect(select).toBeVisible();
        if (width === 390) await usage.tap();
        else await usage.press('Space');
        await expect(usage).toHaveAttribute('aria-pressed', 'true');
        await expect.poll(requests).toBe(1);
        const check = (current: number) => checkReadings({ page, table, group, compact }, state, current);
        await page.evaluate(() => document.fonts.ready);
        await check(width);
        if (width === 1280) {
          const expand = page.getByRole('button', { name: 'Expand sidebar', exact: true });
          const collapse = page.getByRole('button', { name: 'Collapse sidebar', exact: true });
          await expand.press('Enter');
          await expect(collapse).toBeVisible();
          await check(width);
          await collapse.press('Enter');
          await expect(expand).toBeVisible();
          await check(width);
        }
        if (state === 'selected application') {
          if (width === 390) await select.tap();
          else await select.press('Enter');
          await expect(select).toHaveAttribute('aria-expanded', 'true');
          await expect(compact).toHaveClass(/open/);
        }
        if (state.endsWith('handoff')) {
          const target = state === 'phone handoff' ? 390 : 1440;
          for (const next of [800, target, width]) {
            await page.setViewportSize({ width: next, height: 844 });
            await check(next);
          }
        }
        await page.screenshot({ path: info.outputPath('readings.png'), animations: 'disabled', scale: 'css' });
        expect(requests()).toBe(1);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}

async function checkReadings(controls: { page: Page, table: Locator, group: Locator, compact: Locator }, state: string, current: number) {
  const { page, table, group, compact } = controls;
  const summary = group.locator('.summary');
  const narrow = current >= 768 && current <= 800;
  if (state === 'no sample') {
    await expect(summary.getByText('No current reading')).toBeVisible();
    await expect(compact).toHaveCount(0);
  } else {
    if (narrow) await expect(compact).toBeVisible();
    else await expect(compact).toBeHidden();
    if (state === 'stale sample' || state === 'partial sample') {
      const mixed = state === 'stale sample';
      await expect(summary.getByText('Different sample times')).toHaveCount(mixed ? 1 : 0);
      if (mixed) await expect(summary.getByText('Different sample times')).toBeVisible();
      await expect(group.getByText(mixed ? '2 of 2 readings' : '1 of 2 readings', { exact: true }).filter({ visible: true })).toHaveCount(2);
      await expect(group).not.toContainText('127.5 %');
      await expect(group).not.toContainText('1.0 GiB');
    } else {
      for (const value of ['127.5 %', '1.0 GiB']) {
        await expect(group.getByText(value, { exact: true }).filter({ visible: true })).toHaveCount(1);
      }
    }
  }
  await expect.poll(() => table.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
}

function capture(state: string) {
  if (state === 'no sample') return 'missing';
  if (state === 'partial sample') return 'partial';
  if (state === 'stale sample') return 'older';
  return 'current';
}
